#![forbid(unsafe_code)]

use vstd::prelude::*;

verus! {

pub fn is_ws_std(c: u8) -> (r: bool)
    ensures r == (c == b' ' || c == b'\t' || c == b'\n' || c == b'\r')
{
    c == b' ' || c == b'\t' || c == b'\n' || c == b'\r'
}

pub fn is_digit(c: u8) -> (r: bool)
    ensures r == (b'0' <= c && c <= b'9')
{
    b'0' <= c && c <= b'9'
}

pub fn is_hex(c: u8) -> (r: bool)
    ensures r == ((b'0' <= c && c <= b'9') || (b'a' <= c && c <= b'f') || (b'A' <= c && c <= b'F'))
{
    (b'0' <= c && c <= b'9') || (b'a' <= c && c <= b'f') || (b'A' <= c && c <= b'F')
}

pub fn hex_val(c: u8) -> (v: u8)
    ensures
        (b'0' <= c && c <= b'9') ==> v == c - b'0',
        (b'a' <= c && c <= b'f') ==> v == c - b'a' + 10u8,
        (b'A' <= c && c <= b'F') ==> v == c - b'A' + 10u8,
        ((b'0' <= c && c <= b'9') || (b'a' <= c && c <= b'f') || (b'A' <= c && c <= b'F')) <==> v < 16u8,
        !((b'0' <= c && c <= b'9') || (b'a' <= c && c <= b'f') || (b'A' <= c && c <= b'F')) ==> v == 0xFFu8,
{
    if b'0' <= c && c <= b'9' {
        c - b'0'
    } else if b'a' <= c && c <= b'f' {
        c - b'a' + 10u8
    } else if b'A' <= c && c <= b'F' {
        c - b'A' + 10u8
    } else {
        0xFFu8
    }
}

pub open spec fn is_cont_byte(b: u8) -> bool {
    (b & 0xC0u8) == 0x80u8
}

pub fn utf8_char_len(bytes: &[u8]) -> (res: Option<usize>)
    ensures
        res.is_some() ==> (1usize <= res.unwrap() && res.unwrap() <= 4usize && res.unwrap() <= bytes@.len()),
        bytes@.len() == 0 ==> res.is_none(),
        bytes@.len() > 0 && bytes@[0] < 0x80u8 ==> res == Some(1usize),
        bytes@.len() > 0 && 0x80u8 <= bytes@[0] && bytes@[0] < 0xC2u8 ==> res.is_none(),
        bytes@.len() > 0 && bytes@[0] > 0xF4u8 ==> res.is_none(),
{
    if bytes.len() == 0 {
        return None;
    }
    let b0 = bytes[0];
    if b0 < 0x80u8 {
        return Some(1usize);
    }
    if b0 < 0xC2u8 {
        return None;
    }
    if b0 < 0xE0u8 {
        if bytes.len() < 2 {
            return None;
        }
        let b1 = bytes[1];
        if (b1 & 0xC0u8) != 0x80u8 {
            return None;
        }
        return Some(2usize);
    }
    if b0 < 0xF0u8 {
        if bytes.len() < 3 {
            return None;
        }
        let b1 = bytes[1];
        let b2 = bytes[2];
        if (b1 & 0xC0u8) != 0x80u8 || (b2 & 0xC0u8) != 0x80u8 {
            return None;
        }
        if b0 == 0xE0u8 && b1 < 0xA0u8 {
            return None;
        }
        if b0 == 0xEDu8 && b1 >= 0xA0u8 {
            return None;
        }
        return Some(3usize);
    }
    if b0 <= 0xF4u8 {
        if bytes.len() < 4 {
            return None;
        }
        let b1 = bytes[1];
        let b2 = bytes[2];
        let b3 = bytes[3];
        if (b1 & 0xC0u8) != 0x80u8 || (b2 & 0xC0u8) != 0x80u8 || (b3 & 0xC0u8) != 0x80u8 {
            return None;
        }
        if b0 == 0xF0u8 && b1 < 0x90u8 {
            return None;
        }
        if b0 == 0xF4u8 && b1 > 0x8Fu8 {
            return None;
        }
        return Some(4usize);
    }
    None
}

pub fn encode_utf8_buf(cp: u32) -> (res: Option<([u8; 4], usize)>)
    ensures
        (cp > 0x10FFFFu32 || (0xD800u32 <= cp && cp <= 0xDFFFu32)) <==> res.is_none(),
        res.is_some() ==> (1usize <= res.unwrap().1 && res.unwrap().1 <= 4usize),
        cp < 0x80u32 ==> (res.is_some() && res.unwrap().1 == 1usize && res.unwrap().0[0] == cp as u8),
{
    if cp > 0x10FFFFu32 || (0xD800u32 <= cp && cp <= 0xDFFFu32) {
        return None;
    }
    if cp < 0x80u32 {
        Some(([cp as u8, 0u8, 0u8, 0u8], 1usize))
    } else if cp < 0x800u32 {
        let b0 = (0xC0u32 | (cp >> 6u32)) as u8;
        let b1 = (0x80u32 | (cp & 0x3Fu32)) as u8;
        Some(([b0, b1, 0u8, 0u8], 2usize))
    } else if cp < 0x10000u32 {
        let b0 = (0xE0u32 | (cp >> 12u32)) as u8;
        let b1 = (0x80u32 | ((cp >> 6u32) & 0x3Fu32)) as u8;
        let b2 = (0x80u32 | (cp & 0x3Fu32)) as u8;
        Some(([b0, b1, b2, 0u8], 3usize))
    } else {
        let b0 = (0xF0u32 | (cp >> 18u32)) as u8;
        let b1 = (0x80u32 | ((cp >> 12u32) & 0x3Fu32)) as u8;
        let b2 = (0x80u32 | ((cp >> 6u32) & 0x3Fu32)) as u8;
        let b3 = (0x80u32 | (cp & 0x3Fu32)) as u8;
        Some(([b0, b1, b2, b3], 4usize))
    }
}

pub proof fn lemma_utf8_encode_valid(cp: u32)
    requires
        cp <= 0x10FFFFu32,
        !(0xD800u32 <= cp && cp <= 0xDFFFu32),
    ensures
        cp < 0x80u32 ==> (cp as u8) < 0x80u8,
        (0x80u32 <= cp && cp < 0x800u32) ==> (
            0xC2u8 <= ((0xC0u32 | (cp >> 6u32)) as u8)
            && ((0xC0u32 | (cp >> 6u32)) as u8) < 0xE0u8
            && (((0x80u32 | (cp & 0x3Fu32)) as u8) & 0xC0u8) == 0x80u8
            && (((((0xC0u32 | (cp >> 6u32)) as u8) & 0x1Fu8) as u32) << 6u32)
                | ((((0x80u32 | (cp & 0x3Fu32)) as u8) & 0x3Fu8) as u32) == cp
        ),
        (0x800u32 <= cp && cp < 0x10000u32) ==> (
            0xE0u8 <= ((0xE0u32 | (cp >> 12u32)) as u8)
            && ((0xE0u32 | (cp >> 12u32)) as u8) < 0xF0u8
            && (((0x80u32 | ((cp >> 6u32) & 0x3Fu32)) as u8) & 0xC0u8) == 0x80u8
            && (((0x80u32 | (cp & 0x3Fu32)) as u8) & 0xC0u8) == 0x80u8
            && !(((0xE0u32 | (cp >> 12u32)) as u8) == 0xE0u8 && ((0x80u32 | ((cp >> 6u32) & 0x3Fu32)) as u8) < 0xA0u8)
            && !(((0xE0u32 | (cp >> 12u32)) as u8) == 0xEDu8 && ((0x80u32 | ((cp >> 6u32) & 0x3Fu32)) as u8) >= 0xA0u8)
            && (((((0xE0u32 | (cp >> 12u32)) as u8) & 0x0Fu8) as u32) << 12u32)
                | (((((0x80u32 | ((cp >> 6u32) & 0x3Fu32)) as u8) & 0x3Fu8) as u32) << 6u32)
                | ((((0x80u32 | (cp & 0x3Fu32)) as u8) & 0x3Fu8) as u32) == cp
        ),
        (0x10000u32 <= cp && cp <= 0x10FFFFu32) ==> (
            0xF0u8 <= ((0xF0u32 | (cp >> 18u32)) as u8)
            && ((0xF0u32 | (cp >> 18u32)) as u8) <= 0xF4u8
            && (((0x80u32 | ((cp >> 12u32) & 0x3Fu32)) as u8) & 0xC0u8) == 0x80u8
            && (((0x80u32 | ((cp >> 6u32) & 0x3Fu32)) as u8) & 0xC0u8) == 0x80u8
            && (((0x80u32 | (cp & 0x3Fu32)) as u8) & 0xC0u8) == 0x80u8
            && !(((0xF0u32 | (cp >> 18u32)) as u8) == 0xF0u8 && ((0x80u32 | ((cp >> 12u32) & 0x3Fu32)) as u8) < 0x90u8)
            && !(((0xF0u32 | (cp >> 18u32)) as u8) == 0xF4u8 && ((0x80u32 | ((cp >> 12u32) & 0x3Fu32)) as u8) > 0x8Fu8)
            && (((((0xF0u32 | (cp >> 18u32)) as u8) & 0x07u8) as u32) << 18u32)
                | (((((0x80u32 | ((cp >> 12u32) & 0x3Fu32)) as u8) & 0x3Fu8) as u32) << 12u32)
                | (((((0x80u32 | ((cp >> 6u32) & 0x3Fu32)) as u8) & 0x3Fu8) as u32) << 6u32)
                | ((((0x80u32 | (cp & 0x3Fu32)) as u8) & 0x3Fu8) as u32) == cp
        ),
{
    if cp < 0x80u32 {
        assert((cp as u8) < 0x80u8) by(bit_vector) requires cp < 0x80u32;
    } else if cp < 0x800u32 {
        assert(
            0xC2u8 <= ((0xC0u32 | (cp >> 6u32)) as u8)
            && ((0xC0u32 | (cp >> 6u32)) as u8) < 0xE0u8
            && (((0x80u32 | (cp & 0x3Fu32)) as u8) & 0xC0u8) == 0x80u8
            && (((((0xC0u32 | (cp >> 6u32)) as u8) & 0x1Fu8) as u32) << 6u32)
                | ((((0x80u32 | (cp & 0x3Fu32)) as u8) & 0x3Fu8) as u32) == cp
        ) by(bit_vector) requires 0x80u32 <= cp && cp < 0x800u32;
    } else if cp < 0x10000u32 {
        assert(
            0xE0u8 <= ((0xE0u32 | (cp >> 12u32)) as u8)
            && ((0xE0u32 | (cp >> 12u32)) as u8) < 0xF0u8
            && (((0x80u32 | ((cp >> 6u32) & 0x3Fu32)) as u8) & 0xC0u8) == 0x80u8
            && (((0x80u32 | (cp & 0x3Fu32)) as u8) & 0xC0u8) == 0x80u8
            && !(((0xE0u32 | (cp >> 12u32)) as u8) == 0xE0u8 && ((0x80u32 | ((cp >> 6u32) & 0x3Fu32)) as u8) < 0xA0u8)
            && !(((0xE0u32 | (cp >> 12u32)) as u8) == 0xEDu8 && ((0x80u32 | ((cp >> 6u32) & 0x3Fu32)) as u8) >= 0xA0u8)
            && (((((0xE0u32 | (cp >> 12u32)) as u8) & 0x0Fu8) as u32) << 12u32)
                | (((((0x80u32 | ((cp >> 6u32) & 0x3Fu32)) as u8) & 0x3Fu8) as u32) << 6u32)
                | ((((0x80u32 | (cp & 0x3Fu32)) as u8) & 0x3Fu8) as u32) == cp
        ) by(bit_vector) requires 0x800u32 <= cp && cp < 0x10000u32, !(0xD800u32 <= cp && cp <= 0xDFFFu32);
    } else {
        assert(
            0xF0u8 <= ((0xF0u32 | (cp >> 18u32)) as u8)
            && ((0xF0u32 | (cp >> 18u32)) as u8) <= 0xF4u8
            && (((0x80u32 | ((cp >> 12u32) & 0x3Fu32)) as u8) & 0xC0u8) == 0x80u8
            && (((0x80u32 | ((cp >> 6u32) & 0x3Fu32)) as u8) & 0xC0u8) == 0x80u8
            && (((0x80u32 | (cp & 0x3Fu32)) as u8) & 0xC0u8) == 0x80u8
            && !(((0xF0u32 | (cp >> 18u32)) as u8) == 0xF0u8 && ((0x80u32 | ((cp >> 12u32) & 0x3Fu32)) as u8) < 0x90u8)
            && !(((0xF0u32 | (cp >> 18u32)) as u8) == 0xF4u8 && ((0x80u32 | ((cp >> 12u32) & 0x3Fu32)) as u8) > 0x8Fu8)
            && (((((0xF0u32 | (cp >> 18u32)) as u8) & 0x07u8) as u32) << 18u32)
                | (((((0x80u32 | ((cp >> 12u32) & 0x3Fu32)) as u8) & 0x3Fu8) as u32) << 12u32)
                | (((((0x80u32 | ((cp >> 6u32) & 0x3Fu32)) as u8) & 0x3Fu8) as u32) << 6u32)
                | ((((0x80u32 | (cp & 0x3Fu32)) as u8) & 0x3Fu8) as u32) == cp
        ) by(bit_vector) requires 0x10000u32 <= cp && cp <= 0x10FFFFu32;
    }
}

pub fn combine_surrogates(hi: u32, lo: u32) -> (res: Option<u32>)
    ensures
        (0xD800u32 <= hi && hi <= 0xDBFFu32 && 0xDC00u32 <= lo && lo <= 0xDFFFu32) <==> res.is_some(),
        res.is_some() ==> (0x10000u32 <= res.unwrap() && res.unwrap() <= 0x10FFFFu32),
        res.is_some() ==> res.unwrap() == 0x10000u32 + ((((hi - 0xD800u32) as u32) << 10u32) | ((lo - 0xDC00u32) as u32)),
{
    if 0xD800u32 <= hi && hi <= 0xDBFFu32 && 0xDC00u32 <= lo && lo <= 0xDFFFu32 {
        let h = hi - 0xD800u32;
        let l = lo - 0xDC00u32;
        proof {
            assert((h << 10u32) <= 0xFFFC00u32) by(bit_vector) requires h <= 0x3FFu32;
            assert(((h << 10u32) | l) <= 0xFFFFFu32) by(bit_vector) requires h <= 0x3FFu32, l <= 0x3FFu32;
        }
        let full = 0x10000u32 + ((h << 10u32) | l);
        Some(full)
    } else {
        None
    }
}

pub fn split_surrogate(cp: u32) -> (res: Option<(u16, u16)>)
    ensures
        (0x10000u32 <= cp && cp <= 0x10FFFFu32) <==> res.is_some(),
        res.is_some() ==> (
            0xD800u16 <= res.unwrap().0 && res.unwrap().0 <= 0xDBFFu16
            && 0xDC00u16 <= res.unwrap().1 && res.unwrap().1 <= 0xDFFFu16
        ),
{
    if cp < 0x10000u32 || cp > 0x10FFFFu32 {
        return None;
    }
    let u = cp - 0x10000u32;
    proof {
        assert((u >> 10u32) <= 0x3FFu32) by(bit_vector) requires u <= 0xFFFFFu32;
        assert((u & 0x3FFu32) <= 0x3FFu32) by(bit_vector) requires u <= 0xFFFFFu32;
    }
    let hi = (0xD800u32 + (u >> 10u32)) as u16;
    let lo = (0xDC00u32 + (u & 0x3FFu32)) as u16;
    Some((hi, lo))
}

pub proof fn lemma_surrogate_roundtrip(cp: u32)
    requires
        0x10000u32 <= cp && cp <= 0x10FFFFu32,
    ensures
        0x10000u32 + ((((cp - 0x10000u32) as u32 >> 10u32) << 10u32)
            | ((cp - 0x10000u32) as u32 & 0x3FFu32)) == cp,
{
    assert(
        0x10000u32 + ((((cp - 0x10000u32) as u32 >> 10u32) << 10u32)
            | ((cp - 0x10000u32) as u32 & 0x3FFu32)) == cp
    ) by(bit_vector) requires 0x10000u32 <= cp && cp <= 0x10FFFFu32;
}

} // verus!
