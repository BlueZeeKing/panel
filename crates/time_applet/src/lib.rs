use std::time::Duration;

use applet::{Applet, PALETTE};
use chrono::Local;
use iced::{
    Background, Border, Length, Padding, Task, time,
    widget::{self, container, text},
};

pub struct Time(String);

impl Applet for Time {
    type Message = String;

    fn new() -> (Self, Task<Self::Message>) {
        (
            Self(Local::now().format("%a, %b %d - %I:%M %p").to_string()),
            Task::none(),
        )
    }

    fn update(&mut self, message: Self::Message) -> Task<Self::Message> {
        self.0 = message;
        Task::none()
    }

    fn view<'a>(
        &'a self,
        _: iced::window::Id,
        _: &'a str,
    ) -> iced::Element<'a, Self::Message, iced::Theme, iced::Renderer> {
        container(text(&self.0).center().height(Length::Fill))
            .padding(Padding::new(0.).left(8.).right(8.))
            .style(|_| widget::container::Style {
                background: Some(Background::Color(PALETTE.background)),
                border: Border::default().rounded(7),
                ..Default::default()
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
        time::every(Duration::from_secs(20))
            .map(|_| Local::now().format("%a, %b %d - %I:%M %p").to_string())
    }
}
