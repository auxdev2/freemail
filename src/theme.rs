//! Colours, kept in one place so the window looks like one thing.

use eframe::egui::Color32;

pub const WHITE: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);
pub const PANEL: Color32 = Color32::from_rgb(0xF6, 0xF8, 0xFC);
pub const SEARCH: Color32 = Color32::from_rgb(0xE9, 0xEE, 0xF6);
pub const SELECTED: Color32 = Color32::from_rgb(0xD3, 0xE3, 0xFD);
pub const TEXT: Color32 = Color32::from_rgb(0x20, 0x21, 0x24);
pub const MUTED: Color32 = Color32::from_rgb(0x5F, 0x63, 0x68);
pub const BLUE: Color32 = Color32::from_rgb(0x0B, 0x57, 0xD0);
pub const BORDER: Color32 = Color32::from_rgb(0xE0, 0xE3, 0xE7);

const AVATARS: [Color32; 8] = [
    Color32::from_rgb(0x1A, 0x73, 0xE8),
    Color32::from_rgb(0xE8, 0x71, 0x0A),
    Color32::from_rgb(0x0F, 0x9D, 0x58),
    Color32::from_rgb(0xA1, 0x42, 0xF4),
    Color32::from_rgb(0xD9, 0x30, 0x25),
    Color32::from_rgb(0x00, 0x88, 0x8A),
    Color32::from_rgb(0xC5, 0x22, 0x1F),
    Color32::from_rgb(0x39, 0x3F, 0x4A),
];

/// A stable colour per sender, so the same person keeps the same circle.
pub fn avatar_color(seed: &str) -> Color32 {
    let mut hash: u32 = 2166136261;
    for byte in seed.as_bytes() {
        hash ^= *byte as u32;
        hash = hash.wrapping_mul(16777619);
    }
    AVATARS[(hash % AVATARS.len() as u32) as usize]
}
