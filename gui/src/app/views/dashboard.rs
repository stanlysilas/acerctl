use iced::widget::{canvas, column, container, row, rule, text};
use iced::{Alignment, Background, Border, Color, Element, Fill, Length, Theme};

use iced_font_awesome::fa_icon_solid;

use crate::components::{self, PRIMARY_WHITE, SOFT_WHITE};

use super::super::charts::{HistoryChart, format_rpm, spark_values};
use super::super::color::to_u8;
use super::super::keyboard::keyboard_card;
use super::super::segmented::segmented_pair;
use super::super::theme::{MUTED, TEXT};
use super::super::widgets::{compact_badge, dashboard_metric, palette_swatches, panel};
use super::super::{ChartMode, ControlCenter, Message, Page};

impl ControlCenter {
    pub(super) fn dashboard_view(&self) -> Element<'_, Message> {
        let latest = self.dashboard_samples.back().copied().unwrap_or_default();
        let fan_mode = if self.fan_curve_active {
            "Custom curve"
        } else if self.fan_mode_confirmed {
            if self.fan_mode == components::FanMode::Auto {
                "Auto"
            } else {
                "Max"
            }
        } else {
            "Auto assumed"
        };
        let cpu_cards = row![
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
        let gpu_cards = row![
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
        let cards = column![cpu_cards, gpu_cards].spacing(10).width(Fill);

        let temp_selected = self.chart_mode == ChartMode::Temperature;
        let chart_header = row![
            fa_icon_solid::<Theme>("wave-square")
                .size(14.0_f32)
                .color(PRIMARY_WHITE),
            components::section_title("Live history"),
            iced::widget::Space::new().width(Fill),
            text("● CPU").size(11).color(PRIMARY_WHITE),
            text(format!("● {}", self.gpu_vendor.name()))
                .size(11)
                .color(self.gpu_vendor.accent()),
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
            gpu_color: self.gpu_vendor.accent(),
        })
        .width(Fill)
        .height(Length::Fixed(230.0));
        let chart_footer = row![
            text(format!(
                "Buffer: {} samples (1.5s interval)",
                self.dashboard_samples.len()
            ))
            .size(11)
            .color(MUTED),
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

        let display_color = self.display_sync.as_ref().and_then(|sync| sync.color());
        let (red, green, blue) = display_color.unwrap_or_else(|| {
            (
                to_u8(self.color.r),
                to_u8(self.color.g),
                to_u8(self.color.b),
            )
        });
        let preview_color = display_color.map_or(self.color, |(r, g, b)| Color::from_rgb8(r, g, b));
        let brightness_percent = (u16::from(self.brightness) * 100 / 255) as u8;
        let effect = if display_color.is_some() {
            "Display sync"
        } else if !self.animation_mode_confirmed {
            "Unknown"
        } else {
            match self.animation_mode {
                components::AnimationMode::Off => "Static",
                components::AnimationMode::Breathing => "Breathing",
                components::AnimationMode::Rainbow => "Rainbow",
            }
        };
        let rgb_header = row![
            fa_icon_solid::<Theme>("palette")
                .size(14.0_f32)
                .color(PRIMARY_WHITE),
            components::section_title("Active keyboard RGB"),
            iced::widget::Space::new().width(Fill),
            compact_badge(effect),
        ]
        .spacing(9)
        .width(Fill)
        .align_y(Alignment::Center);
        let color_summary = row![
            container(text(" ").size(16))
                .width(20)
                .height(20)
                .style(move |_| container::Style {
                    background: Some(Background::Color(preview_color)),
                    border: Border {
                        color: SOFT_WHITE,
                        width: 1.0,
                        radius: 4.into()
                    },
                    ..Default::default()
                }),
            column![
                text(format!("#{red:02X}{green:02X}{blue:02X}"))
                    .size(12)
                    .color(TEXT),
                text(format!(
                    "rgb({red}, {green}, {blue}) · Single color setting"
                ))
                .size(10)
                .color(MUTED)
            ]
            .spacing(2),
            iced::widget::Space::new().width(Fill),
            column![
                text(format!("{brightness_percent}% Brightness"))
                    .size(11)
                    .color(TEXT),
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
        let keyboard_card = keyboard_card(preview_color, self.brightness, self.rainbow_started);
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

        column![cards, chart_panel, rgb_panel]
            .spacing(14)
            .width(Fill)
            .into()
    }
}
