use crate::{about, components};

use super::theme::{ColorTheme, ThemePreference};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Page {
    Dashboard,
    Profiles,
    Cooling,
    Keyboard,
    KeyRemapping,
    System,
    Battery,
    Performance,
    Settings,
    Maintainers,
}

impl Page {
    pub(crate) const ALL: [Self; 9] = [
        Self::Dashboard,
        Self::Profiles,
        Self::Cooling,
        Self::Keyboard,
        // Temporarily hidden from regular users; retain the page for later restoration.
        // Self::KeyRemapping,
        Self::System,
        Self::Battery,
        Self::Performance,
        Self::Settings,
        Self::Maintainers,
    ];

    pub(crate) fn route_key(self) -> &'static str {
        match self {
            Self::Dashboard => "dashboard",
            Self::Profiles => "presets",
            Self::Cooling => "cooling",
            Self::Keyboard => "keyboard",
            Self::KeyRemapping => "key-remapping",
            Self::System => "system-controls",
            Self::Battery => "battery",
            Self::Performance => "performance",
            Self::Settings => "settings",
            Self::Maintainers => "maintainers",
        }
    }

    pub(crate) fn from_route_key(key: &str) -> Option<Self> {
        Some(match key {
            "dashboard" => Self::Dashboard,
            "presets" => Self::Profiles,
            "cooling" => Self::Cooling,
            "keyboard" => Self::Keyboard,
            "key-remapping" => Self::KeyRemapping,
            "system-controls" => Self::System,
            "battery" => Self::Battery,
            "performance" => Self::Performance,
            "settings" => Self::Settings,
            "maintainers" => Self::Maintainers,
            _ => return None,
        })
    }

    pub(crate) const fn route_code(self) -> u8 {
        match self {
            Self::Dashboard => 1,
            Self::Profiles => 2,
            Self::Cooling => 3,
            Self::Keyboard => 4,
            Self::KeyRemapping => 5,
            Self::System => 6,
            Self::Battery => 7,
            Self::Settings => 8,
            Self::Maintainers => 9,
            Self::Performance => 10,
        }
    }

    pub(crate) fn from_route_code(code: u8) -> Option<Self> {
        Some(match code {
            1 => Self::Dashboard,
            2 => Self::Profiles,
            3 => Self::Cooling,
            4 => Self::Keyboard,
            5 => Self::KeyRemapping,
            6 => Self::System,
            7 => Self::Battery,
            8 => Self::Settings,
            9 => Self::Maintainers,
            10 => Self::Performance,
            _ => return None,
        })
    }

    pub(crate) fn title(self) -> &'static str {
        match self {
            Self::Dashboard => "Dashboard",
            Self::Profiles => "Presets",
            Self::Cooling => "Cooling",
            Self::Keyboard => "Keyboard lighting",
            Self::KeyRemapping => "Key remapping",
            Self::System => "System controls",
            Self::Battery => "Battery",
            Self::Performance => "Performance",
            Self::Settings => "Settings",
            Self::Maintainers => "Maintainers",
        }
    }
    pub(super) fn icon(self) -> &'static str {
        match self {
            Self::Dashboard => "gauge-high",
            Self::Profiles => "layer-group",
            Self::Cooling => "fan",
            Self::Keyboard => "keyboard",
            Self::KeyRemapping => "keyboard",
            Self::System => "sliders",
            Self::Battery => "battery-half",
            Self::Performance => "chart-line",
            Self::Settings => "gear",
            Self::Maintainers => "users",
        }
    }
    pub(super) fn description(self) -> &'static str {
        match self {
            Self::Dashboard => "Hardware status and device overview",
            Self::Profiles => "Save and restore AcerCtl settings together",
            Self::Cooling => "Fan control and thermal telemetry",
            Self::Keyboard => "Backlight color, effects, and inactivity behavior",
            Self::KeyRemapping => "Generic software mappings for the built-in keyboard",
            Self::System => "Camera, touchpad, and wireless controls",
            Self::Performance => "Firmware performance modes",
            Self::Settings => "Application preferences and system information",
            Self::Battery => "Battery care and charging options",
            Self::Maintainers => "People maintaining AcerCtl",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TimeoutChoice {
    Off,
    Seconds(u32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SettingsTab {
    General,
    Updates,
    Appearance,
    Notifications,
}
impl TimeoutChoice {
    pub(super) fn seconds(self) -> u32 {
        match self {
            Self::Off => 0,
            Self::Seconds(value) => value,
        }
    }
}
impl std::fmt::Display for TimeoutChoice {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Off => formatter.write_str("Off"),
            Self::Seconds(value) => write!(formatter, "{value} seconds"),
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) enum Message {
    Navigate(Page),
    SetSettingsTab(SettingsTab),
    SetThemePreference(ThemePreference),
    SetColorTheme(ColorTheme),
    #[allow(dead_code)] // Temporarily unused while the app icon selector is hidden.
    SetAppIcon(crate::app_icon::AppIcon),
    SetNotificationEnabled(crate::notifications::Kind, bool),
    TestNotification(crate::notifications::Kind),
    SetCpuNotificationThreshold(u8),
    SetGpuNotificationThreshold(u8),
    MaintainersLoaded(Result<Vec<crate::maintainers::Maintainer>, String>),
    SetFanMode(components::FanMode),
    SetFanCurveValue(usize, u8),
    ApplyFanCurve,
    ResetFanCurve,
    SetAnimation(components::AnimationMode),
    StartDisplaySync,
    DisplaySyncSaturationChanged(i16),
    ResetDisplaySyncSaturation,
    RainbowSpeedOffsetChanged(i16),
    ResetRainbowSpeedOffset,
    BreathingSpeedOffsetChanged(i16),
    ResetBreathingSpeedOffset,
    EffectSpeedOffsetChanged(i16),
    ResetEffectSpeedOffset,
    ThunderPeakBrightnessChanged(u8),
    PalettePatternChanged(crate::keyboard_effect::PalettePattern),
    PalettePointColorChanged(usize, String),
    PalettePointDurationChanged(usize, u8),
    AddPalettePoint,
    RemovePalettePoint,
    OpenPaletteEditor,
    ClosePaletteEditor,
    ApplyPaletteSequence,
    PresetNameChanged(String),
    SavePreset,
    SelectPreset(String),
    ApplyPreset,
    SetPresetSaveSection(crate::app_profiles::PresetSection, bool),
    SetTrayPresetSource(crate::app_profiles::TrayPresetSource),
    SelectBuiltInPreset(crate::app_profiles::BuiltInPreset),
    SetBuiltInPresetSection(crate::app_profiles::PresetSection, bool),
    ApplyBuiltInPreset(crate::app_profiles::BuiltInPreset),
    ApplyTrayPreset(crate::instance::TrayPresetRequest),
    DeletePreset,
    BrightnessChanged(u8),
    RedChanged(u8),
    GreenChanged(u8),
    BlueChanged(u8),
    HexColorChanged(String),
    SelectKeyboardZone(Option<usize>),
    TimeoutChanged(TimeoutChoice),
    KeepOffAfterTimeoutChanged(bool),
    KeyRemapSourceChanged(crate::keyboard_remap::KeyChoice),
    KeyRemapTargetChanged(String),
    KeyRemapDisableChanged(bool),
    TestKeyRemap,
    ConfirmKeyRemap,
    StopKeyRemap,
    RefreshKeyRemap,
    MinimizeToTrayChanged(bool),
    RefreshStatus,
    RefreshBattery,
    BatteryCustomChanged(bool),
    BatteryStartChanged(u8),
    BatteryStopChanged(u8),
    ApplyBatteryLimits,
    SetBatteryHealthMode(bool),
    SelectPerformanceMode(u8),
    ApplyPerformanceMode,
    RefreshPerformance,
    RefreshSystemControls,
    ToggleSystemControl(String),
    PersistSystemControlsChanged(bool),
    CopyInstallationId,
    CopyDiagnosticReport,
    CheckUpdates,
    LatestRelease(Result<about::LatestRelease, String>),
    RefreshReleaseNotes,
    InstalledRelease(Result<about::LatestRelease, String>),
    Tick,
    TelemetryResult(Result<(), String>),
    SidebarAnimationTick,
    SidebarIconHover(Page, bool),
    SidebarIconAnimationTick,
    NoticeAnimationTick,
    DismissNotice,
    ToggleSidebar,
    CloseRequested(iced::window::Id),
    OpenRelease(String),
    OpenLink(String),
    SetChartMode(ChartMode),
    ApplyPalette(u8, u8, u8),
    Noop,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ChartMode {
    Temperature,
    Fans,
}
