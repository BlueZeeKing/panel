// Copyright 2023 System76 <info@system76.com>
// SPDX-License-Identifier: GPL-3.0-only

// use cosmic::{
//     app,
//     applet::cosmic_panel_config::PanelAnchor,
//     applet::token::subscription::{activation_token_subscription, TokenRequest, TokenUpdate},
//     cctk::sctk::reexports::calloop,
//     iced::{
//         self,
//         platform_specific::shell::commands::popup::{destroy_popup, get_popup},
//         window, Subscription,
//     },
//     surface,
//     widget::{container, mouse_area},
//     Element, Task,
// };
use std::collections::BTreeMap;

use applet::{Applet, PALETTE};
use iced::{
    alignment::Vertical,
    widget::{self, container, text},
    window::{self, Id},
    Background, Border, Length, Task,
};
use iced_winit::commands::popup::destroy_popup;

use crate::{components::status_menu, subscriptions::status_notifier_watcher};

#[derive(Clone, Debug)]
pub enum Msg {
    StatusMenu((usize, status_menu::Msg)),
    StatusNotifier(status_notifier_watcher::Event),
}

#[derive(Default)]
pub struct App {
    connection: Option<zbus::Connection>,
    menus: BTreeMap<usize, status_menu::State>,
    max_menu_id: usize,
    old_popup: Option<Id>,
}

impl App {
    fn next_menu_id(&mut self) -> usize {
        self.max_menu_id += 1;
        self.max_menu_id
    }
}

impl Applet for App {
    type Message = Msg;

    fn new() -> (Self, Task<Self::Message>) {
        (Self::default(), Task::none())
    }

    fn update(&mut self, message: Self::Message) -> Task<Self::Message> {
        match message {
            Msg::StatusMenu((id, msg)) => match self.menus.get_mut(&id) {
                Some(state) => state.update(msg).map(move |msg| Msg::StatusMenu((id, msg))),
                None => Task::none(),
            },
            Msg::StatusNotifier(event) => match event {
                status_notifier_watcher::Event::Connected(connection) => {
                    self.connection = Some(connection);
                    Task::none()
                }
                status_notifier_watcher::Event::Registered(name) => {
                    let (state, cmd) = status_menu::State::new(name);
                    if let Some((id, m)) = self
                        .menus
                        .iter_mut()
                        .find(|(_, prev_state)| prev_state.name() == state.name())
                    {
                        *m = state;
                        let id = *id;
                        return cmd.map(move |msg| Msg::StatusMenu((id, msg)));
                    }
                    let id = self.next_menu_id();
                    self.menus.insert(id, state);
                    cmd.map(move |msg| Msg::StatusMenu((id, msg)))
                }
                status_notifier_watcher::Event::Unregistered(name) => {
                    if let Some((id, _)) = self.menus.iter().find(|(_id, menu)| menu.name() == name)
                    {
                        let id = *id;
                        if let Some(mut menu) = self.menus.remove(&id) {
                            self.old_popup = menu.popup;
                            return menu.close().discard();
                        }
                        // if self.open_menu == Some(id) {
                        //     self.open_menu = None;
                        //     if let Some(popup_id) = self.popup {
                        //         return destroy_popup(popup_id);
                        //     }
                        // }
                    }

                    Task::none()
                }
                status_notifier_watcher::Event::Error(err) => {
                    eprintln!("Status notifier error: {}", err);
                    Task::none()
                }
            },
        }
    }

    fn view<'a>(
        &'a self,
        window: window::Id,
        monitor_name: &'a str,
    ) -> iced::Element<'a, Self::Message, iced::Theme, iced::Renderer> {
        container(
            iced::widget::Row::from_iter(self.menus.iter().map(|(id, menu)| {
                menu.view(window, monitor_name)
                    .map(|msg| Msg::StatusMenu((*id, msg)))
            }))
            .align_y(Vertical::Center)
            .height(Length::Fill),
        )
        .padding(2)
        .style(|_| widget::container::Style {
            background: Some(Background::Color(PALETTE.background)),
            border: Border::default().rounded(7),
            ..Default::default()
        })
        .into()
    }

    fn popup_view(
        &self,
        window: window::Id,
    ) -> Option<iced::Element<'_, Self::Message, iced::Theme, iced::Renderer>> {
        if self.old_popup.is_some_and(|id| id == window) {
            Some(text("").into())
        } else {
            self.menus
                .iter()
                .filter_map(|(id, menu)| {
                    menu.popup_view(window)
                        .map(|element| element.map(|msg| Msg::StatusMenu((*id, msg))))
                })
                .next()
        }
    }

    fn subscription(&self) -> iced::Subscription<Self::Message> {
        let mut subscriptions = Vec::new();

        subscriptions.push(status_notifier_watcher::subscription().map(Msg::StatusNotifier));

        for (id, menu) in self.menus.iter() {
            subscriptions.push(menu.subscription().with(*id).map(Msg::StatusMenu));
        }

        iced::Subscription::batch(subscriptions)
    }
}
