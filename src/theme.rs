//! Design tokens and color primitives for `wayflex`.
//!
//! [`ThemeTokens`] is intentionally compatible with Krystal's TOML color presets
//! (`Frutiger Aero`, `Dark Aero`, `Metro`, `Plastik`) while staying standalone
//! for any Rust or Wayland application.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Error returned when parsing a color or theme TOML file.
#[derive(Debug, Error)]
pub enum ThemeParseError {
    #[error("invalid hex color '{0}' (expected #RRGGBB or #RRGGBBAA)")]
    InvalidHexColor(String),
    #[error("failed to parse theme TOML: {0}")]
    Toml(#[from] toml::de::Error),
}

/// Straight-alpha RGBA8 color value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    /// Creates an opaque RGB color (`a = 255`).
    #[must_use]
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// Creates an RGBA color.
    #[must_use]
    #[allow(clippy::self_named_constructors)]
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Fully transparent black.
    pub const TRANSPARENT: Self = Self::rgba(0, 0, 0, 0);
    /// Opaque white.
    pub const WHITE: Self = Self::rgb(255, 255, 255);
    /// Opaque black.
    pub const BLACK: Self = Self::rgb(0, 0, 0);

    /// Parses `#RRGGBB` or `#RRGGBBAA` (leading `#` optional).
    pub fn from_hex(input: &str) -> Result<Self, ThemeParseError> {
        let hex = input.trim().strip_prefix('#').unwrap_or(input.trim());
        match hex.len() {
            6 => {
                let r = u8::from_str_radix(&hex[0..2], 16)
                    .map_err(|_| ThemeParseError::InvalidHexColor(input.to_string()))?;
                let g = u8::from_str_radix(&hex[2..4], 16)
                    .map_err(|_| ThemeParseError::InvalidHexColor(input.to_string()))?;
                let b = u8::from_str_radix(&hex[4..6], 16)
                    .map_err(|_| ThemeParseError::InvalidHexColor(input.to_string()))?;
                Ok(Self::rgb(r, g, b))
            }
            8 => {
                let r = u8::from_str_radix(&hex[0..2], 16)
                    .map_err(|_| ThemeParseError::InvalidHexColor(input.to_string()))?;
                let g = u8::from_str_radix(&hex[2..4], 16)
                    .map_err(|_| ThemeParseError::InvalidHexColor(input.to_string()))?;
                let b = u8::from_str_radix(&hex[4..6], 16)
                    .map_err(|_| ThemeParseError::InvalidHexColor(input.to_string()))?;
                let a = u8::from_str_radix(&hex[6..8], 16)
                    .map_err(|_| ThemeParseError::InvalidHexColor(input.to_string()))?;
                Ok(Self::rgba(r, g, b, a))
            }
            _ => Err(ThemeParseError::InvalidHexColor(input.to_string())),
        }
    }

    /// Returns this color with its alpha multiplied by `alpha_factor` (`0.0..=1.0`).
    #[must_use]
    pub fn with_alpha(self, alpha_factor: f32) -> Self {
        let clamped = alpha_factor.clamp(0.0, 1.0);
        let a = ((f32::from(self.a) * clamped).round()).clamp(0.0, 255.0) as u8;
        Self { a, ..self }
    }

    /// Linearly blends `self` toward `other` by `t` (`0.0..=1.0`).
    #[must_use]
    pub fn blend(self, other: Self, t: f32) -> Self {
        let k = t.clamp(0.0, 1.0);
        let inv = 1.0 - k;
        Self {
            r: (f32::from(self.r) * inv + f32::from(other.r) * k).round() as u8,
            g: (f32::from(self.g) * inv + f32::from(other.g) * k).round() as u8,
            b: (f32::from(self.b) * inv + f32::from(other.b) * k).round() as u8,
            a: (f32::from(self.a) * inv + f32::from(other.a) * k).round() as u8,
        }
    }

    /// Converts to `[r, g, b, a]` bytes.
    #[must_use]
    pub const fn to_array(self) -> [u8; 4] {
        [self.r, self.g, self.b, self.a]
    }
}

/// Semantic design tokens consumed by `wayflex` utilities and painters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ThemeTokens {
    pub name: String,
    pub surface: Rgba,
    pub panel: Rgba,
    pub card: Rgba,
    pub accent: Rgba,
    pub accent_bright: Rgba,
    pub text: Rgba,
    pub text_muted: Rgba,
    pub text_on_accent: Rgba,
    pub border: Rgba,
    pub highlight: Rgba,
    pub shadow: Rgba,
    pub glass_top: Rgba,
    pub glass_bottom: Rgba,
    pub glass_dark_top: Rgba,
    pub glass_dark_bottom: Rgba,
    /// Global corner radius multiplier (`1.0` for Aero/Plastik, `0.0` for sharp Metro).
    pub radius_scale: f32,
    /// When `true`, disables glossy glass sheens and renders crisp flat Metro surfaces.
    pub flat_mode: bool,
    pub font_ui: String,
    pub font_mono: String,
}

impl Default for ThemeTokens {
    fn default() -> Self {
        Self::frutiger_aero()
    }
}

impl ThemeTokens {
    /// Luminous 2006–2008 Frutiger Aero glass preset.
    #[must_use]
    pub fn frutiger_aero() -> Self {
        Self {
            name: "Frutiger Aero".to_string(),
            surface: Rgba::rgb(240, 248, 255),
            panel: Rgba::rgb(224, 239, 252),
            card: Rgba::rgba(255, 255, 255, 242),
            accent: Rgba::rgb(0, 110, 201),
            accent_bright: Rgba::rgb(56, 189, 248),
            text: Rgba::rgb(14, 34, 56),
            text_muted: Rgba::rgb(64, 98, 130),
            text_on_accent: Rgba::WHITE,
            border: Rgba::rgba(130, 178, 218, 205),
            highlight: Rgba::rgba(255, 255, 255, 235),
            shadow: Rgba::rgba(8, 26, 52, 110),
            glass_top: Rgba::rgba(236, 247, 255, 238),
            glass_bottom: Rgba::rgba(208, 232, 250, 236),
            glass_dark_top: Rgba::rgba(24, 62, 104, 240),
            glass_dark_bottom: Rgba::rgba(11, 30, 56, 248),
            radius_scale: 1.0,
            flat_mode: false,
            font_ui: "Noto Sans".to_string(),
            font_mono: "JetBrains Mono".to_string(),
        }
    }

    /// Deep midnight sapphire Dark Aero preset.
    #[must_use]
    pub fn dark_aero() -> Self {
        Self {
            name: "Dark Aero".to_string(),
            surface: Rgba::rgb(10, 22, 38),
            panel: Rgba::rgb(14, 32, 54),
            card: Rgba::rgba(18, 42, 70, 236),
            accent: Rgba::rgb(14, 148, 226),
            accent_bright: Rgba::rgb(56, 189, 248),
            text: Rgba::rgb(236, 247, 255),
            text_muted: Rgba::rgb(154, 194, 220),
            text_on_accent: Rgba::WHITE,
            border: Rgba::rgba(110, 188, 242, 92),
            highlight: Rgba::rgba(210, 240, 255, 160),
            shadow: Rgba::rgba(2, 8, 18, 165),
            glass_top: Rgba::rgba(22, 52, 86, 232),
            glass_bottom: Rgba::rgba(10, 26, 46, 244),
            glass_dark_top: Rgba::rgba(16, 40, 68, 244),
            glass_dark_bottom: Rgba::rgba(7, 18, 34, 250),
            radius_scale: 1.0,
            flat_mode: false,
            font_ui: "Noto Sans".to_string(),
            font_mono: "JetBrains Mono".to_string(),
        }
    }

    /// High-contrast sharp 0px Windows 8 Metro preset (WCAG 2.1 AA cobalt `#006EC9`).
    #[must_use]
    pub fn metro() -> Self {
        Self {
            name: "Metro".to_string(),
            surface: Rgba::rgb(29, 29, 29),
            panel: Rgba::rgb(22, 22, 22),
            card: Rgba::rgb(38, 38, 38),
            accent: Rgba::rgb(0, 110, 201),
            accent_bright: Rgba::rgb(51, 163, 255),
            text: Rgba::rgb(248, 250, 252),
            text_muted: Rgba::rgb(176, 188, 200),
            text_on_accent: Rgba::WHITE,
            border: Rgba::rgb(72, 72, 72),
            highlight: Rgba::rgba(255, 255, 255, 48),
            shadow: Rgba::TRANSPARENT,
            glass_top: Rgba::rgb(34, 34, 34),
            glass_bottom: Rgba::rgb(28, 28, 28),
            glass_dark_top: Rgba::rgb(22, 22, 22),
            glass_dark_bottom: Rgba::rgb(18, 18, 18),
            radius_scale: 0.0,
            flat_mode: true,
            font_ui: "Noto Sans".to_string(),
            font_mono: "JetBrains Mono".to_string(),
        }
    }

    /// Classic crisp Plastik 2026 preset.
    #[must_use]
    pub fn plastik() -> Self {
        Self {
            name: "Plastik 2026".to_string(),
            surface: Rgba::rgb(239, 241, 245),
            panel: Rgba::rgb(226, 230, 238),
            card: Rgba::WHITE,
            accent: Rgba::rgb(49, 108, 176),
            accent_bright: Rgba::rgb(96, 158, 226),
            text: Rgba::rgb(27, 40, 56),
            text_muted: Rgba::rgb(82, 100, 122),
            text_on_accent: Rgba::WHITE,
            border: Rgba::rgb(176, 186, 200),
            highlight: Rgba::rgba(255, 255, 255, 220),
            shadow: Rgba::rgba(16, 28, 44, 72),
            glass_top: Rgba::rgb(245, 247, 250),
            glass_bottom: Rgba::rgb(228, 232, 238),
            glass_dark_top: Rgba::rgb(68, 124, 188),
            glass_dark_bottom: Rgba::rgb(44, 92, 152),
            radius_scale: 0.65,
            flat_mode: false,
            font_ui: "Noto Sans".to_string(),
            font_mono: "JetBrains Mono".to_string(),
        }
    }

    /// Loads `ThemeTokens` from a Krystal-compatible theme TOML string.
    ///
    /// Missing fields gracefully fall back to [`ThemeTokens::frutiger_aero`] (or [`ThemeTokens::metro`]
    /// when `preset = "metro"`).
    pub fn from_krystal_toml(input: &str) -> Result<Self, ThemeParseError> {
        #[derive(Deserialize)]
        struct KrystalToml {
            name: Option<String>,
            preset: Option<String>,
            colors: Option<KrystalColors>,
            text: Option<KrystalText>,
        }
        #[derive(Deserialize)]
        struct KrystalColors {
            surface: Option<String>,
            panel: Option<String>,
            accent: Option<String>,
            text: Option<String>,
            text_muted: Option<String>,
            text_on_accent: Option<String>,
            border: Option<String>,
            highlight: Option<String>,
        }
        #[derive(Deserialize)]
        struct KrystalText {
            font_family: Option<String>,
            mono_family: Option<String>,
        }

        let parsed: KrystalToml = toml::from_str(input)?;
        let preset = parsed
            .preset
            .as_deref()
            .unwrap_or("frutiger-aero")
            .to_ascii_lowercase();
        let mut tokens = match preset.as_str() {
            "metro" => Self::metro(),
            "dark-aero" | "dark_aero" => Self::dark_aero(),
            "plastik" => Self::plastik(),
            _ => Self::frutiger_aero(),
        };
        if let Some(name) = parsed.name {
            tokens.name = name;
        }
        if let Some(colors) = parsed.colors {
            if let Some(v) = colors.surface {
                tokens.surface = Rgba::from_hex(&v)?;
            }
            if let Some(v) = colors.panel {
                tokens.panel = Rgba::from_hex(&v)?;
            }
            if let Some(v) = colors.accent {
                tokens.accent = Rgba::from_hex(&v)?;
            }
            if let Some(v) = colors.text {
                tokens.text = Rgba::from_hex(&v)?;
            }
            if let Some(v) = colors.text_muted {
                tokens.text_muted = Rgba::from_hex(&v)?;
            }
            if let Some(v) = colors.text_on_accent {
                tokens.text_on_accent = Rgba::from_hex(&v)?;
            }
            if let Some(v) = colors.border {
                tokens.border = Rgba::from_hex(&v)?;
            }
            if let Some(v) = colors.highlight {
                tokens.highlight = Rgba::from_hex(&v)?;
            }
        }
        if let Some(text) = parsed.text {
            if let Some(f) = text.font_family {
                tokens.font_ui = f;
            }
            if let Some(m) = text.mono_family {
                tokens.font_mono = m;
            }
        }
        Ok(tokens)
    }
}
