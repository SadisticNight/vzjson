#![forbid(unsafe_code)]

use vstd::prelude::*;

verus! {

pub open spec fn is_ascii_digit_spec(b: u8) -> bool {
    b'0' <= b && b <= b'9'
}

pub open spec fn pack_u32_le_spec(b0: u8, b1: u8, b2: u8, b3: u8) -> u32 {
    (b0 as u32)
        | ((b1 as u32) << 8u32)
        | ((b2 as u32) << 16u32)
        | ((b3 as u32) << 24u32)
}

pub open spec fn pack_u64_le_spec(
    b0: u8, b1: u8, b2: u8, b3: u8,
    b4: u8, b5: u8, b6: u8, b7: u8,
) -> u64 {
    (b0 as u64)
        | ((b1 as u64) << 8u64)
        | ((b2 as u64) << 16u64)
        | ((b3 as u64) << 24u64)
        | ((b4 as u64) << 32u64)
        | ((b5 as u64) << 40u64)
        | ((b6 as u64) << 48u64)
        | ((b7 as u64) << 56u64)
}

proof fn lemma_swar4_digit_check(val: u32, b0: u8, b1: u8, b2: u8, b3: u8)
    requires
        val == pack_u32_le_spec(b0, b1, b2, b3),
    ensures
        (((val & 0xF0F0_F0F0u32) ^ 0x3030_3030u32)
            | ((val.wrapping_add(0x0606_0606u32) & 0xF0F0_F0F0u32) ^ 0x3030_3030u32)) == 0u32
        <==> (is_ascii_digit_spec(b0) && is_ascii_digit_spec(b1) && is_ascii_digit_spec(b2) && is_ascii_digit_spec(b3)),
{
    assert(
        ({
            let v = (b0 as u32) | ((b1 as u32) << 8u32) | ((b2 as u32) << 16u32) | ((b3 as u32) << 24u32);
            ((((v & 0xF0F0_F0F0u32) ^ 0x3030_3030u32)
                | ((v.wrapping_add(0x0606_0606u32) & 0xF0F0_F0F0u32) ^ 0x3030_3030u32)) == 0u32)
            <==> (b'0' <= b0 && b0 <= b'9' && b'0' <= b1 && b1 <= b'9' && b'0' <= b2 && b2 <= b'9' && b'0' <= b3 && b3 <= b'9')
        })
    ) by(bit_vector);
}

proof fn lemma_swar4_reduce(val: u32, b0: u8, b1: u8, b2: u8, b3: u8)
    requires
        val == pack_u32_le_spec(b0, b1, b2, b3),
        is_ascii_digit_spec(b0),
        is_ascii_digit_spec(b1),
        is_ascii_digit_spec(b2),
        is_ascii_digit_spec(b3),
    ensures
        ({
            let d0 = val & 0x0F0F_0F0Fu32;
            let d1 = (d0.wrapping_mul(10u32).wrapping_add(d0 >> 8u32)) & 0x00FF_00FFu32;
            let d2 = (d1.wrapping_mul(100u32).wrapping_add(d1 >> 16u32)) & 0x0000_FFFFu32;
            d2 == ((b0 - b'0') as u32) * 1000u32
                + ((b1 - b'0') as u32) * 100u32
                + ((b2 - b'0') as u32) * 10u32
                + ((b3 - b'0') as u32)
        }),
{
    assert(
        ({
            let v = (b0 as u32) | ((b1 as u32) << 8u32) | ((b2 as u32) << 16u32) | ((b3 as u32) << 24u32);
            let d0 = v & 0x0F0F_0F0Fu32;
            let d1 = (d0.wrapping_mul(10u32).wrapping_add(d0 >> 8u32)) & 0x00FF_00FFu32;
            let d2 = (d1.wrapping_mul(100u32).wrapping_add(d1 >> 16u32)) & 0x0000_FFFFu32;
            d2 == ((b0 - b'0') as u32) * 1000u32
                + ((b1 - b'0') as u32) * 100u32
                + ((b2 - b'0') as u32) * 10u32
                + ((b3 - b'0') as u32)
        })
    ) by(bit_vector)
        requires b'0' <= b0 && b0 <= b'9', b'0' <= b1 && b1 <= b'9', b'0' <= b2 && b2 <= b'9', b'0' <= b3 && b3 <= b'9';
}

pub fn swar_parse_4_digits(b0: u8, b1: u8, b2: u8, b3: u8) -> (res: Option<u32>)
    ensures
        res.is_some() <==> (
            is_ascii_digit_spec(b0) && is_ascii_digit_spec(b1)
            && is_ascii_digit_spec(b2) && is_ascii_digit_spec(b3)
        ),
        res.is_some() ==> res.unwrap() == (
            ((b0 - b'0') as u32) * 1000u32
            + ((b1 - b'0') as u32) * 100u32
            + ((b2 - b'0') as u32) * 10u32
            + ((b3 - b'0') as u32)
        ),
        res.is_some() ==> res.unwrap() < 10000u32,
{
    let val = (b0 as u32)
        | ((b1 as u32) << 8u32)
        | ((b2 as u32) << 16u32)
        | ((b3 as u32) << 24u32);
    let check = ((val & 0xF0F0_F0F0u32) ^ 0x3030_3030u32)
        | ((val.wrapping_add(0x0606_0606u32) & 0xF0F0_F0F0u32) ^ 0x3030_3030u32);
    proof {
        lemma_swar4_digit_check(val, b0, b1, b2, b3);
    }
    if check != 0u32 {
        return None;
    }
    let d0 = val & 0x0F0F_0F0Fu32;
    let d1 = (d0.wrapping_mul(10u32).wrapping_add(d0 >> 8u32)) & 0x00FF_00FFu32;
    let d2 = (d1.wrapping_mul(100u32).wrapping_add(d1 >> 16u32)) & 0x0000_FFFFu32;
    proof {
        lemma_swar4_reduce(val, b0, b1, b2, b3);
    }
    Some(d2)
}

proof fn lemma_swar8_digit_check(
    val: u64,
    b0: u8, b1: u8, b2: u8, b3: u8,
    b4: u8, b5: u8, b6: u8, b7: u8,
)
    requires
        val == pack_u64_le_spec(b0, b1, b2, b3, b4, b5, b6, b7),
    ensures
        (((val & 0xF0F0_F0F0_F0F0_F0F0u64) ^ 0x3030_3030_3030_3030u64)
            | ((val.wrapping_add(0x0606_0606_0606_0606u64) & 0xF0F0_F0F0_F0F0_F0F0u64) ^ 0x3030_3030_3030_3030u64)) == 0u64
        <==> (
            is_ascii_digit_spec(b0) && is_ascii_digit_spec(b1)
            && is_ascii_digit_spec(b2) && is_ascii_digit_spec(b3)
            && is_ascii_digit_spec(b4) && is_ascii_digit_spec(b5)
            && is_ascii_digit_spec(b6) && is_ascii_digit_spec(b7)
        ),
{
    assert(
        ({
            let v = (b0 as u64)
                | ((b1 as u64) << 8u64)
                | ((b2 as u64) << 16u64)
                | ((b3 as u64) << 24u64)
                | ((b4 as u64) << 32u64)
                | ((b5 as u64) << 40u64)
                | ((b6 as u64) << 48u64)
                | ((b7 as u64) << 56u64);
            ((((v & 0xF0F0_F0F0_F0F0_F0F0u64) ^ 0x3030_3030_3030_3030u64)
                | ((v.wrapping_add(0x0606_0606_0606_0606u64) & 0xF0F0_F0F0_F0F0_F0F0u64) ^ 0x3030_3030_3030_3030u64)) == 0u64)
            <==> (
                b'0' <= b0 && b0 <= b'9' && b'0' <= b1 && b1 <= b'9'
                && b'0' <= b2 && b2 <= b'9' && b'0' <= b3 && b3 <= b'9'
                && b'0' <= b4 && b4 <= b'9' && b'0' <= b5 && b5 <= b'9'
                && b'0' <= b6 && b6 <= b'9' && b'0' <= b7 && b7 <= b'9'
            )
        })
    ) by(bit_vector);
}

proof fn lemma_swar8_stage1(
    val: u64,
    b0: u8, b1: u8, b2: u8, b3: u8,
    b4: u8, b5: u8, b6: u8, b7: u8,
)
    requires
        val == pack_u64_le_spec(b0, b1, b2, b3, b4, b5, b6, b7),
        is_ascii_digit_spec(b0), is_ascii_digit_spec(b1),
        is_ascii_digit_spec(b2), is_ascii_digit_spec(b3),
        is_ascii_digit_spec(b4), is_ascii_digit_spec(b5),
        is_ascii_digit_spec(b6), is_ascii_digit_spec(b7),
    ensures
        ({
            let d0 = val & 0x0F0F_0F0F_0F0F_0F0Fu64;
            let d1 = (d0.wrapping_mul(10u64).wrapping_add(d0 >> 8u64)) & 0x00FF_00FF_00FF_00FFu64;
            let p0 = (((b0 - b'0') as u64) * 10u64 + ((b1 - b'0') as u64)) as u64;
            let p1 = (((b2 - b'0') as u64) * 10u64 + ((b3 - b'0') as u64)) as u64;
            let p2 = (((b4 - b'0') as u64) * 10u64 + ((b5 - b'0') as u64)) as u64;
            let p3 = (((b6 - b'0') as u64) * 10u64 + ((b7 - b'0') as u64)) as u64;
            d1 == (p0 | (p1 << 16u64) | (p2 << 32u64) | (p3 << 48u64))
        }),
{
    assert(
        ({
            let v = (b0 as u64)
                | ((b1 as u64) << 8u64)
                | ((b2 as u64) << 16u64)
                | ((b3 as u64) << 24u64)
                | ((b4 as u64) << 32u64)
                | ((b5 as u64) << 40u64)
                | ((b6 as u64) << 48u64)
                | ((b7 as u64) << 56u64);
            let d0 = v & 0x0F0F_0F0F_0F0F_0F0Fu64;
            let d1 = (d0.wrapping_mul(10u64).wrapping_add(d0 >> 8u64)) & 0x00FF_00FF_00FF_00FFu64;
            let p0 = (((b0 - b'0') as u64) * 10u64 + ((b1 - b'0') as u64)) as u64;
            let p1 = (((b2 - b'0') as u64) * 10u64 + ((b3 - b'0') as u64)) as u64;
            let p2 = (((b4 - b'0') as u64) * 10u64 + ((b5 - b'0') as u64)) as u64;
            let p3 = (((b6 - b'0') as u64) * 10u64 + ((b7 - b'0') as u64)) as u64;
            d1 == (p0 | (p1 << 16u64) | (p2 << 32u64) | (p3 << 48u64))
        })
    ) by(bit_vector)
        requires
            b'0' <= b0 && b0 <= b'9', b'0' <= b1 && b1 <= b'9',
            b'0' <= b2 && b2 <= b'9', b'0' <= b3 && b3 <= b'9',
            b'0' <= b4 && b4 <= b'9', b'0' <= b5 && b5 <= b'9',
            b'0' <= b6 && b6 <= b'9', b'0' <= b7 && b7 <= b'9';
}

proof fn lemma_swar8_stage2_3(p0: u64, p1: u64, p2: u64, p3: u64)
    requires
        p0 < 100u64, p1 < 100u64, p2 < 100u64, p3 < 100u64,
    ensures
        ({
            let d1 = p0 | (p1 << 16u64) | (p2 << 32u64) | (p3 << 48u64);
            let d2 = (d1.wrapping_mul(100u64).wrapping_add(d1 >> 16u64)) & 0x0000_FFFF_0000_FFFFu64;
            let d3 = (d2.wrapping_mul(10000u64).wrapping_add(d2 >> 32u64)) & 0x0000_0000_FFFF_FFFFu64;
            d3 == ((p0 * 100u64 + p1) * 10000u64 + (p2 * 100u64 + p3))
        }),
{
    assert(
        ({
            let d1 = p0 | (p1 << 16u64) | (p2 << 32u64) | (p3 << 48u64);
            let d2 = (d1.wrapping_mul(100u64).wrapping_add(d1 >> 16u64)) & 0x0000_FFFF_0000_FFFFu64;
            let d3 = (d2.wrapping_mul(10000u64).wrapping_add(d2 >> 32u64)) & 0x0000_0000_FFFF_FFFFu64;
            d3 == ((p0 * 100u64 + p1) * 10000u64 + (p2 * 100u64 + p3))
        })
    ) by(bit_vector)
        requires p0 < 100u64, p1 < 100u64, p2 < 100u64, p3 < 100u64;
}

pub fn swar_parse_8_digits(b: [u8; 8]) -> (res: Option<u64>)
    ensures
        res.is_some() <==> (
            is_ascii_digit_spec(b[0]) && is_ascii_digit_spec(b[1])
            && is_ascii_digit_spec(b[2]) && is_ascii_digit_spec(b[3])
            && is_ascii_digit_spec(b[4]) && is_ascii_digit_spec(b[5])
            && is_ascii_digit_spec(b[6]) && is_ascii_digit_spec(b[7])
        ),
        res.is_some() ==> res.unwrap() == (
            ((b[0] - b'0') as u64) * 10_000_000u64
            + ((b[1] - b'0') as u64) * 1_000_000u64
            + ((b[2] - b'0') as u64) * 100_000u64
            + ((b[3] - b'0') as u64) * 10_000u64
            + ((b[4] - b'0') as u64) * 1_000u64
            + ((b[5] - b'0') as u64) * 100u64
            + ((b[6] - b'0') as u64) * 10u64
            + ((b[7] - b'0') as u64)
        ),
        res.is_some() ==> res.unwrap() < 100_000_000u64,
{
    let val = (b[0] as u64)
        | ((b[1] as u64) << 8u64)
        | ((b[2] as u64) << 16u64)
        | ((b[3] as u64) << 24u64)
        | ((b[4] as u64) << 32u64)
        | ((b[5] as u64) << 40u64)
        | ((b[6] as u64) << 48u64)
        | ((b[7] as u64) << 56u64);
    let check = ((val & 0xF0F0_F0F0_F0F0_F0F0u64) ^ 0x3030_3030_3030_3030u64)
        | ((val.wrapping_add(0x0606_0606_0606_0606u64) & 0xF0F0_F0F0_F0F0_F0F0u64) ^ 0x3030_3030_3030_3030u64);
    proof {
        lemma_swar8_digit_check(val, b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]);
    }
    if check != 0u64 {
        return None;
    }
    let d0 = val & 0x0F0F_0F0F_0F0F_0F0Fu64;
    let d1 = (d0.wrapping_mul(10u64).wrapping_add(d0 >> 8u64)) & 0x00FF_00FF_00FF_00FFu64;
    let d2 = (d1.wrapping_mul(100u64).wrapping_add(d1 >> 16u64)) & 0x0000_FFFF_0000_FFFFu64;
    let d3 = (d2.wrapping_mul(10000u64).wrapping_add(d2 >> 32u64)) & 0x0000_0000_FFFF_FFFFu64;
    proof {
        let p0 = (((b[0] - b'0') as u64) * 10u64 + ((b[1] - b'0') as u64)) as u64;
        let p1 = (((b[2] - b'0') as u64) * 10u64 + ((b[3] - b'0') as u64)) as u64;
        let p2 = (((b[4] - b'0') as u64) * 10u64 + ((b[5] - b'0') as u64)) as u64;
        let p3 = (((b[6] - b'0') as u64) * 10u64 + ((b[7] - b'0') as u64)) as u64;
        lemma_swar8_stage1(val, b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]);
        lemma_swar8_stage2_3(p0, p1, p2, p3);
    }
    Some(d3)
}

pub open spec fn lane_byte_spec(chunk: u64, k: u64) -> u8 {
    ((chunk >> (k * 8u64)) & 0xFFu64) as u8
}

pub fn repeat_byte_u64(b: u8) -> (mask: u64)
    ensures
        mask == (
            (b as u64)
            | ((b as u64) << 8u64)
            | ((b as u64) << 16u64)
            | ((b as u64) << 24u64)
            | ((b as u64) << 32u64)
            | ((b as u64) << 40u64)
            | ((b as u64) << 48u64)
            | ((b as u64) << 56u64)
        ),
{
    let v = b as u64;
    v | (v << 8u64) | (v << 16u64) | (v << 24u64)
        | (v << 32u64) | (v << 40u64) | (v << 48u64) | (v << 56u64)
}

pub fn swar_has_byte(chunk: u64, target: u8) -> (mask: u64)
    ensures
        (mask != 0u64) <==> (
            lane_byte_spec(chunk, 0u64) == target
            || lane_byte_spec(chunk, 1u64) == target
            || lane_byte_spec(chunk, 2u64) == target
            || lane_byte_spec(chunk, 3u64) == target
            || lane_byte_spec(chunk, 4u64) == target
            || lane_byte_spec(chunk, 5u64) == target
            || lane_byte_spec(chunk, 6u64) == target
            || lane_byte_spec(chunk, 7u64) == target
        ),
{
    let tmask = repeat_byte_u64(target);
    let x = chunk ^ tmask;
    let res = x.wrapping_sub(0x0101_0101_0101_0101u64) & !x & 0x8080_8080_8080_8080u64;
    proof {
        assert(
            ({
                let tm = (target as u64)
                    | ((target as u64) << 8u64)
                    | ((target as u64) << 16u64)
                    | ((target as u64) << 24u64)
                    | ((target as u64) << 32u64)
                    | ((target as u64) << 40u64)
                    | ((target as u64) << 48u64)
                    | ((target as u64) << 56u64);
                let xv = chunk ^ tm;
                let r = xv.wrapping_sub(0x0101_0101_0101_0101u64) & !xv & 0x8080_8080_8080_8080u64;
                (r != 0u64) <==> (
                    ((chunk & 0xFFu64) as u8) == target
                    || (((chunk >> 8u64) & 0xFFu64) as u8) == target
                    || (((chunk >> 16u64) & 0xFFu64) as u8) == target
                    || (((chunk >> 24u64) & 0xFFu64) as u8) == target
                    || (((chunk >> 32u64) & 0xFFu64) as u8) == target
                    || (((chunk >> 40u64) & 0xFFu64) as u8) == target
                    || (((chunk >> 48u64) & 0xFFu64) as u8) == target
                    || (((chunk >> 56u64) & 0xFFu64) as u8) == target
                )
            })
        ) by(bit_vector);
        assert(lane_byte_spec(chunk, 0u64) == ((chunk & 0xFFu64) as u8)) by(bit_vector);
        assert(lane_byte_spec(chunk, 1u64) == (((chunk >> 8u64) & 0xFFu64) as u8));
        assert(lane_byte_spec(chunk, 2u64) == (((chunk >> 16u64) & 0xFFu64) as u8));
        assert(lane_byte_spec(chunk, 3u64) == (((chunk >> 24u64) & 0xFFu64) as u8));
        assert(lane_byte_spec(chunk, 4u64) == (((chunk >> 32u64) & 0xFFu64) as u8));
        assert(lane_byte_spec(chunk, 5u64) == (((chunk >> 40u64) & 0xFFu64) as u8));
        assert(lane_byte_spec(chunk, 6u64) == (((chunk >> 48u64) & 0xFFu64) as u8));
        assert(lane_byte_spec(chunk, 7u64) == (((chunk >> 56u64) & 0xFFu64) as u8));
    }
    res
}

pub fn swar_has_hi_or_ctrl(chunk: u64) -> (mask: u64)
    ensures
        (mask != 0u64) <==> (
            (lane_byte_spec(chunk, 0u64) < 0x20u8 || lane_byte_spec(chunk, 0u64) >= 0x80u8)
            || (lane_byte_spec(chunk, 1u64) < 0x20u8 || lane_byte_spec(chunk, 1u64) >= 0x80u8)
            || (lane_byte_spec(chunk, 2u64) < 0x20u8 || lane_byte_spec(chunk, 2u64) >= 0x80u8)
            || (lane_byte_spec(chunk, 3u64) < 0x20u8 || lane_byte_spec(chunk, 3u64) >= 0x80u8)
            || (lane_byte_spec(chunk, 4u64) < 0x20u8 || lane_byte_spec(chunk, 4u64) >= 0x80u8)
            || (lane_byte_spec(chunk, 5u64) < 0x20u8 || lane_byte_spec(chunk, 5u64) >= 0x80u8)
            || (lane_byte_spec(chunk, 6u64) < 0x20u8 || lane_byte_spec(chunk, 6u64) >= 0x80u8)
            || (lane_byte_spec(chunk, 7u64) < 0x20u8 || lane_byte_spec(chunk, 7u64) >= 0x80u8)
        ),
{
    let res = (chunk & 0x8080_8080_8080_8080u64)
        | (chunk.wrapping_sub(0x2020_2020_2020_2020u64) & !chunk & 0x8080_8080_8080_8080u64);
    proof {
        assert(
            ({
                let r = (chunk & 0x8080_8080_8080_8080u64)
                    | (chunk.wrapping_sub(0x2020_2020_2020_2020u64) & !chunk & 0x8080_8080_8080_8080u64);
                (r != 0u64) <==> (
                    (((chunk & 0xFFu64) as u8) < 0x20u8 || ((chunk & 0xFFu64) as u8) >= 0x80u8)
                    || ((((chunk >> 8u64) & 0xFFu64) as u8) < 0x20u8 || (((chunk >> 8u64) & 0xFFu64) as u8) >= 0x80u8)
                    || ((((chunk >> 16u64) & 0xFFu64) as u8) < 0x20u8 || (((chunk >> 16u64) & 0xFFu64) as u8) >= 0x80u8)
                    || ((((chunk >> 24u64) & 0xFFu64) as u8) < 0x20u8 || (((chunk >> 24u64) & 0xFFu64) as u8) >= 0x80u8)
                    || ((((chunk >> 32u64) & 0xFFu64) as u8) < 0x20u8 || (((chunk >> 32u64) & 0xFFu64) as u8) >= 0x80u8)
                    || ((((chunk >> 40u64) & 0xFFu64) as u8) < 0x20u8 || (((chunk >> 40u64) & 0xFFu64) as u8) >= 0x80u8)
                    || ((((chunk >> 48u64) & 0xFFu64) as u8) < 0x20u8 || (((chunk >> 48u64) & 0xFFu64) as u8) >= 0x80u8)
                    || ((((chunk >> 56u64) & 0xFFu64) as u8) < 0x20u8 || (((chunk >> 56u64) & 0xFFu64) as u8) >= 0x80u8)
                )
            })
        ) by(bit_vector);
        assert(lane_byte_spec(chunk, 0u64) == ((chunk & 0xFFu64) as u8)) by(bit_vector);
        assert(lane_byte_spec(chunk, 1u64) == (((chunk >> 8u64) & 0xFFu64) as u8));
        assert(lane_byte_spec(chunk, 2u64) == (((chunk >> 16u64) & 0xFFu64) as u8));
        assert(lane_byte_spec(chunk, 3u64) == (((chunk >> 24u64) & 0xFFu64) as u8));
        assert(lane_byte_spec(chunk, 4u64) == (((chunk >> 32u64) & 0xFFu64) as u8));
        assert(lane_byte_spec(chunk, 5u64) == (((chunk >> 40u64) & 0xFFu64) as u8));
        assert(lane_byte_spec(chunk, 6u64) == (((chunk >> 48u64) & 0xFFu64) as u8));
        assert(lane_byte_spec(chunk, 7u64) == (((chunk >> 56u64) & 0xFFu64) as u8));
    }
    res
}

} // verus!
