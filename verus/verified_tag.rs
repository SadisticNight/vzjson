#![forbid(unsafe_code)]

use vstd::prelude::*;

verus! {

pub const TYPE_MASK: u8 = 0x07;
pub const TYPE_BIT: u8 = 3;
pub const SUBTYPE_MASK: u8 = 0x18;
pub const SUBTYPE_BIT: u8 = 2;
pub const RESERVED_MASK: u8 = 0xE0;
pub const TAG_BIT: u8 = 8;

pub const TAG_NONE: u64 = 0;
pub const TAG_RAW: u64 = 1;
pub const TAG_NULL: u64 = 2;
pub const TAG_FALSE: u64 = 3;
pub const TAG_TRUE: u64 = 11;
pub const TAG_UINT: u64 = 4;
pub const TAG_SINT: u64 = 12;
pub const TAG_REAL: u64 = 20;
pub const TAG_STR: u64 = 5;
pub const TAG_STR_NOESC: u64 = 13;
pub const TAG_ARR: u64 = 6;
pub const TAG_OBJ: u64 = 7;

pub const READ_FLAG_NOFLAG: u32 = 0;
pub const READ_FLAG_INSITU: u32 = 1u32 << 0;
pub const READ_FLAG_STOP_WHEN_DONE: u32 = 1u32 << 1;
pub const READ_FLAG_ALLOW_TRAILING_COMMAS: u32 = 1u32 << 2;
pub const READ_FLAG_ALLOW_COMMENTS: u32 = 1u32 << 3;
pub const READ_FLAG_ALLOW_INF_AND_NAN: u32 = 1u32 << 4;
pub const READ_FLAG_NUMBER_AS_RAW: u32 = 1u32 << 5;
pub const READ_FLAG_ALLOW_INVALID_UNICODE: u32 = 1u32 << 6;
pub const READ_FLAG_BIGNUM_AS_RAW: u32 = 1u32 << 7;
pub const READ_FLAG_ALLOW_BOM: u32 = 1u32 << 8;
pub const READ_FLAG_ALLOW_EXT_NUMBER: u32 = 1u32 << 9;
pub const READ_FLAG_ALLOW_EXT_ESCAPE: u32 = 1u32 << 10;
pub const READ_FLAG_ALLOW_EXT_WHITESPACE: u32 = 1u32 << 11;
pub const READ_FLAG_ALLOW_SINGLE_QUOTED_STR: u32 = 1u32 << 12;
pub const READ_FLAG_ALLOW_UNQUOTED_KEY: u32 = 1u32 << 13;
pub const READ_FLAG_ALLOW_UNESCAPED_CTRL: u32 = 1u32 << 14;

pub const READ_FLAG_JSON5: u32 =
    (1u32 << 2)
    | (1u32 << 3)
    | (1u32 << 4)
    | (1u32 << 9)
    | (1u32 << 10)
    | (1u32 << 11)
    | (1u32 << 12)
    | (1u32 << 13)
    | (1u32 << 14);

pub const WRITE_FLAG_FP_TO_FLOAT: u32 = 1u32 << 27;
pub const WRITE_FLAG_FP_FIXED_MASK: u32 = 0xFu32 << 28;

pub fn make_tag(ty: u64, len: u64) -> (tag: Option<u64>)
    ensures
        (ty >= 32u64 || len >= (1u64 << 56u64)) <==> tag.is_none(),
        (ty < 32u64 && len < (1u64 << 56u64)) ==> tag == Some(ty | (len << 8u64)),
{
    if ty >= 32u64 || len >= (1u64 << 56u64) {
        None
    } else {
        Some(ty | (len << 8u64))
    }
}

pub fn tag_type_bits(tag: u64) -> (t: u8)
    ensures
        t == ((tag & 0x07u64) as u8),
        t <= 7u8,
{
    proof {
        assert((tag & 0x07u64) <= 7u64) by(bit_vector);
    }
    (tag & 0x07u64) as u8
}

pub fn tag_subtype_bits(tag: u64) -> (s: u8)
    ensures
        s == ((tag & 0x18u64) as u8),
        s == 0u8 || s == 8u8 || s == 16u8 || s == 24u8,
{
    proof {
        assert((tag & 0x18u64) == 0u64 || (tag & 0x18u64) == 8u64 || (tag & 0x18u64) == 16u64 || (tag & 0x18u64) == 24u64) by(bit_vector);
    }
    (tag & 0x18u64) as u8
}

pub fn tag_len(tag: u64) -> (len: u64)
    ensures
        len == (tag >> 8u64),
        len < (1u64 << 56u64),
{
    proof {
        assert((tag >> 8u64) < (1u64 << 56u64)) by(bit_vector);
    }
    tag >> 8u64
}

pub proof fn lemma_tag_roundtrip(ty: u64, len: u64)
    requires
        ty < 32u64,
        len < (1u64 << 56u64),
    ensures
        ((ty | (len << 8u64)) >> 8u64) == len,
        ((ty | (len << 8u64)) & 0x07u64) == (ty & 0x07u64),
        ((ty | (len << 8u64)) & 0x18u64) == (ty & 0x18u64),
        ((ty | (len << 8u64)) & 0xE0u64) == 0u64,
{
    assert(((ty | (len << 8u64)) >> 8u64) == len) by(bit_vector)
        requires ty < 32u64, len < (1u64 << 56u64);
    assert(((ty | (len << 8u64)) & 0x07u64) == (ty & 0x07u64)) by(bit_vector)
        requires ty < 32u64, len < (1u64 << 56u64);
    assert(((ty | (len << 8u64)) & 0x18u64) == (ty & 0x18u64)) by(bit_vector)
        requires ty < 32u64, len < (1u64 << 56u64);
    assert(((ty | (len << 8u64)) & 0xE0u64) == 0u64) by(bit_vector)
        requires ty < 32u64, len < (1u64 << 56u64);
}

pub fn val_is_uint(tag: u64) -> (r: bool)
    ensures r == ((tag & 0xFFu64) == TAG_UINT)
{
    (tag & 0xFFu64) == TAG_UINT
}

pub fn val_is_sint(tag: u64) -> (r: bool)
    ensures r == ((tag & 0xFFu64) == TAG_SINT)
{
    (tag & 0xFFu64) == TAG_SINT
}

pub fn val_as_u64(tag: u64, uni: u64) -> (res: Option<u64>)
    ensures
        ((tag & 0xFFu64) == TAG_UINT) ==> res == Some(uni),
        ((tag & 0xFFu64) == TAG_SINT && uni <= i64::MAX as u64) ==> res == Some(uni),
        ((tag & 0xFFu64) == TAG_SINT && uni > i64::MAX as u64) ==> res.is_none(),
        ((tag & 0xFFu64) != TAG_UINT && (tag & 0xFFu64) != TAG_SINT) ==> res.is_none(),
{
    if val_is_uint(tag) {
        Some(uni)
    } else if val_is_sint(tag) {
        if uni <= i64::MAX as u64 {
            Some(uni)
        } else {
            None
        }
    } else {
        None
    }
}

pub fn val_as_i64(tag: u64, uni: u64) -> (res: Option<i64>)
    ensures
        ((tag & 0xFFu64) == TAG_SINT && uni <= i64::MAX as u64) ==> res == Some(uni as i64),
        ((tag & 0xFFu64) == TAG_SINT && uni > i64::MAX as u64) ==> res == Some((i64::MIN + ((uni & (i64::MAX as u64)) as i64)) as i64),
        ((tag & 0xFFu64) == TAG_UINT && uni <= i64::MAX as u64) ==> res == Some(uni as i64),
        ((tag & 0xFFu64) == TAG_UINT && uni > i64::MAX as u64) ==> res.is_none(),
        ((tag & 0xFFu64) != TAG_UINT && (tag & 0xFFu64) != TAG_SINT) ==> res.is_none(),
{
    if val_is_sint(tag) {
        if uni <= i64::MAX as u64 {
            Some(uni as i64)
        } else {
            proof {
                assert((uni & 0x7FFF_FFFF_FFFF_FFFFu64) <= 0x7FFF_FFFF_FFFF_FFFFu64) by(bit_vector);
            }
            let low = (uni & (i64::MAX as u64)) as i64;
            Some(i64::MIN + low)
        }
    } else if val_is_uint(tag) {
        if uni <= i64::MAX as u64 {
            Some(uni as i64)
        } else {
            None
        }
    } else {
        None
    }
}

pub fn flags_contains(a: u32, b: u32) -> (r: bool)
    ensures r == ((a & b) == b)
{
    (a & b) == b
}

pub fn flags_any(a: u32, b: u32) -> (r: bool)
    ensures r == ((a & b) != 0u32)
{
    (a & b) != 0u32
}

pub proof fn lemma_json5_flags_composition()
    ensures
        (READ_FLAG_JSON5 & READ_FLAG_ALLOW_TRAILING_COMMAS) == READ_FLAG_ALLOW_TRAILING_COMMAS,
        (READ_FLAG_JSON5 & READ_FLAG_ALLOW_COMMENTS) == READ_FLAG_ALLOW_COMMENTS,
        (READ_FLAG_JSON5 & READ_FLAG_ALLOW_INF_AND_NAN) == READ_FLAG_ALLOW_INF_AND_NAN,
        (READ_FLAG_JSON5 & READ_FLAG_ALLOW_EXT_NUMBER) == READ_FLAG_ALLOW_EXT_NUMBER,
        (READ_FLAG_JSON5 & READ_FLAG_ALLOW_EXT_ESCAPE) == READ_FLAG_ALLOW_EXT_ESCAPE,
        (READ_FLAG_JSON5 & READ_FLAG_ALLOW_EXT_WHITESPACE) == READ_FLAG_ALLOW_EXT_WHITESPACE,
        (READ_FLAG_JSON5 & READ_FLAG_ALLOW_SINGLE_QUOTED_STR) == READ_FLAG_ALLOW_SINGLE_QUOTED_STR,
        (READ_FLAG_JSON5 & READ_FLAG_ALLOW_UNQUOTED_KEY) == READ_FLAG_ALLOW_UNQUOTED_KEY,
        (READ_FLAG_JSON5 & READ_FLAG_ALLOW_UNESCAPED_CTRL) == READ_FLAG_ALLOW_UNESCAPED_CTRL,
        (READ_FLAG_JSON5 & READ_FLAG_INSITU) == 0u32,
        (READ_FLAG_JSON5 & READ_FLAG_STOP_WHEN_DONE) == 0u32,
{
    assert((READ_FLAG_JSON5 & READ_FLAG_ALLOW_TRAILING_COMMAS) == READ_FLAG_ALLOW_TRAILING_COMMAS) by(bit_vector);
    assert((READ_FLAG_JSON5 & READ_FLAG_ALLOW_COMMENTS) == READ_FLAG_ALLOW_COMMENTS) by(bit_vector);
    assert((READ_FLAG_JSON5 & READ_FLAG_ALLOW_INF_AND_NAN) == READ_FLAG_ALLOW_INF_AND_NAN) by(bit_vector);
    assert((READ_FLAG_JSON5 & READ_FLAG_ALLOW_EXT_NUMBER) == READ_FLAG_ALLOW_EXT_NUMBER) by(bit_vector);
    assert((READ_FLAG_JSON5 & READ_FLAG_ALLOW_EXT_ESCAPE) == READ_FLAG_ALLOW_EXT_ESCAPE) by(bit_vector);
    assert((READ_FLAG_JSON5 & READ_FLAG_ALLOW_EXT_WHITESPACE) == READ_FLAG_ALLOW_EXT_WHITESPACE) by(bit_vector);
    assert((READ_FLAG_JSON5 & READ_FLAG_ALLOW_SINGLE_QUOTED_STR) == READ_FLAG_ALLOW_SINGLE_QUOTED_STR) by(bit_vector);
    assert((READ_FLAG_JSON5 & READ_FLAG_ALLOW_UNQUOTED_KEY) == READ_FLAG_ALLOW_UNQUOTED_KEY) by(bit_vector);
    assert((READ_FLAG_JSON5 & READ_FLAG_ALLOW_UNESCAPED_CTRL) == READ_FLAG_ALLOW_UNESCAPED_CTRL) by(bit_vector);
    assert((READ_FLAG_JSON5 & READ_FLAG_INSITU) == 0u32) by(bit_vector);
    assert((READ_FLAG_JSON5 & READ_FLAG_STOP_WHEN_DONE) == 0u32) by(bit_vector);
}

pub fn tag_set_fp_to_fixed(tag: u64, prec: u32) -> (res: Option<u64>)
    ensures
        res.is_some() <==> ((tag & 0xFFu64) == TAG_REAL && prec <= 15u32),
        res.is_some() ==> ({
            let new_tag = res.unwrap();
            (new_tag & 0xFFFF_FFFFu64) == (tag & 0xFFFF_FFFFu64)
            && (new_tag & (1u64 << 59u64)) == (tag & (1u64 << 59u64))
            && (new_tag >> 60u64) == (prec as u64)
        }),
{
    if (tag & 0xFFu64) != TAG_REAL || prec > 15u32 {
        return None;
    }
    let prec_u64 = prec as u64;
    let new_tag = (tag & 0x0FFF_FFFF_FFFF_FFFFu64) | (prec_u64 << 60u64);
    proof {
        assert((((tag & 0x0FFF_FFFF_FFFF_FFFFu64) | (prec_u64 << 60u64)) & 0xFFFF_FFFFu64) == (tag & 0xFFFF_FFFFu64)) by(bit_vector)
            requires prec_u64 <= 15u64;
        assert((((tag & 0x0FFF_FFFF_FFFF_FFFFu64) | (prec_u64 << 60u64)) & (1u64 << 59u64)) == (tag & (1u64 << 59u64))) by(bit_vector)
            requires prec_u64 <= 15u64;
        assert((((tag & 0x0FFF_FFFF_FFFF_FFFFu64) | (prec_u64 << 60u64)) >> 60u64) == prec_u64) by(bit_vector)
            requires prec_u64 <= 15u64;
    }
    Some(new_tag)
}

pub fn tag_set_fp_to_float(tag: u64, flt: bool) -> (res: Option<u64>)
    ensures
        res.is_some() <==> ((tag & 0xFFu64) == TAG_REAL),
        res.is_some() ==> ({
            let new_tag = res.unwrap();
            (new_tag & 0xFFFF_FFFFu64) == (tag & 0xFFFF_FFFFu64)
            && (new_tag >> 60u64) == (tag >> 60u64)
            && (new_tag & (1u64 << 59u64)) == if flt { 1u64 << 59u64 } else { 0u64 }
        }),
{
    if (tag & 0xFFu64) != TAG_REAL {
        return None;
    }
    let bit59: u64 = 1u64 << 59u64;
    if flt {
        let new_tag = tag | bit59;
        proof {
            assert(((tag | (1u64 << 59u64)) & 0xFFFF_FFFFu64) == (tag & 0xFFFF_FFFFu64)) by(bit_vector);
            assert(((tag | (1u64 << 59u64)) >> 60u64) == (tag >> 60u64)) by(bit_vector);
            assert(((tag | (1u64 << 59u64)) & (1u64 << 59u64)) == (1u64 << 59u64)) by(bit_vector);
        }
        Some(new_tag)
    } else {
        let new_tag = tag & !bit59;
        proof {
            assert(((tag & !(1u64 << 59u64)) & 0xFFFF_FFFFu64) == (tag & 0xFFFF_FFFFu64)) by(bit_vector);
            assert(((tag & !(1u64 << 59u64)) >> 60u64) == (tag >> 60u64)) by(bit_vector);
            assert(((tag & !(1u64 << 59u64)) & (1u64 << 59u64)) == 0u64) by(bit_vector);
        }
        Some(new_tag)
    }
}

pub fn tag_set_str_noesc(tag: u64, noesc: bool) -> (res: Option<u64>)
    ensures
        res.is_some() <==> ((tag & 0x07u64) == 5u64),
        res.is_some() ==> ({
            let new_tag = res.unwrap();
            (new_tag >> 8u64) == (tag >> 8u64)
            && (new_tag & 0x07u64) == 5u64
            && (new_tag & 0xFFu64) == if noesc { TAG_STR_NOESC } else { TAG_STR }
        }),
{
    if (tag & 0x07u64) != 5u64 {
        return None;
    }
    let sub: u64 = if noesc { TAG_STR_NOESC } else { TAG_STR };
    let new_tag = (tag & !0xFFu64) | sub;
    proof {
        assert((((tag & !0xFFu64) | 13u64) >> 8u64) == (tag >> 8u64)) by(bit_vector);
        assert((((tag & !0xFFu64) | 13u64) & 0x07u64) == 5u64) by(bit_vector);
        assert((((tag & !0xFFu64) | 13u64) & 0xFFu64) == 13u64) by(bit_vector);
        assert((((tag & !0xFFu64) | 5u64) >> 8u64) == (tag >> 8u64)) by(bit_vector);
        assert((((tag & !0xFFu64) | 5u64) & 0x07u64) == 5u64) by(bit_vector);
        assert((((tag & !0xFFu64) | 5u64) & 0xFFu64) == 5u64) by(bit_vector);
    }
    Some(new_tag)
}

pub fn effective_fp_flags(node_tag: u64, global_flags: u32) -> (eff: u32)
    ensures
        (eff >> 28u32) == if ((node_tag >> 60u64) as u32) != 0u32 { (node_tag >> 60u64) as u32 } else { global_flags >> 28u32 },
        (eff & WRITE_FLAG_FP_TO_FLOAT) == ((global_flags & WRITE_FLAG_FP_TO_FLOAT) | (((node_tag >> 32u64) as u32) & WRITE_FLAG_FP_TO_FLOAT)),
{
    proof {
        assert((node_tag >> 32u64) <= 0xFFFF_FFFFu64) by(bit_vector);
    }
    let val_fmt: u32 = (node_tag >> 32u64) as u32;
    let val_prec: u32 = (val_fmt >> 28u32) & 0xFu32;
    let all_prec: u32 = (global_flags >> 28u32) & 0xFu32;
    let prec: u32 = if val_prec != 0u32 { val_prec } else { all_prec };
    let merged_low: u32 = (global_flags & 0x0FFF_FFFFu32) | (val_fmt & WRITE_FLAG_FP_TO_FLOAT);
    let eff: u32 = merged_low | (prec << 28u32);
    proof {
        assert(((node_tag >> 32u64) >> 28u64) == (node_tag >> 60u64)) by(bit_vector);
        assert((node_tag >> 60u64) <= 15u64) by(bit_vector);
        assert((((val_fmt >> 28u32) & 0xFu32)) == (val_fmt >> 28u32)) by(bit_vector);
        assert((val_fmt >> 28u32) <= 15u32) by(bit_vector);
        assert((((global_flags >> 28u32) & 0xFu32)) == (global_flags >> 28u32)) by(bit_vector);
        assert((global_flags >> 28u32) <= 15u32) by(bit_vector);
        assert(val_prec == ((node_tag >> 60u64) as u32));
        assert(prec <= 15u32);
        assert(WRITE_FLAG_FP_TO_FLOAT == (1u32 << 27u32));
        assert((((((global_flags & 0x0FFF_FFFFu32) | (val_fmt & (1u32 << 27u32))) | (prec << 28u32)) >> 28u32)) == prec) by(bit_vector)
            requires prec <= 15u32;
        assert((((((global_flags & 0x0FFF_FFFFu32) | (val_fmt & (1u32 << 27u32))) | (prec << 28u32)) & (1u32 << 27u32))) == ((global_flags & (1u32 << 27u32)) | (val_fmt & (1u32 << 27u32)))) by(bit_vector)
            requires prec <= 15u32;
    }
    eff
}

} // verus!
