use iced::widget::{checkbox, column, container, pick_list, row, slider, text, text_input};
use iced::{Alignment, Background, Border, Element, Fill, Length};

use crate::components;

use super::super::color::to_u8;
use super::super::keyboard::keyboard_card;
use super::super::theme;
use super::super::widgets::{color_slider, palette_swatches, panel, primary_slider_style};
use super::super::{ControlCenter, Message, TimeoutChoice};

impl ControlCenter {
    pub(super) fn keyboard_view(&self) -> Element<'_, Message> {
        use components::AnimationMode::{Breathing, Off, Rainbow};

        if !self.hardware_capabilities.rgb_keyboard {
            return panel(column![
                components::section_title("Keyboard lighting"),
                components::section_hint(
                    "AcerCtl did not find a compatible keyboard-lighting interface on this device."
                ),
                components::section_hint(
                    "Nitro and Predator keyboard lighting is optional and experimental, and requires a compatible Linuwu-Sense installation."
                ),
            ])
            .into();
        }

        let display_color = self.display_sync_color;
        let display_sync_active = self.effect_mode == crate::keyboard_effect::Mode::DisplaySync;
        let rainbow_active = self.effect_mode == crate::keyboard_effect::Mode::Rainbow;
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
                text("Keyboard color").size(13).style(theme::text_style),
                row![
                    column![
                        color_slider("Red", to_u8(self.color.r), Message::RedChanged),
                        color_slider("Green", to_u8(self.color.g), Message::GreenChanged),
                        color_slider("Blue", to_u8(self.color.b), Message::BlueChanged)
                    ]
                    .spacing(8)
                    .width(Length::FillPortion(3)),
                    column![
                        text("Hex color").size(11).style(theme::muted_text_style),
                        text_input("#rrggbb", &self.hex_color)
                            .on_input(Message::HexColorChanged)
                            .size(13)
                            .padding([7, 9])
                            .style(components::rounded_text_input_style)
                            .width(Fill),
                        row![
                            container(text(" "))
                                .width(20)
                                .height(20)
                                .style(move |theme| {
                                    container::Style {
                                        background: Some(Background::Color(self.color)),
                                        border: Border {
                                            color: theme::text(theme),
                                            width: 1.0,
                                            radius: 5.into(),
                                        },
                                        ..Default::default()
                                    }
                                }),
                            text("Enter 6-digit hex")
                                .size(11)
                                .style(theme::muted_text_style)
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
                    "Manual color · red {}, green {}, blue {} · brightness {}",
                    to_u8(self.color.r),
                    to_u8(self.color.g),
                    to_u8(self.color.b),
                    self.brightness
                ))
                .size(12)
                .style(theme::text_style),
                components::section_hint("Quick palette"),
                palette_swatches(self.color),
            ]
            .spacing(12),
        );
        let mut effect_buttons = row![components::choice_button(
            "Off",
            self.effect_mode == crate::keyboard_effect::Mode::Off
                && self.animation_mode == Off,
            Message::SetAnimation(Off)
        )]
        .spacing(10);
        if self.hardware_capabilities.breathing {
            effect_buttons = effect_buttons.push(components::choice_button(
                "Breathing",
                self.effect_mode != crate::keyboard_effect::Mode::DisplaySync
                    && self.animation_mode == Breathing,
                Message::SetAnimation(Breathing),
            ));
        }
        if self.hardware_capabilities.rgb_animations {
            effect_buttons = effect_buttons.push(components::choice_button(
                "Rainbow",
                self.effect_mode == crate::keyboard_effect::Mode::Rainbow
                    && self.animation_mode == Rainbow,
                Message::SetAnimation(Rainbow),
            ));
        }
        let mut effects = column![
            components::section_title("Keyboard effects"),
            effect_buttons
                .push(components::choice_button(
                    "Display sync",
                    display_sync_active,
                    Message::StartDisplaySync,
                ))
                .wrap(),
        ]
        .spacing(10);
        if self.hardware_capabilities.experimental_rgb_keyboard {
            effects = effects.push(components::section_hint(
                "Experimental / community-reported support. Some newer Acer keyboards accept lighting commands but do not visibly change. All four zones currently use the same color.",
            ));
        }
        if let Some((r, g, b)) = display_color {
            effects = effects.push(
                text(format!("Display color #{r:02x}{g:02x}{b:02x}"))
                    .size(12)
                    .style(theme::text_style),
            );
        } else if display_sync_active {
            effects = effects.push(components::section_hint("Waiting for display capture…"));
        }
        if display_sync_active {
            effects = effects.push(
                column![
                    row![
                        components::section_title("Display sync saturation"),
                        iced::widget::Space::new().width(Fill),
                        components::compact_action_icon_button(
                            "rotate",
                            "Reset",
                            Some(Message::ResetDisplaySyncSaturation)
                        )
                    ]
                    .width(Fill)
                    .align_y(Alignment::Center),
                    row![
                        components::field_label("Offset"),
                        slider(
                            -100..=100,
                            self.display_sync_saturation,
                            Message::DisplaySyncSaturationChanged
                        )
                        .width(Fill)
                        .style(primary_slider_style),
                        text(format!("{:+}%", self.display_sync_saturation)).width(54)
                    ]
                    .spacing(12)
                    .align_y(Alignment::Center),
                    components::section_hint(
                        "0% leaves the captured screen colors unchanged. Raise the offset to make them more vivid, or lower it to make them less vivid."
                    ),
                ]
                .spacing(10),
            );
        }
        if rainbow_active {
            effects = effects.push(
                column![
                    row![
                        components::section_title("Rainbow speed"),
                        iced::widget::Space::new().width(Fill),
                        components::compact_action_icon_button(
                            "rotate",
                            "Reset",
                            Some(Message::ResetRainbowSpeedOffset)
                        )
                    ]
                    .width(Fill)
                    .align_y(Alignment::Center),
                    row![
                        components::field_label("Offset"),
                        slider(
                            crate::keyboard_effect::RAINBOW_SPEED_OFFSET_MIN
                                ..=crate::keyboard_effect::RAINBOW_SPEED_OFFSET_MAX,
                            self.rainbow_speed_offset,
                            Message::RainbowSpeedOffsetChanged
                        )
                        .width(Fill)
                        .style(primary_slider_style),
                        text(format!("{:+}%", self.rainbow_speed_offset)).width(54)
                    ]
                    .spacing(12)
                    .align_y(Alignment::Center),
                    components::section_hint(
                        "0% uses the default cycle speed. Negative values slow it to half speed; positive values can double it."
                    ),
                ]
                .spacing(10),
            );
        }
        let animation = panel(effects);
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
                    .menu_window_padding(8)
                    .text_size(12)
                    .width(Length::Fixed(120.0))
                    .style(components::compact_pick_list_style)
                    .menu_style(components::compact_pick_list_menu_style)
                ]
                .spacing(12)
                .align_y(Alignment::Center),
                checkbox(self.keep_off_after_timeout)
                    .label("Keep RGB off after timeout")
                    .size(14)
                    .style(components::primary_checkbox_style)
                    .on_toggle(Message::KeepOffAfterTimeoutChanged),
                text("When enabled, activity will not turn the keyboard back on. Turn this off to restore lighting.")
                    .size(12)
                    .style(theme::muted_text_style),
                // text(timeout_status).size(12).color(MUTED)
            ]
            .spacing(10),
        );
        let content = column![
            keyboard_card(
                display_color.map_or(self.color, |(r, g, b)| iced::Color::from_rgb8(r, g, b)),
                self.brightness,
                self.rainbow_started,
                self.rainbow_speed_offset
            ),
            color_controls,
            animation
        ]
        .spacing(14);
        content.push(inactivity).width(Fill).into()
    }
}
