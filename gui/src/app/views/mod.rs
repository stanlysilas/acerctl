mod battery;
mod cooling;
mod dashboard;
mod key_remapping;
mod keyboard;
mod maintainers;
mod placeholders;
mod profiles;
mod settings;
mod system_controls;

use iced::widget::{button, column, container, row, rule, scrollable, text};
use iced::{Alignment, Background, Border, Color, Element, Fill, Length, Theme, Vector};
use std::time::Instant;

use iced_font_awesome::fa_icon_solid;

use crate::{about, components};

use super::theme;
use super::widgets::{panel_style, sidebar_social_link};
use super::{ControlCenter, Message, Page};

impl ControlCenter {
    pub(crate) fn view(&self) -> Element<'_, Message> {
        let labels_visible = self.sidebar_width > 112.0;
        let icon_theme = self.iced_theme();
        let icon_frame_time = Instant::now();
        let brand_identity = column![
            container(
                text("AcerCtl")
                    .size(22)
                    .font(iced::font::Font {
                        family: iced::font::Family::Name("DM Sans"),
                        weight: iced::font::Weight::Medium,
                        ..Default::default()
                    })
                    .style(theme::accent_text_style),
            ),
            text("Acer laptop hardware controls")
                .size(10)
                .style(theme::muted_text_style)
        ]
        .spacing(2)
        .align_x(Alignment::Start)
        .width(Length::Fixed(165.0));
        let toggle_icon = if self.sidebar_collapsed {
            "angles-right"
        } else {
            "angles-left"
        };
        let toggle = button(
            fa_icon_solid::<Theme>(toggle_icon)
                .size(14.0_f32)
                .style(theme::muted_text_style),
        )
        .padding(8)
        .style(|theme, status| button::Style {
            text_color: theme::text(theme),
            background: Some(Background::Color(if status == button::Status::Hovered {
                theme::surface(theme)
            } else {
                Color::TRANSPARENT
            })),
            border: Border {
                color: theme::border(theme),
                width: 1.0,
                radius: 7.into(),
            },
            ..Default::default()
        })
        .on_press(Message::ToggleSidebar);
        let toggle = iced::widget::tooltip(
            toggle,
            components::tooltip_label(if self.sidebar_collapsed {
                "Expand sidebar"
            } else {
                "Collapse sidebar"
            }),
            iced::widget::tooltip::Position::Right,
        );
        let brand: Element<'_, Message> = if labels_visible {
            row![
                brand_identity,
                iced::widget::Space::new().width(Fill),
                toggle
            ]
            .width(Fill)
            .align_y(Alignment::Center)
            .into()
        } else {
            container(toggle).width(Fill).center_x(Fill).into()
        };
        let section_label: Element<'_, Message> = iced::widget::Space::new().height(4).into();
        let navigation = column(
            Page::ALL
                .into_iter()
                .filter(|page| {
                    *page != Page::Performance || self.hardware_capabilities.performance_modes
                })
                .map(|page| {
                    components::sidebar_button(
                        page,
                        page.title(),
                        self.page == page,
                        !labels_visible,
                        self.hovered_sidebar_icon,
                        icon_frame_time,
                        if self.page == page {
                            theme::accent_foreground(&icon_theme)
                        } else {
                            theme::muted(&icon_theme)
                        },
                        theme::accent(&icon_theme),
                        Message::Navigate(page),
                    )
                }),
        )
        .spacing(5);
        let version: Element<'_, Message> = if labels_visible {
            container(
                text(format!("Version {}", env!("CARGO_PKG_VERSION")))
                    .size(12)
                    .style(theme::muted_text_style),
            )
            .width(Fill)
            .center_x(Fill)
            .into()
        } else {
            container(
                text(env!("CARGO_PKG_VERSION"))
                    .size(9)
                    .style(theme::muted_text_style),
            )
            .width(Fill)
            .center_x(Fill)
            .into()
        };
        let social_links = column![
            sidebar_social_link(
                "code-branch",
                "GitHub",
                about::REPOSITORY_URL,
                labels_visible
            ),
            sidebar_social_link(
                "star",
                "Star on GitHub",
                about::REPOSITORY_URL,
                labels_visible
            ),
            sidebar_social_link(
                "users",
                "Discord",
                "https://discord.gg/4eE6hSPwXr",
                labels_visible
            ),
            sidebar_social_link(
                "globe",
                "Official Site",
                "https://acerctl.vercel.app",
                labels_visible
            ),
        ]
        .spacing(6)
        .width(Fill);
        let nav = column![
            brand,
            section_label,
            navigation,
            iced::widget::Space::new().height(Fill),
            rule::horizontal(1),
            social_links,
            version
        ]
        .spacing(12)
        .padding(if labels_visible { 16 } else { 10 })
        .height(Fill);
        let header = container(
            column![
                text(self.page.title()).size(23).style(theme::text_style),
                text(self.page.description())
                    .size(12)
                    .style(theme::muted_text_style)
            ]
            .spacing(4)
            .padding([18, 26]),
        )
        .width(Fill)
        .style(|theme| panel_style(theme, theme::sidebar_bg(theme)));
        let content = column![self.page_content()]
            .spacing(14)
            .width(Fill)
            .max_width(840);
        let content = scrollable(
            container(content)
                .width(Fill)
                .center_x(Fill)
                .padding(iced::Padding::default().top(20).right(20).bottom(28)),
        )
        .height(Fill)
        .width(Fill);
        let content = container(content)
            .width(Fill)
            .center_x(Fill)
            .padding(iced::Padding::default().left(20));
        let body = column![header, content].spacing(0).height(Fill).width(Fill);
        let main = container(body)
            .height(Fill)
            .width(Fill)
            .style(|theme| panel_style(theme, theme::app_bg(theme)));
        let body: Element<'_, Message> = row![
            container(scrollable(nav).height(Fill))
                .width(Length::Fixed(self.sidebar_width))
                .height(Fill)
                .style(|theme| panel_style(theme, theme::sidebar_bg(theme))),
            main
        ]
        .height(Fill)
        .width(Fill)
        .into();
        let timed_notice: Element<'_, Message> = if let Some((ok, message, _)) = &self.notice {
            let popup = components::notice(message, *ok);
            let progress = self.notice_animation.clamp(0.0, 1.0);
            iced::widget::float(popup)
                .translate(move |bounds, viewport| {
                    Vector::new(
                        viewport.width - bounds.width - 16.0,
                        110.0 - 72.0 * (1.0 - progress),
                    )
                })
                .into()
        } else {
            iced::widget::Space::new().into()
        };

        // Keep the page body at the same tree position as notices appear and disappear so the
        // scrollable retains its offset across notification updates.
        let layers = if self.palette_editor_open {
            iced::widget::stack![
                body,
                timed_notice,
                iced::widget::opaque(self.palette_editor_view())
            ]
        } else {
            iced::widget::stack![body, timed_notice]
        };
        layers.width(Fill).height(Fill).into()
    }

    fn page_content(&self) -> Element<'_, Message> {
        match self.page {
            Page::Dashboard => self.dashboard_view(),
            Page::Profiles => self.profiles_view(),
            Page::Cooling => self.cooling_view(),
            Page::Keyboard => self.keyboard_view(),
            Page::KeyRemapping => self.key_remapping_view(),
            Page::Performance => self.performance_view(),
            Page::Battery => self.battery_view(),
            Page::Settings => self.settings_view(),
            Page::System => self.system_controls_view(),
            Page::Maintainers => self.maintainers_view(),
        }
    }
}
