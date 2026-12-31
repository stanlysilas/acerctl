use std::path::PathBuf;

use iced::gradient::Linear;
use iced::{Background, Color, Gradient, Theme};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum ThemePreference {
    Dark,
    Light,
    System,
}

impl ThemePreference {
    pub(crate) const ALL: [Self; 3] = [Self::Dark, Self::Light, Self::System];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Dark => "Dark",
            Self::Light => "Light",
            Self::System => "System",
        }
    }

    fn stored_value(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
            Self::System => "system",
        }
    }

    fn from_stored_value(value: &str) -> Option<Self> {
        match value.trim() {
            "dark" => Some(Self::Dark),
            "light" => Some(Self::Light),
            "system" => Some(Self::System),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum ColorTheme {
    Default,
    Blue,
    ViceCity,
    NightCity,
    Outrun,
    NordFrost,
    Crimson,
}

impl ColorTheme {
    pub(crate) const ALL: [Self; 7] = [
        Self::Default,
        Self::Blue,
        Self::ViceCity,
        Self::NightCity,
        Self::Outrun,
        Self::NordFrost,
        Self::Crimson,
    ];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Default => "Default",
            Self::Blue => "Blue",
            Self::ViceCity => "Vice City",
            Self::NightCity => "Night City",
            Self::Outrun => "Outrun",
            Self::NordFrost => "Nord / Frost",
            Self::Crimson => "Crimson",
        }
    }

    fn stored_value(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Blue => "blue",
            Self::ViceCity => "vice-city",
            Self::NightCity => "night-city",
            Self::Outrun => "outrun",
            Self::NordFrost => "nord-frost",
            Self::Crimson => "crimson",
        }
    }

    fn from_stored_value(value: &str) -> Option<Self> {
        match value.trim() {
            "default" => Some(Self::Default),
            "blue" => Some(Self::Blue),
            "vice-city" => Some(Self::ViceCity),
            "night-city" => Some(Self::NightCity),
            "outrun" => Some(Self::Outrun),
            "nord-frost" => Some(Self::NordFrost),
            "crimson" => Some(Self::Crimson),
            _ => None,
        }
    }
}

#[derive(Clone, Copy)]
struct Colors {
    app_bg: Color,
    sidebar_bg: Color,
    surface: Color,
    surface_hover: Color,
    border: Color,
    text: Color,
    muted: Color,
    accent: Color,
    secondary: Color,
    tertiary: Color,
    success: Color,
    warning: Color,
    danger: Color,
}

const DARK: Colors = Colors {
    app_bg: Color::from_rgb(0.039, 0.039, 0.039),
    sidebar_bg: Color::from_rgb(0.059, 0.059, 0.059),
    surface: Color::from_rgb(0.086, 0.086, 0.086),
    surface_hover: Color::from_rgb(0.145, 0.145, 0.145),
    border: Color::from_rgb8(65, 65, 65),
    text: Color::from_rgb(0.953, 0.953, 0.953),
    muted: Color::from_rgb(0.565, 0.565, 0.565),
    accent: Color::from_rgb(0.985, 0.985, 0.985),
    secondary: Color::from_rgb(0.180, 0.180, 0.180),
    tertiary: Color::from_rgb8(255, 173, 102),
    success: Color::from_rgb(0.953, 0.953, 0.953),
    warning: Color::from_rgb(0.953, 0.953, 0.953),
    danger: Color::from_rgb(0.953, 0.953, 0.953),
};

const LIGHT: Colors = Colors {
    app_bg: Color::from_rgb(0.955, 0.955, 0.955),
    sidebar_bg: Color::from_rgb(0.910, 0.910, 0.910),
    surface: Color::from_rgb(0.985, 0.985, 0.985),
    surface_hover: Color::from_rgb(0.875, 0.875, 0.875),
    border: Color::from_rgb8(198, 198, 198),
    text: Color::from_rgb(0.090, 0.090, 0.090),
    muted: Color::from_rgb(0.360, 0.360, 0.360),
    accent: Color::from_rgb(0.180, 0.180, 0.180),
    secondary: Color::from_rgb(0.920, 0.920, 0.920),
    tertiary: Color::from_rgb8(119, 53, 0),
    success: Color::from_rgb(0.090, 0.090, 0.090),
    warning: Color::from_rgb(0.090, 0.090, 0.090),
    danger: Color::from_rgb(0.090, 0.090, 0.090),
};

fn blue_dark_colors() -> Colors {
    Colors {
        app_bg: Color::from_rgb8(22, 24, 32),
        sidebar_bg: Color::from_rgb8(26, 29, 39),
        surface: Color::from_rgb8(31, 34, 44),
        surface_hover: Color::from_rgb8(43, 48, 61),
        border: Color::from_rgb8(79, 88, 107),
        text: Color::from_rgb8(243, 246, 255),
        muted: Color::from_rgb8(177, 184, 202),
        accent: Color::from_rgb8(0x19, 0x3c, 0xb8),
        secondary: Color::from_rgb8(47, 53, 70),
        tertiary: Color::from_rgb8(255, 186, 97),
        success: Color::from_rgb8(243, 246, 255),
        warning: Color::from_rgb8(243, 246, 255),
        danger: Color::from_rgb8(243, 246, 255),
    }
}

fn blue_light_colors() -> Colors {
    Colors {
        app_bg: Color::from_rgb8(242, 244, 249),
        sidebar_bg: Color::from_rgb8(234, 237, 245),
        surface: Color::from_rgb8(250, 251, 253),
        surface_hover: Color::from_rgb8(231, 234, 243),
        border: Color::from_rgb8(200, 207, 220),
        text: Color::from_rgb8(34, 38, 48),
        muted: Color::from_rgb8(86, 93, 107),
        accent: Color::from_rgb8(0x14, 0x47, 0xe6),
        secondary: Color::from_rgb8(218, 224, 235),
        tertiary: Color::from_rgb8(138, 58, 0),
        success: Color::from_rgb8(34, 38, 48),
        warning: Color::from_rgb8(34, 38, 48),
        danger: Color::from_rgb8(34, 38, 48),
    }
}

fn vice_city_dark_colors() -> Colors {
    Colors {
        app_bg: Color::from_rgb8(0x14, 0x1b, 0x4d),
        sidebar_bg: Color::from_rgb8(0x10, 0x16, 0x3f),
        surface: Color::from_rgb8(0x1b, 0x25, 0x59),
        surface_hover: Color::from_rgb8(0x2a, 0x25, 0x66),
        border: Color::from_rgb8(0x51, 0x4b, 0x78),
        text: Color::from_rgb8(255, 244, 252),
        muted: Color::from_rgb8(198, 184, 226),
        accent: Color::from_rgb8(0xff, 0x2d, 0x95),
        secondary: Color::from_rgb8(0x2a, 0x25, 0x66),
        tertiary: Color::from_rgb8(0xff, 0x8a, 0x4c),
        success: Color::from_rgb8(0x7c, 0xe3, 0xa1),
        warning: Color::from_rgb8(0xff, 0xd3, 0x6e),
        danger: Color::from_rgb8(0xff, 0x6b, 0x6b),
    }
}

fn vice_city_light_colors() -> Colors {
    Colors {
        app_bg: Color::from_rgb8(0xff, 0xf9, 0xf0),
        sidebar_bg: Color::from_rgb8(0xfc, 0xea, 0xf1),
        surface: Color::from_rgb8(0xff, 0xfe, 0xfb),
        surface_hover: Color::from_rgb8(0xf6, 0xe6, 0xf0),
        border: Color::from_rgb8(0xc9, 0xb9, 0xcf),
        text: Color::from_rgb8(0x3b, 0x23, 0x49),
        muted: Color::from_rgb8(0x75, 0x65, 0x7f),
        accent: Color::from_rgb8(0xc2, 0x18, 0x6b),
        secondary: Color::from_rgb8(0xea, 0xdc, 0xf2),
        tertiary: Color::from_rgb8(0xa8, 0x3f, 0x10),
        success: Color::from_rgb8(0x1f, 0x7a, 0x4d),
        warning: Color::from_rgb8(0x9a, 0x64, 0x00),
        danger: Color::from_rgb8(0xb3, 0x26, 0x1e),
    }
}

fn night_city_dark_colors() -> Colors {
    Colors {
        app_bg: Color::from_rgb8(15, 21, 30),
        sidebar_bg: Color::from_rgb8(11, 16, 24),
        surface: Color::from_rgb8(20, 28, 39),
        surface_hover: Color::from_rgb8(29, 40, 53),
        border: Color::from_rgb8(58, 76, 90),
        text: Color::from_rgb8(241, 246, 245),
        muted: Color::from_rgb8(170, 185, 191),
        accent: Color::from_rgb8(0xf5, 0xd5, 0x2a),
        secondary: Color::from_rgb8(38, 52, 64),
        tertiary: Color::from_rgb8(40, 199, 217),
        success: Color::from_rgb8(123, 219, 164),
        warning: Color::from_rgb8(245, 213, 42),
        danger: Color::from_rgb8(255, 102, 116),
    }
}

fn night_city_light_colors() -> Colors {
    Colors {
        app_bg: Color::from_rgb8(242, 245, 246),
        sidebar_bg: Color::from_rgb8(232, 238, 241),
        surface: Color::from_rgb8(251, 252, 252),
        surface_hover: Color::from_rgb8(227, 235, 238),
        border: Color::from_rgb8(195, 208, 212),
        text: Color::from_rgb8(32, 43, 49),
        muted: Color::from_rgb8(91, 106, 112),
        accent: Color::from_rgb8(0x87, 0x6e, 0x00),
        secondary: Color::from_rgb8(226, 233, 236),
        tertiary: Color::from_rgb8(0, 122, 138),
        success: Color::from_rgb8(38, 124, 80),
        warning: Color::from_rgb8(130, 94, 0),
        danger: Color::from_rgb8(183, 43, 57),
    }
}

fn outrun_dark_colors() -> Colors {
    Colors {
        app_bg: Color::from_rgb8(23, 19, 33),
        sidebar_bg: Color::from_rgb8(18, 15, 28),
        surface: Color::from_rgb8(34, 27, 48),
        surface_hover: Color::from_rgb8(48, 37, 63),
        border: Color::from_rgb8(88, 69, 102),
        text: Color::from_rgb8(249, 241, 251),
        muted: Color::from_rgb8(198, 181, 205),
        accent: Color::from_rgb8(0xf0, 0x4c, 0xc6),
        secondary: Color::from_rgb8(51, 39, 63),
        tertiary: Color::from_rgb8(255, 177, 74),
        success: Color::from_rgb8(119, 217, 160),
        warning: Color::from_rgb8(255, 200, 87),
        danger: Color::from_rgb8(255, 100, 124),
    }
}

fn outrun_light_colors() -> Colors {
    Colors {
        app_bg: Color::from_rgb8(248, 243, 249),
        sidebar_bg: Color::from_rgb8(238, 230, 242),
        surface: Color::from_rgb8(253, 251, 254),
        surface_hover: Color::from_rgb8(242, 233, 245),
        border: Color::from_rgb8(212, 195, 217),
        text: Color::from_rgb8(53, 36, 58),
        muted: Color::from_rgb8(112, 93, 118),
        accent: Color::from_rgb8(0xaf, 0x23, 0x7f),
        secondary: Color::from_rgb8(235, 225, 240),
        tertiary: Color::from_rgb8(148, 71, 0),
        success: Color::from_rgb8(42, 125, 79),
        warning: Color::from_rgb8(128, 86, 0),
        danger: Color::from_rgb8(183, 44, 72),
    }
}

fn nord_frost_dark_colors() -> Colors {
    Colors {
        app_bg: Color::from_rgb8(36, 47, 59),
        sidebar_bg: Color::from_rgb8(31, 41, 51),
        surface: Color::from_rgb8(43, 55, 67),
        surface_hover: Color::from_rgb8(53, 67, 80),
        border: Color::from_rgb8(77, 90, 102),
        text: Color::from_rgb8(236, 239, 244),
        muted: Color::from_rgb8(195, 203, 211),
        accent: Color::from_rgb8(0x88, 0xc0, 0xd0),
        secondary: Color::from_rgb8(54, 67, 79),
        tertiary: Color::from_rgb8(163, 190, 140),
        success: Color::from_rgb8(163, 190, 140),
        warning: Color::from_rgb8(235, 203, 139),
        danger: Color::from_rgb8(191, 97, 106),
    }
}

fn nord_frost_light_colors() -> Colors {
    Colors {
        app_bg: Color::from_rgb8(238, 241, 245),
        sidebar_bg: Color::from_rgb8(229, 233, 239),
        surface: Color::from_rgb8(251, 252, 254),
        surface_hover: Color::from_rgb8(225, 232, 239),
        border: Color::from_rgb8(197, 206, 216),
        text: Color::from_rgb8(46, 52, 64),
        muted: Color::from_rgb8(89, 101, 117),
        accent: Color::from_rgb8(0x42, 0x6d, 0x91),
        secondary: Color::from_rgb8(224, 230, 238),
        tertiary: Color::from_rgb8(82, 109, 73),
        success: Color::from_rgb8(58, 118, 83),
        warning: Color::from_rgb8(133, 96, 0),
        danger: Color::from_rgb8(168, 63, 73),
    }
}

fn crimson_dark_colors() -> Colors {
    Colors {
        app_bg: Color::from_rgb8(24, 24, 26),
        sidebar_bg: Color::from_rgb8(18, 18, 20),
        surface: Color::from_rgb8(34, 35, 38),
        surface_hover: Color::from_rgb8(48, 48, 52),
        border: Color::from_rgb8(81, 81, 88),
        text: Color::from_rgb8(245, 243, 243),
        muted: Color::from_rgb8(193, 186, 188),
        accent: Color::from_rgb8(0xef, 0x44, 0x44),
        secondary: Color::from_rgb8(50, 50, 53),
        tertiary: Color::from_rgb8(240, 154, 98),
        success: Color::from_rgb8(121, 214, 155),
        warning: Color::from_rgb8(245, 191, 79),
        danger: Color::from_rgb8(255, 98, 104),
    }
}

fn crimson_light_colors() -> Colors {
    Colors {
        app_bg: Color::from_rgb8(245, 243, 243),
        sidebar_bg: Color::from_rgb8(236, 232, 233),
        surface: Color::from_rgb8(252, 251, 251),
        surface_hover: Color::from_rgb8(240, 235, 236),
        border: Color::from_rgb8(208, 197, 199),
        text: Color::from_rgb8(45, 41, 42),
        muted: Color::from_rgb8(102, 93, 94),
        accent: Color::from_rgb8(0xb3, 0x26, 0x2e),
        secondary: Color::from_rgb8(232, 224, 225),
        tertiary: Color::from_rgb8(150, 81, 39),
        success: Color::from_rgb8(39, 117, 72),
        warning: Color::from_rgb8(129, 84, 0),
        danger: Color::from_rgb8(175, 31, 42),
    }
}

/// AcerCtl's balanced, software-managed curve. It is not an OEM fan preset.
pub(crate) const ACERCTL_FAN_CURVE: [u8; 8] = [60, 45, 80, 75, 60, 45, 80, 75];
pub(crate) const DEFAULT_FAN_CURVE: [u8; 8] = ACERCTL_FAN_CURVE;

pub(crate) fn app_theme(dark: bool, color_theme: ColorTheme) -> Theme {
    let colors = colors_for(dark, color_theme);
    Theme::custom(
        "AcerCtl",
        iced::theme::Palette {
            background: colors.app_bg,
            text: colors.text,
            primary: colors.accent,
            success: colors.success,
            warning: colors.warning,
            danger: colors.danger,
        },
    )
}

fn colors(theme: &Theme) -> Colors {
    let dark = theme.extended_palette().is_dark;
    let primary = theme.palette().primary;
    colors_for(dark, color_theme_for_primary(primary))
}

fn color_theme_for_primary(primary: Color) -> ColorTheme {
    if primary == Color::from_rgb8(0x19, 0x3c, 0xb8)
        || primary == Color::from_rgb8(0x14, 0x47, 0xe6)
    {
        ColorTheme::Blue
    } else if primary == Color::from_rgb8(0xff, 0x2d, 0x95)
        || primary == Color::from_rgb8(0xc2, 0x18, 0x6b)
    {
        ColorTheme::ViceCity
    } else if primary == Color::from_rgb8(0xf5, 0xd5, 0x2a)
        || primary == Color::from_rgb8(0x87, 0x6e, 0x00)
    {
        ColorTheme::NightCity
    } else if primary == Color::from_rgb8(0xf0, 0x4c, 0xc6)
        || primary == Color::from_rgb8(0xaf, 0x23, 0x7f)
    {
        ColorTheme::Outrun
    } else if primary == Color::from_rgb8(0x88, 0xc0, 0xd0)
        || primary == Color::from_rgb8(0x42, 0x6d, 0x91)
    {
        ColorTheme::NordFrost
    } else if primary == Color::from_rgb8(0xef, 0x44, 0x44)
        || primary == Color::from_rgb8(0xb3, 0x26, 0x2e)
    {
        ColorTheme::Crimson
    } else {
        ColorTheme::Default
    }
}

fn colors_for(dark: bool, color_theme: ColorTheme) -> Colors {
    match (dark, color_theme) {
        (true, ColorTheme::Default) => DARK,
        (false, ColorTheme::Default) => LIGHT,
        (true, ColorTheme::Blue) => blue_dark_colors(),
        (false, ColorTheme::Blue) => blue_light_colors(),
        (true, ColorTheme::ViceCity) => vice_city_dark_colors(),
        (false, ColorTheme::ViceCity) => vice_city_light_colors(),
        (true, ColorTheme::NightCity) => night_city_dark_colors(),
        (false, ColorTheme::NightCity) => night_city_light_colors(),
        (true, ColorTheme::Outrun) => outrun_dark_colors(),
        (false, ColorTheme::Outrun) => outrun_light_colors(),
        (true, ColorTheme::NordFrost) => nord_frost_dark_colors(),
        (false, ColorTheme::NordFrost) => nord_frost_light_colors(),
        (true, ColorTheme::Crimson) => crimson_dark_colors(),
        (false, ColorTheme::Crimson) => crimson_light_colors(),
    }
}

pub(crate) fn app_bg(theme: &Theme) -> Color {
    colors(theme).app_bg
}

pub(crate) fn sidebar_bg(theme: &Theme) -> Color {
    colors(theme).sidebar_bg
}

pub(crate) fn surface(theme: &Theme) -> Color {
    colors(theme).surface
}

pub(crate) fn surface_hover(theme: &Theme) -> Color {
    colors(theme).surface_hover
}

pub(crate) fn border(theme: &Theme) -> Color {
    colors(theme).border
}

pub(crate) fn text(theme: &Theme) -> Color {
    colors(theme).text
}

pub(crate) fn muted(theme: &Theme) -> Color {
    colors(theme).muted
}

pub(crate) fn accent(theme: &Theme) -> Color {
    theme.palette().primary
}

/// Selected controls use a sunset ribbon as Vice City's third accent contrast.
pub(crate) fn selection_background(theme: &Theme) -> Background {
    if color_theme_for_primary(theme.palette().primary) == ColorTheme::ViceCity {
        Background::Gradient(Gradient::Linear(
            Linear::new(std::f32::consts::FRAC_PI_2)
                .add_stop(0.0, Color::from_rgb8(0xa1, 0x5d, 0x00))
                .add_stop(0.33, Color::from_rgb8(0xc5, 0x4f, 0x2d))
                .add_stop(0.67, Color::from_rgb8(0xc2, 0x18, 0x6b))
                .add_stop(1.0, Color::from_rgb8(0x64, 0x2a, 0x93)),
        ))
    } else {
        Background::Color(accent(theme))
    }
}

pub(crate) fn selection_foreground(theme: &Theme) -> Color {
    if color_theme_for_primary(theme.palette().primary) == ColorTheme::ViceCity {
        Color::from_rgb8(0xff, 0xf7, 0xfb)
    } else {
        accent_foreground(theme)
    }
}

pub(crate) fn history_cpu_color(theme: &Theme) -> Color {
    let dark = theme.extended_palette().is_dark;
    match color_theme_for_primary(theme.palette().primary) {
        ColorTheme::ViceCity => {
            if dark {
                Color::from_rgb8(0xff, 0x2d, 0x95)
            } else {
                Color::from_rgb8(0xc2, 0x18, 0x6b)
            }
        }
        ColorTheme::NightCity => {
            if dark {
                Color::from_rgb8(66, 217, 232)
            } else {
                Color::from_rgb8(0, 126, 143)
            }
        }
        ColorTheme::Outrun => {
            if dark {
                Color::from_rgb8(240, 76, 198)
            } else {
                Color::from_rgb8(173, 35, 125)
            }
        }
        ColorTheme::NordFrost => {
            if dark {
                Color::from_rgb8(136, 192, 208)
            } else {
                Color::from_rgb8(66, 109, 145)
            }
        }
        ColorTheme::Crimson => {
            if dark {
                Color::from_rgb8(255, 85, 93)
            } else {
                Color::from_rgb8(179, 38, 46)
            }
        }
        ColorTheme::Default | ColorTheme::Blue => {
            if dark {
                Color::from_rgb8(96, 165, 250)
            } else {
                Color::from_rgb8(29, 78, 216)
            }
        }
    }
}

pub(crate) fn history_gpu_color(theme: &Theme, vendor_color: Color) -> Color {
    let dark = theme.extended_palette().is_dark;
    match color_theme_for_primary(theme.palette().primary) {
        ColorTheme::ViceCity => {
            if dark {
                Color::from_rgb8(0xff, 0x8a, 0x4c)
            } else {
                Color::from_rgb8(0xc2, 0x4e, 0x1f)
            }
        }
        ColorTheme::NightCity => {
            if dark {
                Color::from_rgb8(245, 213, 42)
            } else {
                Color::from_rgb8(135, 110, 0)
            }
        }
        ColorTheme::Outrun => {
            if dark {
                Color::from_rgb8(255, 177, 74)
            } else {
                Color::from_rgb8(148, 71, 0)
            }
        }
        ColorTheme::NordFrost => {
            if dark {
                Color::from_rgb8(163, 190, 140)
            } else {
                Color::from_rgb8(82, 109, 73)
            }
        }
        ColorTheme::Crimson => {
            if dark {
                Color::from_rgb8(240, 154, 98)
            } else {
                Color::from_rgb8(150, 81, 39)
            }
        }
        ColorTheme::Default | ColorTheme::Blue => vendor_color,
    }
}

pub(crate) fn accent_foreground(theme: &Theme) -> Color {
    let color = accent(theme);
    let luminance =
        0.2126 * linearize(color.r) + 0.7152 * linearize(color.g) + 0.0722 * linearize(color.b);
    if luminance > 0.179 {
        Color::from_rgb(0.059, 0.059, 0.059)
    } else {
        Color::from_rgb(0.985, 0.985, 0.985)
    }
}

fn linearize(channel: f32) -> f32 {
    if channel <= 0.04045 {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).powf(2.4)
    }
}

pub(crate) fn secondary(theme: &Theme) -> Color {
    colors(theme).secondary
}

pub(crate) fn tertiary(theme: &Theme) -> Color {
    colors(theme).tertiary
}

pub(crate) fn text_style(theme: &Theme) -> iced::widget::text::Style {
    iced::widget::text::Style {
        color: Some(text(theme)),
    }
}

pub(crate) fn muted_text_style(theme: &Theme) -> iced::widget::text::Style {
    iced::widget::text::Style {
        color: Some(muted(theme)),
    }
}

pub(crate) fn accent_text_style(theme: &Theme) -> iced::widget::text::Style {
    iced::widget::text::Style {
        color: Some(accent(theme)),
    }
}

pub(crate) fn load_preference() -> ThemePreference {
    std::fs::read_to_string(preference_path())
        .ok()
        .and_then(|value| ThemePreference::from_stored_value(&value))
        .unwrap_or(ThemePreference::Dark)
}

pub(crate) fn save_preference(preference: ThemePreference) -> Result<(), String> {
    save_value(preference_path(), preference.stored_value())
}

pub(crate) fn load_color_theme() -> ColorTheme {
    std::fs::read_to_string(color_theme_path())
        .ok()
        .and_then(|value| ColorTheme::from_stored_value(&value))
        .unwrap_or(ColorTheme::Default)
}

pub(crate) fn save_color_theme(color_theme: ColorTheme) -> Result<(), String> {
    save_value(color_theme_path(), color_theme.stored_value())
}

fn save_value(path: PathBuf, value: &str) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or_else(|| "Could not determine the AcerCtl settings directory".to_owned())?;
    std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    let temporary = path.with_extension("tmp");
    std::fs::write(&temporary, value).map_err(|error| error.to_string())?;
    std::fs::rename(temporary, path).map_err(|error| error.to_string())
}

fn preference_path() -> PathBuf {
    crate::keyboard_idle::app_config_dir().join("appearance")
}

fn color_theme_path() -> PathBuf {
    crate::keyboard_idle::app_config_dir().join("color-theme")
}

/// Read the generic XDG Desktop Portal appearance preference.
/// AcerCtl keeps its current dark appearance when no preference is available.
pub(crate) fn system_is_dark() -> bool {
    use zbus::blocking::{Connection, Proxy};
    use zbus::zvariant::OwnedValue;

    let read_scheme = || {
        let connection = Connection::session().ok()?;
        let proxy = Proxy::new(
            &connection,
            "org.freedesktop.portal.Desktop",
            "/org/freedesktop/portal/desktop",
            "org.freedesktop.portal.Settings",
        )
        .ok()?;
        let value: OwnedValue = proxy
            .call("Read", &("org.freedesktop.appearance", "color-scheme"))
            .ok()?;
        u32::try_from(value).ok()
    };

    match read_scheme() {
        Some(1) => true,
        Some(2) => false,
        _ => true,
    }
}
