use std::sync::atomic::{AtomicU8, Ordering};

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

/// How Portix looks: dark (the default), light, or as the OS is set.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Appearance {
    #[default]
    Dark,
    Light,
    System,
}

/// The app's choice; one app per process, so one value.
static CHOSEN: AtomicU8 = AtomicU8::new(0);

/// Sets how every window looks from the next frame; refresh the windows after.
pub fn set_appearance(a: Appearance) {
    CHOSEN.store(a as u8, Ordering::Relaxed);
}

pub fn appearance() -> Appearance {
    match CHOSEN.load(Ordering::Relaxed) {
        1 => Appearance::Light,
        2 => Appearance::System,
        _ => Appearance::Dark,
    }
}

/// The palette for `a`, `os_dark` saying what the OS is set to.
pub fn palette_for(a: Appearance, os_dark: bool) -> &'static Palette {
    match a {
        Appearance::Dark => &DARK,
        Appearance::Light => &LIGHT,
        Appearance::System if os_dark => &DARK,
        Appearance::System => &LIGHT,
    }
}

/// The palette for the app's choice (`set_appearance`), dark unless chosen otherwise.
pub fn palette(window: &Window) -> &'static Palette {
    let os_dark = matches!(window.appearance(), WindowAppearance::Dark | WindowAppearance::VibrantDark);
    palette_for(appearance(), os_dark)
}

#[cfg(test)]
mod appearance_tests {
    use super::*;

    #[test]
    fn dark_unless_chosen_otherwise() {
        assert_eq!(Appearance::default(), Appearance::Dark);
        assert_eq!(palette_for(Appearance::Dark, false).bg, DARK.bg);
        assert_eq!(palette_for(Appearance::Light, true).bg, LIGHT.bg);
        assert_eq!(palette_for(Appearance::System, true).bg, DARK.bg);
        assert_eq!(palette_for(Appearance::System, false).bg, LIGHT.bg);
        set_appearance(Appearance::System);
        assert_eq!(appearance(), Appearance::System);
        set_appearance(Appearance::Dark);
        assert_eq!(appearance(), Appearance::Dark);
    }
}
