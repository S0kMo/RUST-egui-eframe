use rand::Rng;
use std::path::Path;

const FAKE_STRINGS: [&str; 10] = [
    "Local\\PhantomRuntimeState",
    "Cache\\index-dir",
    "Sync Data\\LevelDB",
    "SegmentationPlatform\\SegmentInfoDB",
    "optimization_guide_model_store",
    "Network\\Network Persistent State",
    "blob_storage",
    "Safe Browsing Cookies",
    "component_crx_cache",
    "Extension State",
];

pub fn xor_encode(text: &str, key: u8) -> String {
    text.as_bytes()
        .iter()
        .map(|b| format!("0x{:02x}", b ^ key))
        .collect::<Vec<_>>()
        .join(", ")
}

pub fn valid_ico(p: &Path) -> bool {
    match std::fs::read(p) {
        Ok(b) => b.len() >= 6 && b[..4] == [0, 0, 1, 0] && u16::from_le_bytes([b[4], b[5]]) > 0,
        Err(_) => false,
    }
}

pub fn hex(n: usize) -> String {
    let mut r = rand::thread_rng();
    (0..n).map(|_| format!("{:02x}", r.gen::<u8>())).collect()
}

/// Returns (preamble, call sites).
pub fn gen_junk(level: u8, rng: &mut impl Rng) -> (String, String) {
    let mut pre = String::new();
    let mut calls = String::new();
    if level == 0 {
        return (pre, calls);
    }
    for i in 0..level * 2 {
        let c: u32 = rng.gen_range(0x10000..=0xFFFF_FFFF);
        let d: u32 = rng.gen_range(0x10000..=0xFFFF_FFFF);
        let s: u32 = rng.gen_range(1..63);
        let m: u32 = 1 << rng.gen_range(0..12);
        let r: u32 = rng.gen_range(1..63);
        pre.push_str(&format!(
            "\n#[inline(never)]\n#[allow(dead_code)]\n\
             fn j{i}(seed: u64) -> u64 {{\n    \
             let a = seed.wrapping_mul(0x{c:08X}u64) ^ 0x{d:08X}u64;\n    \
             let b = (a << {s}) | (a >> (64 - {s}));\n    \
             if b & 0x{m:X} == 0 {{ a.rotate_left({r}) }} else {{ b ^ a }}\n}}\n"
        ));
        calls.push_str(&format!(
            "    std::hint::black_box(j{i}(0x{:08X}));\n",
            rng.gen::<u32>()
        ));
    }
    if level >= 2 {
        for i in 0..level {
            let k: u8 = rng.gen_range(1..=254);
            let seed: u32 = rng.gen_range(1..9999);
            let s = FAKE_STRINGS[rng.gen_range(0..FAKE_STRINGS.len())];
            pre.push_str(&format!(
                "\n#[inline(never)]\n#[allow(dead_code)]\n\
                 fn d{i}(s: &str) -> usize {{\n    \
                 let mut n = {seed}usize;\n    \
                 for b in s.bytes() {{ n = n.wrapping_add(b as usize ^ {k}); }}\n    n\n}}\n"
            ));
            calls.push_str(&format!("    let _ = d{i}(\"{s}\");\n"));
        }
    }
    (pre, calls)
}