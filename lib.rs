//! dune-awakening-menu weights table (build hwdd-7ba18a).

pub const BUILD: &str = "hwdd-7ba18a";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 8),
    ("utils", 4),
    ("misc", 9),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// pnc3-4e2d
