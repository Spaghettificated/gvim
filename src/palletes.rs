use image::Rgba;


// https://lospec.com/palette-list/beetbit
pub const BEEBIT: [u32; 16] = [
    0x23060fFFu32, // the last color put as first
    0xfff5b5FFu32,
    0x38be77FFu32,
    0x228f55FFu32,
    0x126133FFu32,
    0x74740aFFu32,
    0xb2ad14FFu32,
    0xffbe3fFFu32,
    0xd16110FFu32,
    0x872506FFu32,
    0x58061eFFu32,
    0x910631FFu32,
    0xf1164bFFu32,
    0xa98fa3FFu32,
    0x6e4d70FFu32,
    0x471847FFu32,
];

// pallete: https://lospec.com/palette-list/rust-gold-8
pub const RUST_GOLD: [u32; 8] = [
    0xf6cd26ffu32,
    0xac6b26ffu32,
    0x563226ffu32,
    0x331c17ffu32,
    0xbb7f57ffu32,
    0x725956ffu32,
    0x393939ffu32,
    0x202020ffu32,
];

type Pallete = Vec<Rgba<u8>>;


pub fn u32_to_rgba(c: u32) -> Rgba<u8> { Rgba::from(u32::to_be_bytes(c)) }
pub fn palette_from_raw(raw: &[u32]) -> Pallete { raw.into_iter().map(|&c| u32_to_rgba(c)).collect() }