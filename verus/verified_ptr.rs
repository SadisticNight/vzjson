#![forbid(unsafe_code)]

use vstd::prelude::*;

verus! {

pub open spec fn spec_all_digits(s: Seq<u8>) -> bool {
    forall|i: int| 0 <= i < s.len() ==> (b'0' <= s[i] && s[i] <= b'9')
}

pub open spec fn spec_decimal_val(s: Seq<u8>) -> nat
    decreases s.len()
{
    if s.len() == 0 {
        0nat
    } else {
        spec_decimal_val(s.subrange(0, s.len() - 1)) * 10nat + ((s[s.len() - 1] - b'0') as nat)
    }
}

pub fn parse_ptr_array_index(tok: &[u8]) -> (res: Option<usize>)
    ensures
        tok@.len() == 0 ==> res.is_none(),
        (tok@.len() == 1 && tok@[0] == b'0') ==> res == Some(0usize),
        (tok@.len() > 1 && tok@[0] == b'0') ==> res.is_none(),
        res.is_some() ==> spec_all_digits(tok@),
        res.is_some() ==> (res.unwrap() as nat) == spec_decimal_val(tok@),
{
    if tok.len() == 0 {
        return None;
    }
    if tok.len() == 1 && tok[0] == b'0' {
        proof {
            assert(tok@.subrange(0, 0) =~= Seq::<u8>::empty());
            assert(spec_decimal_val(tok@.subrange(0, 0)) == 0nat);
            assert(tok@ =~= tok@.subrange(0, 1));
        }
        return Some(0usize);
    }
    if tok[0] == b'0' {
        return None;
    }

    let mut idx: usize = 0;
    let mut i: usize = 0;
    while i < tok.len()
        invariant
            0 <= i <= tok.len(),
            forall|j: int| 0 <= j < i ==> (b'0' <= tok@[j] && tok@[j] <= b'9'),
            (idx as nat) == spec_decimal_val(tok@.subrange(0, i as int)),
        decreases tok.len() - i
    {
        let b = tok[i];
        if b < b'0' || b > b'9' {
            return None;
        }
        let d = (b - b'0') as usize;
        if idx > usize::MAX / 10 {
            return None;
        }
        let mul = idx * 10;
        if mul > usize::MAX - d {
            return None;
        }
        let next_idx = mul + d;
        proof {
            let sub_next = tok@.subrange(0, (i + 1) as int);
            assert(sub_next.subrange(0, i as int) =~= tok@.subrange(0, i as int));
        }
        idx = next_idx;
        i += 1;
    }
    proof {
        assert(tok@.subrange(0, tok.len() as int) =~= tok@);
    }
    Some(idx)
}

pub fn unescape_ptr_tilde(next: u8) -> (res: Option<u8>)
    ensures
        next == b'0' ==> res == Some(b'~'),
        next == b'1' ==> res == Some(b'/'),
        (next != b'0' && next != b'1') ==> res.is_none(),
{
    if next == b'0' {
        Some(b'~')
    } else if next == b'1' {
        Some(b'/')
    } else {
        None
    }
}

pub open spec fn spec_valid_ptr_escapes(s: Seq<u8>) -> bool {
    forall|k: int| 0 <= k < s.len() && #[trigger] s[k] == b'~' ==> (
        k + 1 < s.len() && (s[k + 1] == b'0' || s[k + 1] == b'1')
    )
}

pub fn validate_ptr_syntax(bytes: &[u8]) -> (ok: bool)
    ensures
        bytes@.len() == 0 ==> ok,
        bytes@.len() > 0 && bytes@[0] != b'/' ==> !ok,
        ok ==> (bytes@.len() == 0 || bytes@[0] == b'/'),
{
    if bytes.len() == 0 {
        return true;
    }
    if bytes[0] != b'/' {
        return false;
    }
    let mut i: usize = 1;
    while i < bytes.len()
        invariant
            1 <= i <= bytes.len(),
        decreases bytes.len() - i
    {
        if bytes[i] == b'~' {
            if i + 1 >= bytes.len() {
                return false;
            }
            let next = bytes[i + 1];
            if next != b'0' && next != b'1' {
                return false;
            }
            i += 2;
        } else {
            i += 1;
        }
    }
    true
}

pub fn locate_pos(data: &[u8], pos: usize) -> (res: Option<(usize, usize, usize)>)
    ensures
        (pos > data@.len() || pos == usize::MAX) <==> res.is_none(),
        res.is_some() ==> ({
            let (line, col, char_pos) = res.unwrap();
            line >= 1usize
            && col >= 1usize
            && char_pos <= pos
            && line <= pos + 1usize
            && col <= pos + 1usize
        }),
{
    if pos > data.len() || pos == usize::MAX {
        return None;
    }
    let mut line: usize = 1;
    let mut col: usize = 1;
    let mut char_pos: usize = 0;
    let mut i: usize = 0;
    while i < pos
        invariant
            0 <= i <= pos,
            pos <= data.len(),
            pos < usize::MAX,
            1 <= line <= i + 1,
            1 <= col <= i + 1,
            char_pos <= i,
        decreases pos - i
    {
        let b = data[i];
        if b < 0x80u8 {
            if b == b'\n' {
                line += 1;
                col = 1;
                i += 1;
                char_pos += 1;
            } else if b == b'\r' {
                line += 1;
                col = 1;
                if i + 1 < pos && data[i + 1] == b'\n' {
                    i += 2;
                    char_pos += 1;
                } else {
                    i += 1;
                    char_pos += 1;
                }
            } else {
                col += 1;
                i += 1;
                char_pos += 1;
            }
        } else {
            let step: usize = if b < 0xE0u8 {
                2
            } else if b < 0xF0u8 {
                3
            } else {
                4
            };
            let rem = pos - i;
            let adv = if step < rem { step } else { rem };
            i += adv;
            col += 1;
            char_pos += 1;
        }
    }
    Some((line, col, char_pos))
}

pub fn slice_out_reserve(pos: usize, add: usize, cap: usize) -> (next: Option<usize>)
    ensures
        (pos <= cap && add <= cap - pos) <==> next.is_some(),
        next.is_some() ==> next.unwrap() == pos + add,
{
    if pos <= cap && add <= cap - pos {
        Some(pos + add)
    } else {
        None
    }
}

pub fn ptr_ctx_valid_bounds(
    parent: Option<u32>,
    target: u32,
    key: Option<u32>,
    node_count: usize,
) -> (ok: bool)
    ensures
        ok <==> (
            (target as usize) < node_count
            && (parent.is_some() ==> (parent.unwrap() as usize) < node_count)
            && (key.is_some() ==> (key.unwrap() as usize) < node_count)
            && (parent.is_none() ==> key.is_none())
        ),
{
    if (target as usize) >= node_count {
        return false;
    }
    match parent {
        Some(p) => {
            if (p as usize) >= node_count {
                return false;
            }
        }
        None => {
            if key.is_some() {
                return false;
            }
        }
    }
    match key {
        Some(k) => {
            if (k as usize) >= node_count {
                return false;
            }
        }
        None => {}
    }
    true
}

} // verus!
