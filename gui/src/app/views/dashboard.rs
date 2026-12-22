use iced::widget::{canvas, column, container, row, rule, text};
use iced::{Alignment, Background, Border, Color, Element, Fill, Length, Theme};

use iced_font_awesome::fa_icon_solid;

use crate::components;

use super::super::charts::{HistoryChart, format_rpm, spark_values};
use super::super::color::to_u8;
use super::super::keyboard::keyboard_card;
use super::super::segmented::segmented_pair;
use super::super::theme;
use super::super::widgets::{compact_badge, dashboard_metric, palette_swatches, panel};
use super::super::{ChartMode, ControlCenter, Message, Page};

impl ControlCenter {
    pub(super) fn dashboard_view(&self) -> Element<'_, Message> {
        let app_theme = self.iced_theme();
        let history_cpu_color = theme::history_cpu_color(&app_theme);
        let history_gpu_color = theme::history_gpu_color(&app_theme, self.gpu_vendor.accent());
        let latest = self.dashboard_samples.back().copied().unwrap_or_default();
        let fan_mode = if self.fan_mode_read_only {
            if self.fan_mode_status_unknown {
                "Unknown · read-only"
            } else {
                "External/custom · read-only"
            }
        } else if self.fan_curve_active {
            if self.fan_mode == components::FanMode::AcerCtl {
                "AcerCtl"
            } else {
                "Custom curve"
            }
        } else if self.fan_mode_confirmed {
            if self.fan_mode == components::FanMode::Auto {
                "Automatic"
            } else {
                "Max"
            }
        } else {
            "Automatic assumed"
        };
        let cpu_temperature = dashboard_metric(
            "Processor temperature",
            latest
                .cpu_temp
                .map(|v| format!("{v}°C"))
                .unwrap_or_else(|| "Unavailable".into()),
            "Live sensor",
            "microchip",
            history_cpu_color,
            spark_values(&self.dashboard_samples, ChartMode::Temperature, true),
        );
        let cpu_fan = dashboard_metric(
            "Processor fan",
            latest
                .cpu_fan
                .map(format_rpm)
                .unwrap_or_else(|| "Unavailable".into()),
            &format!("Fan mode · {fan_mode}"),
            "fan",
            history_cpu_color,
            spark_values(&self.dashboard_samples, ChartMode::Fans, true),
        );
        let gpu_temperature = dashboard_metric(
            "Graphics processor temperature",
            latest
                .gpu_temp
                .map(|v| format!("{v}°C"))
                .unwrap_or_else(|| "Unavailable".into()),
            &format!("{} · Live sensor", self.gpu_vendor.name()),
            "gauge-high",
            history_gpu_color,
            spark_values(&self.dashboard_samples, ChartMode::Temperature, false),
        );
        let gpu_fan = dashboard_metric(
            "Graphics processor fan",
            latest
                .gpu_fan
                .map(format_rpm)
                .unwrap_or_else(|| "Unavailable".into()),
            &format!("Fan mode · {fan_mode}"),
            "fan",
            history_gpu_color,
            spark_values(&self.dashboard_samples, ChartMode::Fans, false),
        );

        let (preset_badge, preset_details) = match &self.last_applied_preset {
            Some((name, source, true)) => ("Applied", format!("{source} preset · {name}")),
            Some((name, source, false)) => ("Partial", format!("{source} preset · {name}")),
            None => (
                "Not applied",
                "Apply a ready-to-use or saved preset to see it here.".to_owned(),
            ),
        };
        let preset_detail: Element<'_, Message> = text(preset_details)
            .size(12)
            .style(theme::muted_text_style)
            .into();
        let preset_status_card = panel(
            column![
                row![
                    fa_icon_solid::<Theme>(Page::Profiles.icon())
                        .size(14.0_f32)
                        .style(theme::accent_text_style),
                    components::section_title("Last applied preset"),
                    iced::widget::Space::new().width(Fill),
                    compact_badge(preset_badge),
                ]
                .spacing(9)
                .width(Fill)
                .align_y(Alignment::Center),
                preset_detail,
                rule::horizontal(1),
                row![
                    iced::widget::Space::new().width(Fill),
                    components::compact_action_icon_button(
                        "arrow-up-right-from-square",
                        "Open presets",
                        Some(Message::Navigate(Page::Profiles)),
                    ),
                ]
                .width(Fill)
                .align_y(Alignment::Center),
            ]
            .spacing(10),
        );

        let performance_card = self.hardware_capabilities.performance_modes.then(|| {
            let current = self
                .performance_status
                .as_ref()
                .and_then(|status| status.as_ref().ok())
                .and_then(|status| status.as_ref())
                .map(|(_, name)| name.as_str())
                .unwrap_or("Unavailable");
            panel(
                column![
                    row![
                        fa_icon_solid::<Theme>("gauge-high")
                            .size(14.0_f32)
                            .style(theme::accent_text_style),
                        components::section_title("Performance mode"),
                        iced::widget::Space::new().width(Fill),
                    ]
                    .spacing(9)
                    .width(Fill)
                    .align_y(Alignment::Center),
                    text(current).size(16).style(theme::text_style),
                    rule::horizontal(1),
                    row![
                        iced::widget::Space::new().width(Fill),
                        components::compact_action_icon_button(
                            "arrow-up-right-from-square",
                            "Open performance modes",
                            Some(Message::Navigate(Page::Performance)),
                        ),
                    ]
                    .width(Fill)
                    .align_y(Alignment::Center),
                ]
                .spacing(10),
            )
        });

        let temp_selected = self.chart_mode == ChartMode::Temperature;
        let chart_header = row![
            fa_icon_solid::<Theme>("wave-square")
                .size(14.0_f32)
                .style(theme::accent_text_style),
            components::section_title("Live history"),
            iced::widget::Space::new().width(Fill),
            text("● Processor").size(11).color(history_cpu_color),
            text(format!("● {}", self.gpu_vendor.name()))
                .size(11)
                .color(history_gpu_color),
            segmented_pair(
                "Temp",
                temp_selected,
                Message::SetChartMode(ChartMode::Temperature),
                "Fan",
                Message::SetChartMode(ChartMode::Fans),
            ),
        ]
        .spacing(10)
        .width(Fill)
        .align_y(Alignment::Center);
        let chart = canvas(HistoryChart {
            samples: self.dashboard_samples.iter().copied().collect(),
            mode: self.chart_mode,
            cpu_color: history_cpu_color,
            gpu_color: history_gpu_color,
        })
        .width(Fill)
        .height(Length::Fixed(230.0));
        let chart_footer = row![
            text(format!(
                "Buffer: {} samples (1.5s interval)",
                self.dashboard_samples.len()
            ))
            .size(11)
            .style(theme::muted_text_style),
            iced::widget::Space::new().width(Fill),
            // text("Source: laptop firmware telemetry")
            //     .size(11)
            //     .color(MUTED),
        ]
        .align_y(Alignment::Center)
        .width(Fill);
        let chart_panel =
            panel(column![chart_header, chart, rule::horizontal(1), chart_footer].spacing(12))
                .height(Length::Fixed(350.0));

        let display_color = if self.effect_mode == crate::keyboard_effect::Mode::DisplaySync {
            self.display_sync_color
        } else {
            None
        };
        let (red, green, blue) = display_color.unwrap_or_else(|| {
            (
                to_u8(self.color.r),
                to_u8(self.color.g),
                to_u8(self.color.b),
            )
        });
        let preview_color = display_color.map_or(self.color, |(r, g, b)| Color::from_rgb8(r, g, b));
        let show_zone_colors = self.hardware_capabilities.keyboard_rgb_zones == 3
            && self.effect_mode == crate::keyboard_effect::Mode::Off;
        let zone_colors = if show_zone_colors {
            self.keyboard_zone_colors
                .map(|(red, green, blue)| Color::from_rgb8(red, green, blue))
        } else {
            [preview_color; 3]
        };
        let brightness_percent = (u16::from(self.brightness) * 100 / 255) as u8;
        let effect = if self.effect_mode == crate::keyboard_effect::Mode::DisplaySync {
            "Display sync"
        } else if !self.animation_mode_confirmed {
            "Unknown"
        } else {
            match self.animation_mode {
                components::AnimationMode::Off => "Static",
                components::AnimationMode::Breathing => "Breathing",
                components::AnimationMode::Rainbow => "Rainbow",
                components::AnimationMode::Flash => "Flash",
                components::AnimationMode::Random => "Random",
                components::AnimationMode::Thunder => "Thunder",
                components::AnimationMode::PaletteSequence => "Color sequence",
            }
        };
        let rgb_header = row![
            fa_icon_solid::<Theme>("palette")
                .size(14.0_f32)
                .style(theme::accent_text_style),
            components::section_title("Active keyboard lighting"),
            iced::widget::Space::new().width(Fill),
            compact_badge(effect),
        ]
        .spacing(9)
        .width(Fill)
        .align_y(Alignment::Center);
        let color_swatch = |color| {
            container(text(" ").size(16))
                .width(20)
                .height(20)
                .style(move |theme| container::Style {
                    background: Some(Background::Color(color)),
                    border: Border {
                        color: theme::text(theme),
                        width: 1.0,
                        radius: 4.into(),
                    },
                    ..Default::default()
                })
        };
        let color_preview: Element<'_, Message> = if show_zone_colors {
            row![
                color_swatch(zone_colors[0]),
                color_swatch(zone_colors[1]),
                color_swatch(zone_colors[2]),
            ]
            .spacing(3)
            .into()
        } else {
            color_swatch(preview_color).into()
        };
        let color_detail = if show_zone_colors {
            format!(
                "Left #{:02x}{:02x}{:02x} · Center #{:02x}{:02x}{:02x} · Right #{:02x}{:02x}{:02x}",
                self.keyboard_zone_colors[0].0,
                self.keyboard_zone_colors[0].1,
                self.keyboard_zone_colors[0].2,
                self.keyboard_zone_colors[1].0,
                self.keyboard_zone_colors[1].1,
                self.keyboard_zone_colors[1].2,
                self.keyboard_zone_colors[2].0,
                self.keyboard_zone_colors[2].1,
                self.keyboard_zone_colors[2].2,
            )
        } else if self.hardware_capabilities.keyboard_rgb_zones == 3 {
            format!("Red {red} · green {green} · blue {blue} · effect spans all zones")
        } else {
            format!("Red {red} · green {green} · blue {blue}")
        };
        let color_heading = if show_zone_colors {
            "Zone colors".to_owned()
        } else {
            format!("#{red:02x}{green:02x}{blue:02x}")
        };
        let color_summary = row![
            color_preview,
            column![
                text(color_heading).size(12).style(theme::text_style),
                text(color_detail).size(10).style(theme::muted_text_style)
            ]
            .spacing(2),
            iced::widget::Space::new().width(Fill),
            column![
                text(format!("Brightness {brightness_percent}%"))
                    .size(11)
                    .style(theme::text_style),
                // text("Configured level").size(10).color(MUTED)
            ]
            .align_x(Alignment::End)
            .spacing(3),
        ]
        .spacing(10)
        .width(Fill)
        .align_y(Alignment::Center);
        let palette = column![
            components::caption("Quick palette"),
            palette_swatches(self.color),
        ]
        .spacing(7);
        let open_keyboard = components::compact_action_icon_button(
            "arrow-up-right-from-square",
            "Open full controller",
            Some(Message::Navigate(Page::Keyboard)),
        );
        let keyboard_card = keyboard_card(
            preview_color,
            self.brightness,
            self.rainbow_started,
            self.rainbow_speed_offset,
        );
        let rgb_panel = panel(
            column![
                rgb_header,
                color_summary,
                keyboard_card,
                palette,
                rule::horizontal(1),
                row![
                    // text("Lighting settings are applied through the kernel driver.")
                    //     .size(10)
                    //     .color(MUTED),
                    iced::widget::Space::new().width(Fill),
                    open_keyboard
                ]
                .width(Fill)
                .align_y(Alignment::Center)
            ]
            .spacing(10),
        );

        let telemetry_grid = column![
            row![cpu_temperature, cpu_fan].spacing(12).width(Fill),
            row![gpu_temperature, gpu_fan].spacing(12).width(Fill),
        ]
        .spacing(10)
        .width(Fill);
        let status_cards: Element<'_, Message> = if let Some(performance_card) = performance_card {
            row![preset_status_card, performance_card]
                .spacing(12)
                .width(Fill)
                .into()
        } else {
            preset_status_card.into()
        };
        column![telemetry_grid, status_cards, chart_panel, rgb_panel]
            .spacing(14)
            .width(Fill)
            .into()
    }
}
