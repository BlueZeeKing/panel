use std::{collections::HashMap, thread};

use applet::{Applet, PALETTE};
use astal_wp::{Endpoint, MediaClass, NodeExt, Wp};
use glib::{clone, object::Cast, MainLoop, SignalGroup};
use iced::{
    alignment::{Horizontal, Vertical},
    color,
    core::svg::Handle,
    runtime::platform_specific::wayland::popup::{SctkPopupSettings, SctkPositioner},
    widget::{
        self, button, container, horizontal_rule, slider, svg, text, toggler, tooltip, Column, Row,
        Space,
    },
    window::Id,
    Alignment, Border, Element, Length, Limits, Padding, Point, Radius, Rectangle, Shadow, Size,
    Subscription, Task,
};
use tokio::sync::mpsc::{channel, Sender};
use tokio_stream::wrappers::ReceiverStream;
use wayland_protocols::xdg::shell::client::xdg_positioner;
use widgets::sensor::Sensor;

#[derive(Debug, Clone)]
pub struct Node {
    id: u32,
    name: String,
    description: String,
    volume: f64,
    mute: bool,
    class: MediaClass,
    default: Option<bool>,
}

pub struct Volume {
    nodes: HashMap<u32, Node>,
    popup: Option<Id>,
    button_bounds: HashMap<Id, Rectangle>,
    popup_size: Size,
    action_sender: Option<Sender<Action>>,
}

pub enum Action {
    SetVolume(u32, f64),
    SetMute(u32, bool),

    SetDefault(u32),
}

#[derive(Debug, Clone)]
pub enum Message {
    Nop,
    ActionSender(Sender<Action>),

    GetVolume(u32, f64),
    GetMute(u32, bool),
    GetName(u32, String),
    GetDescription(u32, String),
    GetClass(u32, MediaClass),
    GetDefault(u32, bool),

    SetVolume(u32, f64),
    SetMute(u32, bool),
    SetDefault(u32),

    NewNode(Node),
    RemoveNode(u32),

    OpenPopup(Id),
    SetPopupSize(Rectangle),
    SetBounds(Id, Rectangle),
}

impl Applet for Volume {
    type Message = Message;

    fn new() -> (Self, Task<Self::Message>) {
        (
            Self {
                nodes: HashMap::new(),
                popup: None,
                button_bounds: HashMap::new(),
                popup_size: Size::new(400.0, 700.0),
                action_sender: None,
            },
            Task::none(),
        )
    }

    fn update(&mut self, message: Self::Message) -> Task<Self::Message> {
        match message {
            Message::ActionSender(sender) => {
                self.action_sender = Some(sender);
                Task::none()
            }
            Message::SetBounds(id, rect) => {
                self.button_bounds.insert(id, rect);
                Task::none()
            }
            Message::SetPopupSize(size) => {
                self.popup_size = size.size();
                iced_winit::commands::popup::set_size(
                    self.popup.unwrap(),
                    self.popup_size.width.ceil() as u32,
                    self.popup_size.height.ceil() as u32,
                )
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
            Message::GetVolume(id, volume) => {
                if let Some(node) = self.nodes.get_mut(&id) {
                    node.volume = volume;
                }

                Task::none()
            }
            Message::GetMute(id, mute) => {
                if let Some(node) = self.nodes.get_mut(&id) {
                    node.mute = mute;
                }

                Task::none()
            }
            Message::GetName(id, name) => {
                if let Some(node) = self.nodes.get_mut(&id) {
                    node.name = name;
                }

                Task::none()
            }
            Message::GetDescription(id, desc) => {
                if let Some(node) = self.nodes.get_mut(&id) {
                    node.description = desc;
                }

                Task::none()
            }
            Message::GetClass(id, class) => {
                if let Some(node) = self.nodes.get_mut(&id) {
                    node.class = class;
                }

                Task::none()
            }
            Message::GetDefault(id, default) => {
                if let Some(node) = self.nodes.get_mut(&id) {
                    node.default = Some(default);
                }

                Task::none()
            }
            Message::NewNode(node) => {
                self.nodes.insert(node.id, node);

                Task::none()
            }
            Message::RemoveNode(id) => {
                self.nodes.remove(&id);

                Task::none()
            }
            Message::SetVolume(id, volume) => {
                if let Some(node) = self.nodes.get_mut(&id) {
                    node.volume = volume;
                }

                let sender = self.action_sender.as_ref().unwrap().clone();

                Task::perform(
                    async move { sender.send(Action::SetVolume(id, volume)).await },
                    |_| (),
                )
                .discard()
            }
            Message::SetMute(id, mute) => {
                if let Some(node) = self.nodes.get_mut(&id) {
                    node.mute = mute;
                }

                let sender = self.action_sender.as_ref().unwrap().clone();

                Task::perform(
                    async move { sender.send(Action::SetMute(id, mute)).await },
                    |_| (),
                )
                .discard()
            }
            Message::Nop => Task::none(),
            Message::SetDefault(id) => {
                if let Some(node) = self.nodes.get_mut(&id) {
                    node.default = Some(true);
                }

                let sender = self.action_sender.as_ref().unwrap().clone();

                Task::perform(
                    async move { sender.send(Action::SetDefault(id)).await },
                    |_| (),
                )
                .discard()
            }
        }
    }

    fn view<'a>(
        &'a self,
        window: iced::window::Id,
        _: &'a str,
    ) -> iced::Element<'a, Self::Message, iced::Theme, iced::Renderer> {
        let (volume, mute) = self
            .nodes
            .iter()
            .find(|(_, node)| node.default.unwrap_or(false) && node.class == MediaClass::AudioSink)
            .map(|(_, node)| (node.volume, node.mute))
            .unwrap_or_default();
        Sensor::new(
            button(
                Row::from_iter([
                    text(format!("{:.0}%", volume * 100.0))
                        .height(Length::Fill)
                        .align_y(Vertical::Center)
                        .align_x(Horizontal::Center)
                        .into(),
                    get_icon(mute, volume).into(),
                ])
                .align_y(Alignment::Center)
                .spacing(8.0),
            )
            .on_press(Message::OpenPopup(window))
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
            }),
        )
        .on_bounds(move |bounds| Message::SetBounds(window, bounds))
        .into()
    }

    fn popup_view(
        &self,
        window: iced::window::Id,
    ) -> Option<iced::Element<'_, Self::Message, iced::Theme, iced::Renderer>> {
        if self.popup.is_none_or(|id| id != window) {
            None
        } else {
            let mut output_col = Column::new();

            for (idx, (_, node)) in self
                .nodes
                .iter()
                .filter(|(_, node)| node.class == MediaClass::AudioSink)
                .enumerate()
            {
                if idx != 0 {
                    output_col = output_col.push(Space::new(Length::Fill, 10));
                }

                if node.description.len() > 40 {
                    output_col =
                        output_col.push(text(format!("{}...", node.description.split_at(40).0)));
                } else {
                    output_col = output_col.push(text(&node.description));
                }

                output_col = output_col.push(
                    Row::from_iter([
                        button(get_icon(node.mute, node.volume).style(|theme, status| {
                            widget::svg::Style {
                                color: Some(
                                    widget::button::secondary(
                                        theme,
                                        widget::button::Status::Active,
                                    )
                                    .text_color,
                                ),
                            }
                        }))
                        .padding(4)
                        .on_press(Message::SetMute(node.id, !node.mute))
                        .style(widget::button::secondary)
                        .into(),
                        slider(0.0..=1.0, node.volume, |new_vol| {
                            Message::SetVolume(node.id, new_vol)
                        })
                        .step(0.01)
                        .into(),
                        toggler(node.default.unwrap())
                            .on_toggle(|val| {
                                if val {
                                    Message::SetDefault(node.id)
                                } else {
                                    Message::Nop
                                }
                            })
                            .into(),
                    ])
                    .align_y(Vertical::Center)
                    .spacing(7),
                );
            }

            let mut input_col = Column::new();

            for (idx, (_, node)) in self
                .nodes
                .iter()
                .filter(|(_, node)| node.class == MediaClass::AudioSource)
                .enumerate()
            {
                if idx != 0 {
                    input_col = input_col.push(Space::new(Length::Fill, 10));
                }

                if node.description.len() > 40 {
                    input_col =
                        input_col.push(text(format!("{}...", node.description.split_at(40).0)));
                } else {
                    input_col = input_col.push(text(&node.description));
                }

                input_col = input_col.push(
                    Row::from_iter([
                        button(
                            svg(Handle::from_memory(if node.mute {
                                include_bytes!("../icons/mic_off.svg").as_slice()
                            } else {
                                include_bytes!("../icons/mic.svg").as_slice()
                            }))
                            .height(20)
                            .width(20)
                            .style(|theme, status| {
                                widget::svg::Style {
                                    color: Some(
                                        widget::button::secondary(
                                            theme,
                                            widget::button::Status::Active,
                                        )
                                        .text_color,
                                    ),
                                }
                            }),
                        )
                        .padding(4)
                        .on_press(Message::SetMute(node.id, !node.mute))
                        .style(widget::button::secondary)
                        .into(),
                        slider(0.0..=1.0, node.volume, |new_vol| {
                            Message::SetVolume(node.id, new_vol)
                        })
                        .step(0.01)
                        .into(),
                        toggler(node.default.unwrap())
                            .on_toggle(|val| {
                                if val {
                                    Message::SetDefault(node.id)
                                } else {
                                    Message::Nop
                                }
                            })
                            .into(),
                    ])
                    .align_y(Vertical::Center)
                    .spacing(7),
                );
            }

            Some(
                Sensor::new(
                    container(
                        Column::from_iter([
                            text("Audio Output").size(16).into(),
                            output_col.spacing(5).width(Length::Shrink).into(),
                            horizontal_rule(1).into(),
                            text("Audio Input").size(16).into(),
                            input_col.spacing(5).width(Length::Shrink).into(),
                        ])
                        .width(Length::Shrink)
                        .spacing(10),
                    )
                    .style(|_| widget::container::Style {
                        background: Some(iced::Background::Color(PALETTE.background)),
                        border: Border::default().rounded(7),
                        ..Default::default()
                    })
                    .padding(10),
                )
                .on_bounds(Message::SetPopupSize)
                .into(),
            )
        }
    }

    fn subscription(&self) -> Subscription<Self::Message> {
        Subscription::run(|| {
            let (msg_sender, msg_receiver) = channel::<Message>(10);

            let main_loop = MainLoop::new(None, false);

            let wp = Wp::default().unwrap();
            wp.connect_ready(clone!(
                #[strong]
                msg_sender,
                move |wp| {
                    for node in wp.nodes() {
                        handle_new_node(&msg_sender, &node);
                    }

                    wp.connect_node_added(clone!(
                        #[strong]
                        msg_sender,
                        move |wp, node| {
                            handle_new_node(&msg_sender, node);
                        }
                    ));

                    wp.connect_node_removed(clone!(
                        #[strong]
                        msg_sender,
                        move |wp, node| {
                            msg_sender
                                .blocking_send(Message::RemoveNode(node.id()))
                                .unwrap();
                        }
                    ));

                    let (action_sender, mut action_receiver) = channel::<Action>(10);
                    msg_sender
                        .blocking_send(Message::ActionSender(action_sender))
                        .unwrap();

                    glib::spawn_future_local(clone!(
                        #[strong]
                        wp,
                        async move {
                            while let Some(action) = action_receiver.recv().await {
                                match action {
                                    Action::SetVolume(id, vol) => {
                                        if let Some(node) = wp.node(id) {
                                            node.set_volume(vol);
                                        }
                                    }
                                    Action::SetMute(id, mute) => {
                                        if let Some(node) = wp.node(id) {
                                            node.set_mute(mute);
                                        }
                                    }
                                    Action::SetDefault(id) => {
                                        if let Some(node) = wp.node(id).and_then(|node| {
                                            node.downcast::<astal_wp::Endpoint>().ok()
                                        }) {
                                            node.set_is_default(true);
                                        }
                                    }
                                }
                            }
                        }
                    ));
                }
            ));

            thread::spawn(move || main_loop.run());

            ReceiverStream::new(msg_receiver)
        })
    }
}

fn get_icon<'a>(mute: bool, volume: f64) -> widget::Svg<'a> {
    svg(Handle::from_memory(if mute {
        include_bytes!("../icons/volume_off.svg").as_slice()
    } else if volume > 2.0 / 3.0 {
        include_bytes!("../icons/volume_up.svg").as_slice()
    } else if volume < 1.0 / 3.0 {
        include_bytes!("../icons/volume_mute.svg").as_slice()
    } else {
        include_bytes!("../icons/volume_down.svg").as_slice()
    }))
    .style(|theme: &iced::Theme, _| widget::svg::Style {
        color: Some(theme.palette().text),
    })
    .height(20)
    .width(20)
}

fn handle_new_node(msg_sender: &Sender<Message>, node: &astal_wp::Node) {
    msg_sender
        .blocking_send(Message::NewNode(Node {
            id: node.id(),
            name: node.name().map(|str| str.to_string()).unwrap_or_default(),
            description: node
                .description()
                .map(|str| str.to_string())
                .unwrap_or_default(),
            volume: node.volume(),
            mute: node.is_muted(),
            class: node.media_class(),
            default: node
                .downcast_ref::<astal_wp::Endpoint>()
                .map(|endpoint| endpoint.is_default()),
        }))
        .unwrap();

    node.connect_name_notify(clone!(
        #[strong]
        msg_sender,
        move |node| {
            msg_sender
                .blocking_send(Message::GetName(
                    node.id(),
                    node.name().map(|str| str.to_string()).unwrap_or_default(),
                ))
                .unwrap();
        }
    ));

    node.connect_description_notify(clone!(
        #[strong]
        msg_sender,
        move |node| {
            msg_sender
                .blocking_send(Message::GetDescription(
                    node.id(),
                    node.description()
                        .map(|str| str.to_string())
                        .unwrap_or_default(),
                ))
                .unwrap();
        }
    ));

    node.connect_volume_notify(clone!(
        #[strong]
        msg_sender,
        move |node| {
            msg_sender
                .blocking_send(Message::GetVolume(node.id(), node.volume()))
                .unwrap();
        }
    ));

    node.connect_mute_notify(clone!(
        #[strong]
        msg_sender,
        move |node| {
            msg_sender
                .blocking_send(Message::GetMute(node.id(), node.is_muted()))
                .unwrap();
        }
    ));

    node.connect_media_class_notify(clone!(
        #[strong]
        msg_sender,
        move |node| {
            msg_sender
                .blocking_send(Message::GetClass(node.id(), node.media_class()))
                .unwrap();
        }
    ));

    if let Some(endpoint) = node.downcast_ref::<astal_wp::Endpoint>() {
        endpoint.connect_is_default_notify(clone!(
            #[strong]
            msg_sender,
            move |node| {
                msg_sender
                    .blocking_send(Message::GetDefault(node.id(), node.is_default()))
                    .unwrap();
            }
        ));
    }
}
