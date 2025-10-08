// Copyright 2023 System76 <info@system76.com>
// SPDX-License-Identifier: GPL-3.0-only

use std::collections::HashMap;

use applet::PALETTE;
use iced::{
    core::image,
    runtime::platform_specific::wayland::popup::{SctkPopupSettings, SctkPositioner},
    widget::{self, button, container, svg},
    window::Id,
    Border, Element, Length, Limits, Point, Rectangle, Size, Task,
};
use iced_winit::{
    commands::{activation::request_token, popup::destroy_popup},
    futures::MaybeSend,
};
use wayland_protocols::xdg::shell::client::xdg_positioner;
use widgets::{icon::Named, sensor::Sensor};

use crate::subscriptions::status_notifier_item::{IconUpdate, Layout, StatusNotifierItem};

#[derive(Clone, Debug)]
pub enum Msg {
    Layout(Result<Layout, String>),
    Icon(IconUpdate),
    Click(i32, bool),
    OpenPopup(Id),
    SetPopupSize(Rectangle),
    SetBounds(Id, Rectangle),
}

#[derive(Clone)]
enum Handle {
    Image(image::Handle),
    Svg(svg::Handle),
}

pub struct State {
    item: StatusNotifierItem,
    layout: Option<Layout>,
    expanded: Option<i32>,
    icon_name: String,
    // TODO handle icon with multiple sizes?
    icon_pixmap: Option<Handle>,

    pub popup: Option<Id>,
    button_bounds: HashMap<Id, Rectangle>,
    popup_size: Size,
}

impl State {
    pub fn new(item: StatusNotifierItem) -> (Self, iced::Task<Msg>) {
        (
            Self {
                item,
                layout: None,
                expanded: None,
                icon_name: String::new(),
                icon_pixmap: None,

                popup: None,
                button_bounds: HashMap::new(),
                popup_size: Size::new(100.0, 700.0),
            },
            iced::Task::none(),
        )
    }

    pub fn update(&mut self, message: Msg) -> iced::Task<Msg> {
        match message {
            Msg::Layout(layout) => {
                match layout {
                    Ok(layout) => {
                        self.layout = Some(layout);
                    }
                    Err(err) => eprintln!("Error getting layout from icon: {}", err),
                }
                iced::Task::none()
            }
            Msg::Icon(update) => {
                match update {
                    IconUpdate::Name(name) => {
                        self.icon_name = name;
                    }
                    IconUpdate::Pixmap(icons) => {
                        self.icon_pixmap = icons
                                    .into_iter()
                                    .max_by_key(|i| (i.width, i.height))
                                    .map(|mut i| {
                                        if i.width <= 0 || i.height <= 0 || i.bytes.is_empty() {
                                            // App sent invalid icon data during initialization - show placeholder until NewIcon signal
                                            eprintln!("Skipping invalid icon: {}x{} with {} bytes, app may still be initializing",
                                                    i.width, i.height, i.bytes.len());
                                            Handle::Svg(svg::Handle::from_memory(applet::icon!("question_mark")))
                                        } else {
                                            // Convert ARGB to RGBA
                                            for pixel in i.bytes.chunks_exact_mut(4) {
                                                pixel.rotate_left(1);
                                            }
                                            Handle::Image(image::Handle::from_rgba(i.width as u32, i.height as u32, i.bytes))
                                        }
                                    });
                    }
                }

                iced::Task::none()
            }
            Msg::Click(id, is_submenu) => {
                if is_submenu {
                    self.expanded = if self.expanded != Some(id) {
                        Some(id)
                    } else {
                        None
                    };
                } else {
                    // TODO: Close menu?
                }

                let menu_proxy = self.item.menu_proxy().clone();
                let item_proxy = self.item.item_proxy().clone();

                request_token(None, None).then(move |token| {
                    let menu_proxy = menu_proxy.clone();
                    let item_proxy = item_proxy.clone();
                    Task::perform(
                        async move {
                            let _ = item_proxy
                                .provide_xdg_activation_token(token.unwrap())
                                .await;
                            let _ = menu_proxy.event(id, "clicked", &0.into(), 0).await;
                        },
                        |_| (),
                    )
                    .discard()
                })
            }
            Msg::SetBounds(id, rect) => {
                self.button_bounds.insert(id, rect);
                Task::none()
            }
            Msg::SetPopupSize(size) => {
                self.popup_size = size.size();
                iced_winit::commands::popup::set_size(
                    self.popup.unwrap(),
                    self.popup_size.width.ceil() as u32,
                    self.popup_size.height.ceil() as u32,
                )
            }
            Msg::OpenPopup(parent) => {
                let id = Id::unique();

                self.popup = Some(id);

                let bounds = self
                    .button_bounds
                    .get(&parent)
                    .cloned()
                    .unwrap_or(Rectangle::new(Point::ORIGIN, Size::UNIT));

                Task::batch([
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
                    }),
                    Task::perform(self.opened(), |_| ()).discard(),
                ])
            }
        }
    }

    pub fn view<'a>(
        &'a self,
        window: iced::window::Id,
        _: &'a str,
    ) -> iced::Element<'a, Msg, iced::Theme, iced::Renderer> {
        let named_icon = Named::new(self.icon_name.as_str()).path().map(|path| {
            if path.ends_with(".svg") {
                Handle::Svg(svg::Handle::from_path(path))
            } else {
                Handle::Image(image::Handle::from_path(path))
            }
        });

        Sensor::new(
            button(
                match named_icon
                    .or(self.icon_pixmap.clone())
                    .unwrap_or(Handle::Svg(svg::Handle::from_memory(applet::icon!(
                        "question_mark"
                    )))) {
                    Handle::Image(handle) => {
                        Element::from(iced::widget::image(handle).width(20).height(20))
                    }
                    Handle::Svg(handle) => {
                        Element::from(iced::widget::svg(handle).width(20).height(20))
                    }
                },
            )
            .width(Length::Shrink)
            .height(Length::Shrink)
            .padding(4)
            .on_press(Msg::OpenPopup(window))
            .style(widget::button::ghost),
        )
        .on_bounds(move |bounds| Msg::SetBounds(window, bounds))
        .into()
    }

    pub fn popup_view(
        &self,
        window: iced::window::Id,
    ) -> Option<iced::Element<'_, Msg, iced::Theme, iced::Renderer>> {
        let Some(layout) = self.layout.as_ref() else {
            return None;
        };

        if self.popup.is_none_or(|id| id != window) {
            None
        } else {
            Some(
                Sensor::new(
                    container(layout_view(layout, self.expanded))
                        .style(|_| widget::container::Style {
                            background: Some(iced::Background::Color(PALETTE.background)),
                            border: Border::default().rounded(7),
                            ..Default::default()
                        })
                        .padding(10)
                        .width(275)
                        .height(iced::Length::Shrink),
                )
                .apply_height_limit(false)
                .apply_width_limit(false)
                .on_bounds(Msg::SetPopupSize)
                .into(),
            )
        }
    }

    pub fn subscription(&self) -> iced::Subscription<Msg> {
        iced::Subscription::batch([
            self.item.layout_subscription().map(Msg::Layout),
            self.item.icon_subscription().map(Msg::Icon),
        ])
    }

    fn opened(&self) -> impl Future<Output = ()> + MaybeSend + 'static {
        let menu_proxy = self.item.menu_proxy().clone();
        async move {
            let _ = menu_proxy.event(0, "opened", &0i32.into(), 0).await;
            let _ = menu_proxy.about_to_show(0).await;
        }
    }

    fn closed(&self) -> impl Future<Output = ()> + MaybeSend + 'static {
        let menu_proxy = self.item.menu_proxy().clone();
        async move {
            let _ = menu_proxy.event(0, "closed", &0i32.into(), 0).await;
        }
    }

    pub fn close(&mut self) -> iced::Task<()> {
        if let Some(popup) = self.popup.take() {
            Task::batch([
                destroy_popup(popup),
                Task::perform(self.closed(), |_| ()).discard(),
            ])
        } else {
            Task::perform(self.closed(), |_| ()).discard()
        }
    }

    pub fn name(&self) -> &str {
        self.item.name()
    }
}

fn layout_view(layout: &Layout, expanded: Option<i32>) -> Element<Msg> {
    iced::widget::column(layout.children().iter().filter_map(|i| {
        if !i.visible() {
            None
        } else if i.type_() == Some("separator") {
            Some(iced::widget::horizontal_rule(2).into())
        } else if let Some(label) = i.label() {
            // Strip _ when not doubled
            // TODO: interpret as "access key"? And label with underline.
            let mut is_underscore = false;
            let label = label
                .chars()
                .filter(|c| {
                    let prev_is_underscore = is_underscore;
                    is_underscore = !is_underscore && *c == '_';
                    *c != '_' || prev_is_underscore
                })
                .collect::<String>();

            let is_submenu = i.children_display() == Some("submenu");
            let is_expanded = expanded == Some(i.id());

            let text = iced::widget::text(label).width(iced::Length::Fill);

            let mut children: Vec<iced::Element<_>> = vec![text.into()];
            if is_submenu {
                let icon = svg(svg::Handle::from_memory(if is_expanded {
                    applet::icon!("arrow_drop_up").as_slice()
                } else {
                    applet::icon!("arrow_drop_down").as_slice()
                }))
                .symbolic(true)
                .width(24)
                .height(24);
                children.push(icon.into());
            }
            if let Some(icon_data) = i.icon_data() {
                let handle = iced::widget::image::Handle::from_bytes(icon_data.to_vec());
                children.insert(0, iced::widget::Image::new(handle).into());
            } else if let Some(icon_name) = i.icon_name() {
                // let icon = cosmic::widget::icon::from_name(icon_name)
                //     .size(14)
                //     .symbolic(true);
                // children.insert(0, icon.into());

                if let Some(path) = Named::new(icon_name).path() {
                    if path.ends_with(".svg") {
                        children.insert(
                            0,
                            iced::widget::Svg::new(svg::Handle::from_path(path))
                                .width(24)
                                .height(24)
                                .into(),
                        );
                    } else {
                        children.insert(
                            0,
                            iced::widget::Image::new(image::Handle::from_path(path))
                                .width(24)
                                .height(24)
                                .into(),
                        );
                    }
                }
            }
            if i.toggle_state() == Some(1) {
                let icon = svg(svg::Handle::from_memory(applet::icon!("check_small")))
                    .symbolic(true)
                    .width(24)
                    .height(24);
                children.push(icon.into());
            }
            let button = row_button(children).on_press(Msg::Click(i.id(), is_submenu));

            if is_submenu && is_expanded {
                Some(
                    iced::widget::column![
                        button,
                        // XXX nested
                        iced::widget::container(layout_view(i, None)).padding(iced::Padding {
                            left: 12.,
                            ..iced::Padding::ZERO
                        })
                    ]
                    .into(),
                )
            } else {
                Some(button.into())
            }
        } else {
            None
        }
    }))
    .spacing(3)
    .into()
}

fn row_button(content: Vec<Element<Msg>>) -> iced::widget::Button<Msg> {
    button(
        iced::widget::Row::with_children(content)
            .spacing(8)
            .align_y(iced::Alignment::Center)
            .width(iced::Length::Fill),
    )
    .style(button::ghost)
}
