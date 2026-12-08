use iced::widget::{column, container, pick_list, row, slider, text, text_input};
use iced::{Alignment, Background, Border, Element, Fill, Length};

use crate::components::{self, SOFT_WHITE};

use super::super::color::to_u8;
use super::super::keyboard::keyboard_card;
use super::super::theme::{MUTED, TEXT};
use super::super::widgets::{color_slider, palette_swatches, panel, primary_slider_style};
use super::super::{ControlCenter, Message, TimeoutChoice};

impl ControlCenter {
    pub(super) fn keyboard_view(&self) -> Element<'_, Message> {
        let timeout_options = vec![
            TimeoutChoice::Off,
            TimeoutChoice::Seconds(5),
            TimeoutChoice::Seconds(10),
            TimeoutChoice::Seconds(15),
            TimeoutChoice::Seconds(20),
            TimeoutChoice::Seconds(25),
            TimeoutChoice::Seconds(30),
        ];
        let selected_timeout = if self.idle_timeout_seconds == 0 {
            TimeoutChoice::Off
        } else {
            TimeoutChoice::Seconds(self.idle_timeout_seconds)
        };
        // let timeout_status = self
        //     .idle_controller
        //     .as_ref()
        //     .map(|c| c.status())
        //     .unwrap_or_else(|| {
        //         if self.idle_timeout_seconds > 0 {
        //             "Inactivity dimming runs in the background service".to_owned()
        //         } else {
        //             "Idle dimming is off".to_owned()
        //         }
        //     });
        let color_controls = panel(
            column![
                components::section_title("Backlight & color"),
                row![
                    components::field_label("Brightness").width(100),
                    slider(0..=255, self.brightness, Message::BrightnessChanged)
                        .width(Fill)
                        .style(primary_slider_style),
                    text(format!("{} / 255", self.brightness)).width(70)
                ]
                .spacing(12)
                .align_y(Alignment::Center),
                text("Keyboard color").size(13).color(TEXT),
                row![
                    column![
                        color_slider("R", to_u8(self.color.r), Message::RedChanged),
                        color_slider("G", to_u8(self.color.g), Message::GreenChanged),
                        color_slider("B", to_u8(self.color.b), Message::BlueChanged)
                    ]
                    .spacing(8)
                    .width(Length::FillPortion(3)),
                    column![
                        text("Hex color").size(11).color(MUTED),
                        text_input("#RRGGBB", &self.hex_color)
                            .on_input(Message::HexColorChanged)
                            .size(13)
                            .padding([7, 9])
                            .width(Fill),
                        row![
                            container(text(" ")).width(20).height(20).style(move |_| {
                                container::Style {
                                    background: Some(Background::Color(self.color)),
                                    border: Border {
                                        color: SOFT_WHITE,
                                        width: 1.0,
                                        radius: 5.into(),
                                    },
                                    ..Default::default()
                                }
                            }),
                            text("Enter 6-digit hex").size(11).color(MUTED)
                        ]
                        .spacing(8)
                        .align_y(Alignment::Center)
                    ]
                    .spacing(8)
                    .width(Length::FillPortion(1))
                ]
                .spacing(20)
                .align_y(Alignment::Center),
                text(format!(
                    "Current color · RGB({}, {}, {}) · brightness {}",
                    to_u8(self.color.r),
                    to_u8(self.color.g),
                    to_u8(self.color.b),
                    self.brightness
                ))
                .size(12)
                .color(self.color),
                components::section_hint("Quick palette"),
                palette_swatches(self.color),
            ]
            .spacing(12),
        );
        let animation = panel(column![components::section_title("Keyboard animation"),
            row![components::choice_button("Off",self.animation_mode == components::AnimationMode::Off,Message::SetAnimation(components::AnimationMode::Off)),components::choice_button("Breathing",self.animation_mode == components::AnimationMode::Breathing,Message::SetAnimation(components::AnimationMode::Breathing)),components::choice_button("Rainbow",self.animation_mode == components::AnimationMode::Rainbow,Message::SetAnimation(components::AnimationMode::Rainbow))].spacing(10),
            // text(if self.animation_mode_confirmed { format!("Selected effect: {}", match self.animation_mode { components::AnimationMode::Off => "Off", components::AnimationMode::Breathing => "Breathing", components::AnimationMode::Rainbow => "Rainbow" }) } else { "Off is assumed at startup; the daemon could not report the saved animation setting.".to_owned() }).size(13).color(MUTED),
        ].spacing(10));
        let inactivity = panel(
            column![
                components::section_title("Fade after inactivity"),
                row![
                    components::field_label("Turn off after"),
                    pick_list(
                        timeout_options,
                        Some(selected_timeout),
                        Message::TimeoutChanged
                    )
                    .padding([7, 12])
                    .text_size(12)
                    .width(Length::Fixed(120.0))
                    .style(components::compact_pick_list_style)
                    .menu_style(components::compact_pick_list_menu_style)
                ]
                .spacing(12)
                .align_y(Alignment::Center),
                text("The keyboard fades out after inactivity and fades back in when you return.")
                    .size(12)
                    .color(MUTED),
                // text(timeout_status).size(12).color(MUTED)
            ]
            .spacing(10),
        );
        column![
            keyboard_card(self.color, self.brightness, self.rainbow_started),
            color_controls,
            animation,
            inactivity
        ]
        .spacing(14)
        .width(Fill)
        .into()
    }
}
