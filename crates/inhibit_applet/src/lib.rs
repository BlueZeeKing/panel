use std::time::Duration;

use applet::{Applet, PALETTE};
use iced::{
    color,
    core::svg::Handle,
    time,
    widget::{self, button, center, container, text, Svg},
    Background, Border, Length, Padding, Radius, Shadow, Task,
};
use iced_winit::commands::idle::set_idle_inhibit;

pub struct Inhibit(bool);

impl Applet for Inhibit {
    type Message = iced::window::Id;

    fn new() -> (Self, Task<Self::Message>) {
        (Self(false), Task::none())
    }

    fn update(&mut self, message: Self::Message) -> Task<Self::Message> {
        self.0 = !self.0;
        set_idle_inhibit(message, self.0)
    }

    fn view<'a>(
        &'a self,
        id: iced::window::Id,
        _: &'a str,
    ) -> iced::Element<'a, Self::Message, iced::Theme, iced::Renderer> {
        button(center(
            Svg::new(Handle::from_memory(if self.0 {
                applet::icon!("bedtime_off").as_slice()
            } else {
                applet::icon!("bedtime").as_slice()
            }))
            .width(20)
            .height(20)
            .symbolic(true),
        ))
        .height(Length::Fill)
        .width(Length::Shrink)
        .on_press(id)
        .padding(Padding::new(0.).left(8.).right(8.))
        .style(|_, status| widget::button::Style {
            icon_color: None,
            text_color: PALETTE.text,
            background: Some(iced::Background::Color(match status {
                button::Status::Active => PALETTE.background,
                button::Status::Hovered => color!(0x282a2f),
                button::Status::Pressed => PALETTE.background,
                button::Status::Disabled => color!(0x93000a),
            })),
            border: Border::default().rounded(7),
            shadow: Shadow::default(),
            border_radius: Radius::new(7),
            border_width: 0.0,
            border_color: PALETTE.primary,
        })
        .into()
    }

    fn popup_view(
        &self,
        _: iced::window::Id,
    ) -> Option<iced::Element<'_, Self::Message, iced::Theme, iced::Renderer>> {
        None
    }

    fn subscription(&self) -> iced::Subscription<Self::Message> {
        iced::Subscription::none()
    }
}
