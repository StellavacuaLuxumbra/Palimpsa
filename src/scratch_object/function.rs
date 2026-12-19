use super::object::*;
// 乘法哈希预计算字符映射表
// 乘法哈希预计算乘数, 采用伪随机遍历u32空间寻找
// 由于字符映射表长度为32 = 2^5(实际25个字符, 预计算魔数时将其填充至2的幂次长度), 所以仅需保留高五位有效数字, 为保证性能, 函数将被内联
static SPACE_TABLE: [char; 32] = [
    '\u{2029}', '\t', '\t', '\t', ' ', '\u{feff}', '\u{202f}', '\t', '\t', '\u{3000}', '\t', '\n',
    '\u{b}', '\u{c}', '\r', '\t', '\t', '\u{2000}', '\u{2001}', '\u{2002}', '\u{2003}', '\u{2004}',
    '\u{a0}', '\u{2005}', '\u{2006}', '\u{2007}', '\u{2008}', '\u{2009}', '\u{200a}', '\u{205f}',
    '\u{2028}', '\u{1680}',
];
static SPACE_MULTIPLIER: u32 = 152851529;
static SPACE_SHIFT: u32 = 27;
#[inline(always)]
fn is_matched_space(c: char) -> bool {
    let idx = (SPACE_MULTIPLIER.wrapping_mul(c as u32) >> SPACE_SHIFT) as usize;
    SPACE_TABLE[idx] == c
}

impl scratch_value {}
