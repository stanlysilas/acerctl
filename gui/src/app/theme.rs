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
}

impl ColorTheme {
    pub(crate) const ALL: [Self; 3] = [Self::Default, Self::Blue, Self::ViceCity];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Default => "Default",
            Self::Blue => "Blue",
            Self::ViceCity => "Vice City",
        }
    }

    fn stored_value(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Blue => "blue",
            Self::ViceCity => "vice-city",
        }
    }

    fn from_stored_value(value: &str) -> Option<Self> {
        match value.trim() {
            "default" => Some(Self::Default),
            "blue" => Some(Self::Blue),
            "vice-city" => Some(Self::ViceCity),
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
    if color_theme_for_primary(theme.palette().primary) == ColorTheme::ViceCity {
        if theme.extended_palette().is_dark {
            Color::from_rgb8(0xff, 0x2d, 0x95)
        } else {
            Color::from_rgb8(0xc2, 0x18, 0x6b)
        }
    } else if theme.extended_palette().is_dark {
        Color::from_rgb8(96, 165, 250)
    } else {
        Color::from_rgb8(29, 78, 216)
    }
}

pub(crate) fn history_gpu_color(theme: &Theme, vendor_color: Color) -> Color {
    if color_theme_for_primary(theme.palette().primary) == ColorTheme::ViceCity {
        if theme.extended_palette().is_dark {
            Color::from_rgb8(0xff, 0x8a, 0x4c)
        } else {
            Color::from_rgb8(0xc2, 0x4e, 0x1f)
        }
    } else {
        vendor_color
    }
}

pub(crate) fn accent_foreground(theme: &Theme) -> Color {
    let color = accent(theme);
    let luminance = 0.2126 * linearize(color.r)
        + 0.7152 * linearize(color.g)
        + 0.0722 * linearize(color.b);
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
