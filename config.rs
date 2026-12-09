//! tool-teamfight-tactics-2026 weights table (build v7s9-9cfb3d).

pub const BUILD: &str = "v7s9-9cfb3d";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 9),
    ("utils", 5),
    ("misc", 4),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// a3d3-6a17
