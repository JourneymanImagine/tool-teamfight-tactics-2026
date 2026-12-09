//! tool-teamfight-tactics-2026 weights table (build v7s9-9cfb3d).

pub const BUILD: &str = "v7s9-9cfb3d";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 7),
    ("utils", 9),
    ("misc", 5),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// 8tkc-9cda
