use applet::{get_system_connection, Applet, PALETTE};
use futures_lite::{stream, StreamExt};
use iced::{
    alignment::{Horizontal, Vertical},
    border, color,
    futures::FutureExt,
    mouse,
    widget::{
        self,
        canvas::{self, Fill, Geometry},
        container, text, tooltip, Row,
    },
    Border, Color, Element, Font, Length, Padding, Point, Rectangle, Renderer, Size, Subscription,
    Task, Theme,
};

use crate::{device::DeviceProxy, upower::UPowerProxy};

mod device;
mod upower;

#[derive(Debug, Clone)]
pub enum Message {
    NewPercentage(f32),
    State(u32),
    OnBattery(bool),
}

#[derive(Debug, Default)]
pub struct Battery {
    percentage: f32,
    state: u32,
    on_battery: bool,
    cache: canvas::Cache,
}

impl Applet for Battery {
    type Message = Message;

    fn new() -> (Self, Task<Self::Message>) {
        (Default::default(), Task::none())
    }

    fn update(&mut self, message: Self::Message) -> Task<Self::Message> {
        self.cache.clear();
        match message {
            Message::NewPercentage(percentage) => self.percentage = percentage,
            Message::State(state) => self.state = state,
            Message::OnBattery(on_battery) => self.on_battery = on_battery,
        }

        Task::none()
    }

    fn view<'a>(
        &'a self,
        _: iced::window::Id,
        _: &'a str,
    ) -> Element<'a, Self::Message, iced::Theme, iced::Renderer> {
        container(
            Row::from_iter([
                text(format!("{}%", self.percentage))
                    .height(Length::Fill)
                    .align_y(Vertical::Center)
                    .align_x(Horizontal::Center)
                    .into(),
                canvas::Canvas::new(self)
                    .width(20.0)
                    .height(Length::Fill)
                    .into(),
            ])
            .spacing(8.0),
        )
        .padding(Padding::new(0.).left(8.).right(8.))
        .style(|_| widget::container::Style {
            background: Some(iced::Background::Color(PALETTE.background)),
            border: Border::default().rounded(7),
            ..Default::default()
        })
        .into()
    }

    fn popup_view(
        &self,
        _: iced::window::Id,
    ) -> Option<Element<'_, Self::Message, iced::Theme, iced::Renderer>> {
        None
    }

    fn subscription(&self) -> Subscription<Self::Message> {
        Subscription::run(|| {
            async {
                let conn = get_system_connection().await;
                let device = DeviceProxy::new(conn).await.unwrap();
                let manager = UPowerProxy::new(conn).await.unwrap();

                stream::once(Message::NewPercentage(
                    device.percentage().await.unwrap() as f32
                ))
                .chain(stream::once(Message::State(device.state().await.unwrap())))
                .chain(stream::once(Message::OnBattery(
                    manager.on_battery().await.unwrap(),
                )))
                .chain(stream::race(
                    device
                        .receive_percentage_changed()
                        .await
                        .then(|value| async move { value.get().await.unwrap() })
                        .map(|percent| Message::NewPercentage(percent as f32)),
                    stream::race(
                        device
                            .receive_state_changed()
                            .await
                            .then(|value| async move { value.get().await.unwrap() })
                            .map(Message::State),
                        manager
                            .receive_on_battery_changed()
                            .await
                            .then(|value| async move { value.get().await.unwrap() })
                            .map(Message::OnBattery),
                    ),
                ))
            }
            .flatten_stream()
        })
    }
}

impl Battery {
    fn charging(&self) -> bool {
        if !self.on_battery {
            true
        } else {
            self.state == 1
        }
    }
}

const HEIGHT: f32 = 10.0;

const BG: Color = Color::from_rgb(0.5, 0.5, 0.5);
const FG: Color = Color::from_rgb(1.0, 1.0, 1.0);

const CHARGING_BG: Color = Color::from_rgb(0.25, 0.5, 0.25);
const CHARGING_FG: Color = Color::from_rgb(0.5, 1.0, 0.5);

const LOW_BG: Color = Color::from_rgb(0.5, 0.25, 0.25);
const LOW_FG: Color = Color::from_rgb(1.0, 0.5, 0.5);

impl<M> canvas::Program<M> for Battery {
    type State = ();

    fn draw(
        &self,
        state: &Self::State,
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Vec<Geometry<Renderer>> {
        vec![self.cache.draw(renderer, bounds.size(), |frame| {
            let low = self.percentage < 20.0;

            let bg = if self.charging() {
                CHARGING_BG
            } else if low {
                LOW_BG
            } else {
                BG
            };

            let fg = if self.charging() {
                CHARGING_FG
            } else if low {
                LOW_FG
            } else {
                FG
            };

            frame.fill(
                &canvas::Path::rounded_rectangle(
                    Point::new(0.0, frame.center().y - HEIGHT / 2.0),
                    Size::new(bounds.width - 2.0, HEIGHT),
                    border::radius(3.0),
                ),
                bg,
            );

            frame.fill(
                &canvas::Path::rounded_rectangle(
                    Point::new(0.0, frame.center().y - HEIGHT / 2.0),
                    Size::new((bounds.width - 2.0) * self.percentage / 100.0, HEIGHT),
                    border::radius(3.0),
                ),
                fg,
            );

            frame.fill(
                &canvas::Path::rounded_rectangle(
                    Point::new(bounds.width - 1.0, frame.center().y - HEIGHT / 2.0 * 0.5),
                    Size::new(1.0, HEIGHT * 0.5),
                    border::radius(1),
                ),
                if self.percentage == 100.0 { fg } else { bg },
            );
        })]
    }
}
