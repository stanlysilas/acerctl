use iced::widget::{canvas, column, row, text};
use iced::{Alignment, Element, Fill, Length};

use crate::components;

use super::super::charts::{FanCurveGraph, format_rpm, spark_values};
use super::super::theme;
use super::super::widgets::{curve_slider, dashboard_metric, panel};
use super::super::{ChartMode, ControlCenter, Message};

impl ControlCenter {
    pub(super) fn cooling_view(&self) -> Element<'_, Message> {
        let app_theme = self.iced_theme();
        let history_cpu_color = theme::history_cpu_color(&app_theme);
        let history_gpu_color = theme::history_gpu_color(&app_theme, self.gpu_vendor.accent());
        let mode: Element<'_, Message> = if self.hardware_capabilities.fan_modes {
            let mut content = column![components::section_title(
                if self.hardware_capabilities.experimental_fan_modes {
                    "Fan mode · Experimental"
                } else {
                    "Fan mode"
                }
            )]
            .spacing(10);
            if self.hardware_capabilities.experimental_fan_modes {
                content = content.push(components::section_hint(
                    "Community-reported / Experimental on this model. Auto and Max have not been verified by AcerCtl.",
                ));
            }
            if self.fan_mode_read_only {
                content = content.push(components::section_hint(if self.fan_mode_status_unknown {
                    "Fan mode could not be read. AcerCtl will leave it unchanged until you explicitly select Automatic or Max."
                } else {
                    "An external or custom fan setting is active. AcerCtl will leave it unchanged until you explicitly select Automatic or Max."
                }));
            }
            let buttons: Element<'_, Message> = if self.hardware_capabilities.software_fan_curves {
                row![
                    components::choice_button(
                        "AcerCtl",
                        !self.fan_mode_read_only && self.fan_mode == components::FanMode::AcerCtl,
                        Message::SetFanMode(components::FanMode::AcerCtl)
                    ),
                    components::choice_button(
                        "Automatic",
                        !self.fan_mode_read_only && self.fan_mode == components::FanMode::Auto,
                        Message::SetFanMode(components::FanMode::Auto)
                    ),
                    components::choice_button(
                        "Max",
                        !self.fan_mode_read_only && self.fan_mode == components::FanMode::Max,
                        Message::SetFanMode(components::FanMode::Max)
                    ),
                    components::choice_button(
                        "Custom",
                        !self.fan_mode_read_only && self.fan_mode == components::FanMode::Custom,
                        Message::SetFanMode(components::FanMode::Custom)
                    ),
                ]
                .spacing(10)
                .into()
            } else {
                row![
                    components::choice_button(
                        "Automatic",
                        !self.fan_mode_read_only && self.fan_mode == components::FanMode::Auto,
                        Message::SetFanMode(components::FanMode::Auto)
                    ),
                    components::choice_button(
                        "Max",
                        !self.fan_mode_read_only && self.fan_mode == components::FanMode::Max,
                        Message::SetFanMode(components::FanMode::Max)
                    ),
                ]
                .spacing(10)
                .into()
            };
            panel(content.push(buttons)).into()
        } else {
            panel(column![
                components::section_title("Fan mode"),
                components::section_hint("Fan mode controls are unavailable on this model."),
            ])
            .into()
        };
        let curves = if self.hardware_capabilities.software_fan_curves {
            let curve_channel =
                |name: &'static str, base: usize, values: &[u8; 8]| -> Element<'_, Message> {
                    let enabled = self.fan_mode == components::FanMode::Custom;
                    panel(
                        column![
                            text(name)
                                .size(14)
                                .style(move |theme| iced::widget::text::Style {
                                    color: Some(if enabled {
                                        theme::text(theme)
                                    } else {
                                        theme::muted(theme)
                                    }),
                                }),
                            canvas(FanCurveGraph {
                                points: [
                                    values[base],
                                    values[base + 1],
                                    values[base + 2],
                                    values[base + 3]
                                ],
                                color: if name == "Processor fan" {
                                    history_cpu_color
                                } else {
                                    history_gpu_color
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
            Some(panel(column![row![components::section_title("Custom fan curve"), iced::widget::Space::new().width(Fill), components::compact_action_icon_button(
                    "rotate", "Reset", curves_enabled.then_some(Message::ResetFanCurve))].width(Fill).align_y(Alignment::Center),
            components::section_hint("Set two points for each fan. The daemon adjusts fan duty from processor and graphics processor temperatures every 2 seconds; it returns control to firmware automatic mode at 90°C or if a temperature reading fails."),
            column![curve_channel("Processor fan", 0, &self.fan_curve), curve_channel("Graphics processor fan", 4, &self.fan_curve)].spacing(12),
            row![iced::widget::Space::new().width(Fill), components::compact_action_button(if curves_enabled { "Apply custom fan curve" } else { "Select Custom to edit the fan curve" }, curves_enabled.then_some(Message::ApplyFanCurve))].width(Fill)
            ].spacing(12)))
        } else {
            None
        };
        let latest = self.dashboard_samples.back().copied().unwrap_or_default();
        let fan_mode = match self.fan_mode {
            components::FanMode::Auto => "Automatic",
            components::FanMode::Max => "Max",
            components::FanMode::AcerCtl => "AcerCtl",
            components::FanMode::Custom => "Custom",
        };
        let cpu_metrics = row![
            dashboard_metric(
                "Processor temperature",
                latest
                    .cpu_temp
                    .map(|v| format!("{v}°C"))
                    .unwrap_or_else(|| "Unavailable".into()),
                "Live sensor",
                "microchip",
                history_cpu_color,
                spark_values(&self.dashboard_samples, ChartMode::Temperature, true),
            ),
            dashboard_metric(
                "Processor fan",
                latest
                    .cpu_fan
                    .map(format_rpm)
                    .unwrap_or_else(|| "Unavailable".into()),
                &format!("Fan mode · {fan_mode}"),
                "fan",
                history_cpu_color,
                spark_values(&self.dashboard_samples, ChartMode::Fans, true),
            ),
        ]
        .spacing(12)
        .width(Fill);
        let gpu_metrics = row![
            dashboard_metric(
                "Graphics processor temperature",
                latest
                    .gpu_temp
                    .map(|v| format!("{v}°C"))
                    .unwrap_or_else(|| "Unavailable".into()),
                &format!("{} · Live sensor", self.gpu_vendor.name()),
                "gauge-high",
                history_gpu_color,
                spark_values(&self.dashboard_samples, ChartMode::Temperature, false),
            ),
            dashboard_metric(
                "Graphics processor fan",
                latest
                    .gpu_fan
                    .map(format_rpm)
                    .unwrap_or_else(|| "Unavailable".into()),
                &format!("Fan mode · {fan_mode}"),
                "fan",
                history_gpu_color,
                spark_values(&self.dashboard_samples, ChartMode::Fans, false),
            ),
        ]
        .spacing(12)
        .width(Fill);
        let metrics = column![cpu_metrics, gpu_metrics].spacing(10).width(Fill);
        let mut content = column![metrics, mode].spacing(14).width(Fill);
        if let Some(curves) = curves {
            content = content.push(curves);
        }
        content.into()
    }
}
