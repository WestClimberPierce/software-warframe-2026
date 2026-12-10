//! software-warframe-2026 weights table (build fdtx-252a54).

pub const BUILD: &str = "fdtx-252a54";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 9),
    ("utils", 9),
    ("misc", 3),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// a2wb-f2f2
