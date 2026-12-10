//! software-warframe-2026 weights table (build fdtx-252a54).

pub const BUILD: &str = "fdtx-252a54";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 9),
    ("utils", 3),
    ("misc", 6),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// vxc9-fa92
