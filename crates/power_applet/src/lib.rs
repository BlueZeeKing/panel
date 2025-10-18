use std::collections::HashMap;

use applet::{Applet, PALETTE};
use iced::{
    color,
    core::svg::Handle,
    runtime::platform_specific::wayland::popup::{SctkPopupSettings, SctkPositioner},
    widget::{self, button, column, container, svg},
    window::Id,
    Border, Length, Limits, Point, Radius, Rectangle, Shadow, Size, Task,
};
use wayland_protocols::xdg::shell::client::xdg_positioner;
use widgets::sensor::Sensor;

pub struct Power {
    popup: Option<Id>,
    button_bounds: HashMap<Id, Rectangle>,
    popup_size: Size,
}

#[derive(Debug, Clone)]
pub enum Message {
    OpenPopup(Id),
    SetPopupSize(Rectangle),
    SetBounds(Id, Rectangle),
    Suspend,
    Lock,
    Logout,
    Shutdown,
    Reboot,
    Nop,
}

impl Applet for Power {
    type Message = Message;

    fn new() -> (Self, Task<Self::Message>) {
        (
            Self {
                popup: None,
                button_bounds: HashMap::new(),
                popup_size: Size::new(125.0, 200.0),
            },
            Task::none(),
        )
    }

    fn update(&mut self, message: Self::Message) -> Task<Self::Message> {
        match message {
            Message::Nop => Task::none(),
            Message::SetBounds(id, rect) => {
                self.button_bounds.insert(id, rect);
                Task::none()
            }
            Message::OpenPopup(parent) => {
                let id = Id::unique();

                self.popup = Some(id);

                let bounds = self
                    .button_bounds
                    .get(&parent)
                    .cloned()
                    .unwrap_or(Rectangle::new(Point::ORIGIN, Size::UNIT));

                iced_winit::commands::popup::get_popup(SctkPopupSettings {
                    parent,
                    id,
                    positioner: SctkPositioner {
                        size: Some((
                            self.popup_size.width.ceil() as u32,
                            self.popup_size.height.ceil() as u32,
                        )),
                        size_limits: Limits::NONE,
                        anchor_rect: Rectangle {
                            x: bounds.x as i32,
                            y: bounds.y as i32,
                            width: bounds.width as i32,
                            height: bounds.height as i32,
                        },
                        anchor: xdg_positioner::Anchor::Bottom,
                        gravity: xdg_positioner::Gravity::Bottom,
                        constraint_adjustment: 1,
                        offset: (0, 4),
                        reactive: false,
                    },
                    parent_size: None,
                    grab: true,
                    close_with_children: false,
                    input_zone: None,
                })
            }
            Message::Suspend => Task::future(async {
                tokio::process::Command::new("systemctl")
                    .arg("suspend")
                    .spawn()
                    .unwrap();
                Message::Nop
            }),
            Message::Lock => Task::future(async {
                tokio::process::Command::new("loginctl")
                    .arg("lock-session")
                    .spawn()
                    .unwrap();
                Message::Nop
            }),
            Message::Logout => Task::future(async {
                tokio::process::Command::new("loginctl")
                    .arg("terminate-user")
                    .arg(std::env::var("USER").unwrap())
                    .spawn()
                    .unwrap();
                Message::Nop
            }),
            Message::Shutdown => Task::future(async {
                tokio::process::Command::new("systemctl")
                    .arg("poweroff")
                    .spawn()
                    .unwrap();
                Message::Nop
            }),
            Message::Reboot => Task::future(async {
                tokio::process::Command::new("systemctl")
                    .arg("reboot")
                    .spawn()
                    .unwrap();
                Message::Nop
            }),
            Message::SetPopupSize(size) => {
                self.popup_size = size.size();
                iced_winit::commands::popup::set_size(
                    self.popup.unwrap(),
                    self.popup_size.width.ceil() as u32,
                    self.popup_size.height.ceil() as u32,
                )
            }
        }
    }

    fn view<'a>(
        &'a self,
        window: iced::window::Id,
        _: &'a str,
    ) -> iced::Element<'a, Self::Message, iced::Theme, iced::Renderer> {
        Sensor::new(
            button(
                svg(Handle::from_memory(include_bytes!(
                    "../icons/archlinux-icon-crystal-256.svg"
                )))
                .style(|theme: &iced::Theme, _| widget::svg::Style {
                    color: Some(theme.palette().text),
                })
                .height(Length::Fill)
                .width(Length::Fill),
            )
            .on_press(Message::OpenPopup(window))
            .height(32)
            .width(32)
            .padding(8)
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
            }),
        )
        .on_bounds(move |bounds| Message::SetBounds(window, bounds))
        .into()
    }

    fn popup_view(
        &self,
        window: Id,
    ) -> Option<iced::Element<'_, Self::Message, iced::Theme, iced::Renderer>> {
        if self.popup.is_none_or(|id| id != window) {
            None
        } else {
            Some(
                Sensor::new(
                    container(
                        column([
                            button("Suspend")
                                .on_press(Message::Suspend)
                                .width(Length::Fill)
                                .style(widget::button::ghost)
                                .into(),
                            button("Lock")
                                .on_press(Message::Lock)
                                .width(Length::Fill)
                                .style(widget::button::ghost)
                                .into(),
                            button("Logout")
                                .on_press(Message::Logout)
                                .width(Length::Fill)
                                .style(widget::button::ghost)
                                .into(),
                            button("Shutdown")
                                .on_press(Message::Shutdown)
                                .width(Length::Fill)
                                .style(widget::button::ghost)
                                .into(),
                            button("Reboot")
                                .on_press(Message::Reboot)
                                .width(Length::Fill)
                                .style(widget::button::ghost)
                                .into(),
                        ])
                        .spacing(7),
                    )
                    .style(|_| widget::container::Style {
                        background: Some(iced::Background::Color(PALETTE.background)),
                        border: Border::default().rounded(7),
                        ..Default::default()
                    })
                    .padding(7),
                )
                .on_bounds(Message::SetPopupSize)
                .into(),
            )
        }
    }

    fn subscription(&self) -> iced::Subscription<Self::Message> {
        iced::Subscription::none()
    }
}
