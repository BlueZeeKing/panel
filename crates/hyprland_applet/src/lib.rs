use std::collections::HashMap;

use applet::{Applet, PALETTE};
use futures_lite::StreamExt;
use hyprland::{
    event_listener::Event,
    shared::{Address, HyprData, WorkspaceId},
};
use iced::{
    widget::{self, canvas, container, Canvas},
    Border, Element, Subscription, Task,
};

use render::{HyprlandRenderer, SPACING, WIDTH};

pub mod render;
mod stream;

#[derive(Debug, Clone)]
pub enum Message {
    HyprlandEvent(Event),
    HyprlandState(DataState),
    Error,
}

#[derive(Default, Debug)]
pub struct Hyprland {
    data: DataState,
    cache: canvas::Cache,
}

#[derive(Debug, Default, Clone)]
pub struct DataState {
    workspaces: HashMap<WorkspaceId, WorkspaceState>,
    monitors: HashMap<String, Vec<WorkspaceId>>,
    windows: HashMap<Address, WorkspaceId>,
}

#[derive(Debug, Default, Clone)]
struct WorkspaceState {
    current: bool,
    alert: bool,
    number_of_windows: u16,
    monitor: String,
    name: String,
}

impl DataState {
    async fn new() -> hyprland::Result<Self> {
        let workspaces = hyprland::data::Workspaces::get_async().await?;
        let monitors = hyprland::data::Monitors::get_async().await?;
        let windows = hyprland::data::Clients::get_async().await?;

        Ok(Self {
            workspaces: workspaces
                .iter()
                .map(|workspace| {
                    (
                        workspace.id,
                        WorkspaceState {
                            current: monitors
                                .iter()
                                .any(|monitor| monitor.active_workspace.id == workspace.id),
                            alert: false,
                            number_of_windows: workspace.windows,
                            monitor: workspace.monitor.clone(),
                            name: workspace.name.clone(),
                        },
                    )
                })
                .collect(),
            monitors: monitors
                .iter()
                .map(|monitor| {
                    let mut local_workspaces = workspaces
                        .iter()
                        .filter(|workspace| workspace.monitor == monitor.name)
                        .map(|workspace| workspace.id)
                        .collect::<Vec<_>>();
                    local_workspaces.sort();
                    (monitor.name.clone(), local_workspaces)
                })
                .collect(),
            windows: windows
                .iter()
                .map(|window| (window.address.clone(), window.workspace.id))
                .collect(),
        })
    }

    async fn initial() -> Message {
        match Self::new().await {
            Ok(state) => Message::HyprlandState(state),
            Err(_) => Message::Error,
        }
    }

    fn update_from_event(&mut self, event: Event) {
        match event {
            Event::WorkspaceChanged(data) => {
                if let Some(workspace) = self.workspaces.get_mut(&data.id) {
                    if let Some(monitor) = self.monitors.get_mut(&workspace.monitor) {
                        monitor.iter().for_each(|id| {
                            if let Some(workspace) = self.workspaces.get_mut(id) {
                                workspace.current = *id == data.id;
                                workspace.alert = workspace.alert && !workspace.current;
                            }
                        });
                    }
                }
            }
            Event::WorkspaceDeleted(data) => {
                if let Some(monitor) = self
                    .workspaces
                    .remove(&data.id)
                    .and_then(|workspace| self.monitors.get_mut(&workspace.monitor))
                {
                    monitor.retain(|workspace| *workspace != data.id);
                }
            }
            Event::WorkspaceRenamed(data) => {
                if let Some(workspace) = self.workspaces.get_mut(&data.id) {
                    workspace.name = data.name;
                }
            }
            // Event::WorkspaceAdded(data) => {
            //     self.workspaces.insert(
            //         data.id,
            //         WorkspaceState {
            //             current: false,
            //             alert: false,
            //             number_of_windows: 0,
            //             monitor: self.current_monitor.clone(),
            //             name: match data.name {
            //                 WorkspaceType::Regular(name) => name,
            //                 WorkspaceType::Special(Some(name)) => name,
            //                 _ => "special".to_string(), // TODO: does this work?
            //             },
            //         },
            //     );
            //
            //     if let Some(monitor) = self.monitors.get_mut(&self.current_monitor) {
            //         monitor.push(data.id);
            //         monitor.sort();
            //     }
            // }
            Event::WorkspaceMoved(data) => {
                if let Some(monitor) = self
                    .workspaces
                    .get_mut(&data.id)
                    .map(|value| {
                        value.monitor = data.monitor.clone();
                        value
                    })
                    .and_then(|workspace| self.monitors.get_mut(&workspace.monitor))
                {
                    monitor.retain(|workspace| *workspace != data.id);
                }

                if let Some(monitor) = self.monitors.get_mut(&data.monitor) {
                    monitor.push(data.id);
                    monitor.sort();
                }
            }
            Event::MonitorAdded(data) => {
                self.monitors.insert(data.name, vec![]);
            }
            Event::MonitorRemoved(data) => {
                self.monitors.remove(&data);
            }
            // Event::WindowOpened(data) => {
            //     if let Some((id, workspace)) = self.workspaces.iter_mut().find(|(_, workspace)| {
            //         workspace.monitor == self.current_monitor && workspace.current
            //     }) {
            //         self.windows.insert(data.window_address, *id);
            //         workspace.number_of_windows += 1;
            //     }
            // }
            Event::WindowClosed(data) => {
                if let Some(workspace) = self
                    .windows
                    .remove(&data)
                    .and_then(|id| self.workspaces.get_mut(&id))
                {
                    workspace.number_of_windows -= 1;
                }
            }
            Event::WindowMoved(data) => {
                if let Some(workspace) = self
                    .windows
                    .insert(data.window_address, data.workspace_id)
                    .and_then(|id| self.workspaces.get_mut(&id))
                {
                    workspace.number_of_windows -= 1;
                }

                if let Some(workspace) = self.workspaces.get_mut(&data.workspace_id) {
                    workspace.number_of_windows += 1;
                }
            }
            Event::UrgentStateChanged(data) => {
                if let Some(workspace) = self
                    .windows
                    .get(&data)
                    .and_then(|id| self.workspaces.get_mut(id))
                {
                    workspace.alert = true;
                }
            }
            _ => {}
        }
    }
}

impl Applet for Hyprland {
    type Message = Message;

    fn update(&mut self, msg: Message) -> Task<Message> {
        match msg {
            Message::HyprlandEvent(event) => {
                self.cache.clear();
                self.data.update_from_event(event);
            }
            Message::HyprlandState(hyprland_state) => {
                self.cache.clear();
                self.data = hyprland_state;
            }
            Message::Error => {}
        }

        Task::none()
    }

    fn view<'a>(
        &'a self,
        window: iced::window::Id,
        monitor_name: &'a str,
    ) -> Element<'a, Self::Message, iced::Theme, iced::Renderer> {
        let global_min = *self.data.workspaces.keys().min().unwrap();

        let (min, max) = self
            .data
            .monitors
            .get(monitor_name)
            .into_iter()
            .flat_map(|value| value.iter())
            .fold((i32::MAX, i32::MIN), |(min, max), value| {
                (min.min(*value), max.max(*value))
            });

        let min = if global_min == min { 1 } else { min };

        let num_workspaces = (min..=max)
            .filter(|id| {
                self.data
                    .workspaces
                    .get(id)
                    .is_none_or(|space| space.monitor == monitor_name)
            })
            .count() as f32;

        container(
            Canvas::new(HyprlandRenderer {
                cache: &self.cache,
                state: &self.data,
                monitor: monitor_name,
            })
            .width(SPACING * (num_workspaces + 1.0) + WIDTH * (num_workspaces + 1.0)),
        )
        .style(|_| widget::container::Style {
            background: Some(iced::Background::Color(PALETTE.background)),
            border: Border::default().rounded(7),
            ..Default::default()
        })
        .into()
    }

    fn subscription(&self) -> Subscription<Message> {
        Subscription::run(|| {
            futures_lite::stream::once_future(DataState::initial()).chain(
                stream::RestartingEventStream::default()
                    .then(|event| async move {
                        if should_refetch(&event) {
                            Some(Message::HyprlandState(DataState::new().await.ok()?))
                        } else if should_pass_event(&event) {
                            Some(Message::HyprlandEvent(event))
                        } else {
                            None
                        }
                    })
                    .filter_map(|value| value),
            )
        })
    }

    fn new() -> (Self, Task<Self::Message>) {
        (Default::default(), Task::none())
    }

    fn popup_view(
        &self,
        _: iced::window::Id,
    ) -> Option<Element<'_, Self::Message, iced::Theme, iced::Renderer>> {
        None
    }
}

fn should_pass_event(event: &Event) -> bool {
    matches!(
        event,
        Event::WorkspaceChanged(_)
            | Event::WorkspaceDeleted(_)
            | Event::WorkspaceRenamed(_)
            | Event::WorkspaceAdded(_)
            | Event::WorkspaceMoved(_)
            | Event::MonitorRemoved(_)
            | Event::WindowOpened(_)
            | Event::WindowClosed(_)
            | Event::WindowMoved(_)
            | Event::UrgentStateChanged(_)
    )
}

fn should_refetch(event: &Event) -> bool {
    matches!(
        event,
        Event::WindowOpened(_) | Event::WorkspaceAdded(_) | Event::MonitorAdded(_)
    )
}
