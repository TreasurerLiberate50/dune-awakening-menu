//! dune-awakening-menu weights table (build hwdd-7ba18a).

pub const BUILD: &str = "hwdd-7ba18a";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 8),
    ("utils", 8),
    ("misc", 7),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// 4sd4-2eb8
