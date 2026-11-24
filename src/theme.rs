use gpui::{Window, WindowAppearance};

/// Portix colors, the same tokens as `AppPalette` in the Flutter app and
/// DESIGN.md. Every text pair the kit draws passes WCAG AA, and the accent is
/// at least 3:1 against every surface (checked with contrast-check.py).
pub struct Palette {
    pub bg: u32,
    pub surface: u32,
    pub surface_dark: u32,
    pub surface_card: u32,
    pub border: u32,
    pub text: u32,
    pub muted: u32,
    /// Interaction only: focus, selection, primary buttons.
    pub accent: u32,
    pub selected: u32,
    pub selected_soft: u32,
    pub green: u32,
    pub cyan: u32,
    pub amber: u32,
    pub danger: u32,
}

pub const DARK: Palette = Palette {
    bg: 0x0B1120,
    surface: 0x131B2E,
    surface_dark: 0x0F172A,
    surface_card: 0x1B2336,
    border: 0x273349,
    text: 0xF8FAFC,
    muted: 0x94A3B8,
    accent: 0x22C55E,
    selected: 0x243049,
    selected_soft: 0x1C2539,
    green: 0x4ADE80,
    cyan: 0x22D3EE,
    amber: 0xFBBF24,
    danger: 0xF87171,
};

pub const LIGHT: Palette = Palette {
    bg: 0xF8FAFC,
    surface: 0xFFFFFF,
    surface_dark: 0xF1F5F9,
    surface_card: 0xEEF2F6,
    border: 0xE2E8F0,
    text: 0x0F172A,
    muted: 0x475569,
    accent: 0x166534,
    selected: 0xE2E8F0,
    selected_soft: 0xF1F5F9,
    green: 0x166534,
    cyan: 0x0E7490,
    amber: 0x92400E,
    danger: 0xB91C1C,
};

/// The palette for the OS light/dark setting.
pub fn palette(window: &Window) -> &'static Palette {
    match window.appearance() {
        WindowAppearance::Dark | WindowAppearance::VibrantDark => &DARK,
        WindowAppearance::Light | WindowAppearance::VibrantLight => &LIGHT,
    }
}
