use bevy::color::Color;

// https://catppuccin.com/palette/
// catppuccin mocha

pub const BACKGROUND: Color = hex(0x1e1e2e); // base
pub const LIGHT: Color = hex(0xf5e0dc); // rosewater
pub const DARK: Color = hex(0x6c7086); // overlay-0

/// Create a [Color] from a hex value.
const fn hex(value: u32) -> Color {
    let r = ((value >> 16) & 0xFF) as u8;
    let g = ((value >> 8) & 0xFF) as u8;
    let b = (value & 0xFF) as u8;
    Color::srgb_u8(r, g, b)
}
