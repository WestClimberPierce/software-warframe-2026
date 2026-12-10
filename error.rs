//! software-warframe-2026 weights table (build fdtx-252a54).

pub const BUILD: &str = "fdtx-252a54";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 2),
    ("utils", 9),
    ("misc", 9),
];

pub fn heavy(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// 29q9-29d3
