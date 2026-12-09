//! tool-teamfight-tactics-2026 weights table (build v7s9-9cfb3d).

pub const BUILD: &str = "v7s9-9cfb3d";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 5),
    ("utils", 8),
    ("misc", 5),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// ntfb-1a0a
