use crate::{about, components};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Page {
    Dashboard,
    Cooling,
    Keyboard,
    System,
    Battery,
    Performance,
    Settings,
    Maintainers,
}

impl Page {
    pub(crate) const ALL: [Self; 8] = [
        Self::Dashboard,
        Self::Cooling,
        Self::Keyboard,
        Self::System,
        Self::Battery,
        Self::Performance,
        Self::Settings,
        Self::Maintainers,
    ];
    pub(crate) fn title(self) -> &'static str {
        match self {
            Self::Dashboard => "Dashboard",
            Self::Cooling => "Cooling",
            Self::Keyboard => "Keyboard RGB",
            Self::System => "System Controls",
            Self::Battery => "Battery",
            Self::Performance => "Performance",
            Self::Settings => "Settings",
            Self::Maintainers => "Maintainers",
        }
    }
    pub(super) fn icon(self) -> &'static str {
        match self {
            Self::Dashboard => "gauge-high",
            Self::Cooling => "fan",
            Self::Keyboard => "keyboard",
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
            Self::Cooling => "Fan control and thermal telemetry",
            Self::Keyboard => "Backlight color, effects, and inactivity behavior",
            Self::System => "Camera, touchpad, and wireless controls",
            Self::Settings => "Application preferences and system information",
            Self::Performance => "System performance controls",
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
    MaintainersLoaded(Result<Vec<crate::maintainers::Maintainer>, String>),
    SetFanMode(components::FanMode),
    SetFanCurveValue(usize, u8),
    ApplyFanCurve,
    ResetFanCurve,
    SetAnimation(components::AnimationMode),
    StartDisplaySync,
    BrightnessChanged(u8),
    RedChanged(u8),
    GreenChanged(u8),
    BlueChanged(u8),
    HexColorChanged(String),
    TimeoutChanged(TimeoutChoice),
    MinimizeToTrayChanged(bool),
    RefreshStatus,
    RefreshBattery,
    BatteryCustomChanged(bool),
    BatteryStartChanged(u8),
    BatteryStopChanged(u8),
    ApplyBatteryLimits,
    RefreshPerformance,
    RefreshSystemControls,
    ToggleSystemControl(String),
    PersistSystemControlsChanged(bool),
    CopyInstallationId,
    CheckUpdates,
    LatestRelease(Result<about::LatestRelease, String>),
    Tick,
    TelemetryResult(Result<(), String>),
    SidebarAnimationTick,
    NoticeAnimationTick,
    UpdateNoticeAnimationTick,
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
