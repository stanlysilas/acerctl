use iced::widget::{canvas, column, row, text};
use iced::{Alignment, Element, Fill, Length};

use crate::components::{self, PRIMARY_WHITE};

use super::super::charts::{FanCurveGraph, format_rpm, spark_values};
use super::super::theme::{MUTED, TEXT};
use super::super::widgets::{curve_slider, dashboard_metric, panel};
use super::super::{ChartMode, ControlCenter, Message};

impl ControlCenter {
    pub(super) fn cooling_view(&self) -> Element<'_, Message> {
        let mode = panel(column![components::section_title("Fan mode"),
            row![components::choice_button("Auto", self.fan_mode == components::FanMode::Auto, Message::SetFanMode(components::FanMode::Auto)),
                components::choice_button("Max", self.fan_mode == components::FanMode::Max, Message::SetFanMode(components::FanMode::Max)),
                components::choice_button("Custom", self.fan_mode == components::FanMode::Custom, Message::SetFanMode(components::FanMode::Custom))].spacing(10),
            // text(if self.fan_mode == components::FanMode::Custom { if self.fan_curve_active { "Custom software curve is active".to_owned() } else { "Custom selected. Configure and apply a curve below.".to_owned() } } else if self.fan_mode_confirmed { format!("Selected mode: {}", if self.fan_mode == components::FanMode::Auto { "Auto" } else { "Max" }) } else { "Auto is assumed at startup; this firmware interface does not report the current mode.".to_owned() }).size(13).color(MUTED)
        ].spacing(10));
        let curve_channel =
            |name: &'static str, base: usize, values: &[u8; 8]| -> Element<'_, Message> {
                let enabled = self.fan_mode == components::FanMode::Custom;
                panel(
                    column![
                        text(name)
                            .size(14)
                            .color(if enabled { TEXT } else { MUTED }),
                        canvas(FanCurveGraph {
                            points: [
                                values[base],
                                values[base + 1],
                                values[base + 2],
                                values[base + 3]
                            ],
                            color: if name == "CPU fan" {
                                PRIMARY_WHITE
                            } else {
                                self.gpu_vendor.accent()
                            },
                            enabled
                        })
                        .width(Fill)
                        .height(Length::Fixed(220.0)),
                        curve_slider(
                            "Point 1 · temperature",
                            30..=79,
                            values[base],
                            base,
                            enabled
                        ),
                        curve_slider(
                            "Point 1 · fan duty",
                            20..=100,
                            values[base + 1],
                            base + 1,
                            enabled
                        ),
                        curve_slider(
                            "Point 2 · temperature",
                            31..=99,
                            values[base + 2],
                            base + 2,
                            enabled
                        ),
                        curve_slider(
                            "Point 2 · fan duty",
                            20..=100,
                            values[base + 3],
                            base + 3,
                            enabled
                        )
                    ]
                    .spacing(8),
                )
                .into()
            };
        let curves_enabled = self.fan_mode == components::FanMode::Custom;
        let curves = panel(column![row![components::section_title("Custom fan curve"), iced::widget::Space::new().width(Fill), components::compact_action_icon_button(
                    "rotate", "Reset", curves_enabled.then_some(Message::ResetFanCurve))].width(Fill).align_y(Alignment::Center),
            components::section_hint("Set two points for each fan. The daemon adjusts fan duty from CPU and GPU temperatures every 2 seconds; it returns control to Auto at 90°C or if a temperature reading fails."),
            column![curve_channel("CPU fan", 0, &self.fan_curve), curve_channel("GPU fan", 4, &self.fan_curve)].spacing(12),
            row![iced::widget::Space::new().width(Fill), components::compact_action_button(if curves_enabled { "Apply custom fan curve" } else { "Select Custom to edit the fan curve" }, curves_enabled.then_some(Message::ApplyFanCurve))].width(Fill)
        ].spacing(12));
        let latest = self.dashboard_samples.back().copied().unwrap_or_default();
        let fan_mode = match self.fan_mode {
            components::FanMode::Auto => "Auto",
            components::FanMode::Max => "Max",
            components::FanMode::Custom => "Custom",
        };
        let cpu_metrics = row![
            dashboard_metric(
                "CPU temperature",
                latest
                    .cpu_temp
                    .map(|v| format!("{v}°C"))
                    .unwrap_or_else(|| "Unavailable".into()),
                "Live sensor",
                "microchip",
                PRIMARY_WHITE,
                spark_values(&self.dashboard_samples, ChartMode::Temperature, true),
            ),
            dashboard_metric(
                "CPU fan",
                latest
                    .cpu_fan
                    .map(format_rpm)
                    .unwrap_or_else(|| "Unavailable".into()),
                &format!("Fan mode · {fan_mode}"),
                "fan",
                PRIMARY_WHITE,
                spark_values(&self.dashboard_samples, ChartMode::Fans, true),
            ),
        ]
        .spacing(12)
        .width(Fill);
        let gpu_metrics = row![
            dashboard_metric(
                "GPU temperature",
                latest
                    .gpu_temp
                    .map(|v| format!("{v}°C"))
                    .unwrap_or_else(|| "Unavailable".into()),
                &format!("{} · Live sensor", self.gpu_vendor.name()),
                "gauge-high",
                self.gpu_vendor.accent(),
                spark_values(&self.dashboard_samples, ChartMode::Temperature, false),
            ),
            dashboard_metric(
                "GPU fan",
                latest
                    .gpu_fan
                    .map(format_rpm)
                    .unwrap_or_else(|| "Unavailable".into()),
                &format!("Fan mode · {fan_mode}"),
                "fan",
                self.gpu_vendor.accent(),
                spark_values(&self.dashboard_samples, ChartMode::Fans, false),
            ),
        ]
        .spacing(12)
        .width(Fill);
        let metrics = column![cpu_metrics, gpu_metrics].spacing(10).width(Fill);
        column![metrics, mode, curves]
            .spacing(14)
            .width(Fill)
            .into()
    }
}
