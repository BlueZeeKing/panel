use std::collections::HashMap;

use applet::{Applet, PALETTE};
use iced::{
    alignment::Horizontal,
    core::Event,
    event::{
        wayland::{self, OutputEvent},
        PlatformSpecific,
    },
    runtime::platform_specific::wayland::layer_surface::{
        IcedMargin, IcedOutput, SctkLayerSurfaceSettings,
    },
    theme::Palette,
    widget::{container, Row},
    window::Id,
    Color, Length, Limits, Subscription, Task,
};
use iced_winit::{
    commands::subsurface::{Anchor, KeyboardInteractivity, Layer},
    graphics, Program,
};
use tracing_subscriber::{fmt, EnvFilter};
use wayland_client::protocol::wl_output::WlOutput;

type Left = (power_applet::Power, hyprland_applet::Hyprland);
type Center = time_applet::Time;
type Right = (
    tray_applet::App,
    inhibit_applet::Inhibit,
    volume_applet::Volume,
    battery_applet::Battery,
);

struct State {
    bars: HashMap<Id, String>,
    left: Left,
    center: Center,
    right: Right,
}

#[derive(Debug)]
enum Message {
    Left(<Left as Applet>::Message),
    Right(<Right as Applet>::Message),
    Center(<Center as Applet>::Message),
    WaylandOutput(OutputEvent, WlOutput),
}

impl Program for State {
    type Message = Message;
    type Theme = iced::Theme;
    type Executor = iced::executor::Default;
    type Renderer = iced::Renderer;
    type Flags = ();

    fn new(flags: Self::Flags) -> (Self, iced::Task<Self::Message>) {
        let (left, left_task) = Left::new();
        let (right, right_task) = Right::new();
        let (center, center_task) = Center::new();
        (
            Self {
                left,
                center,
                right,
                bars: Default::default(),
            },
            Task::batch([
                left_task.map(Message::Left),
                right_task.map(Message::Right),
                center_task.map(Message::Center),
            ]),
        )
    }

    fn title(&self, _: Id) -> String {
        "blueish".to_string()
    }

    fn update(&mut self, message: Self::Message) -> iced::Task<Self::Message> {
        match message {
            Message::WaylandOutput(output_event, wl_output) => {
                if let OutputEvent::Created(data) = output_event {
                    let id = Id::unique();
                    if let Some(name) = data.and_then(|data| data.name) {
                        self.bars.insert(id, name);
                    }
                    iced_winit::commands::layer_surface::get_layer_surface(
                        SctkLayerSurfaceSettings {
                            id,
                            layer: Layer::Top,
                            keyboard_interactivity: KeyboardInteractivity::OnDemand,
                            input_zone: None,
                            anchor: Anchor::TOP | Anchor::LEFT | Anchor::RIGHT,
                            output: IcedOutput::Output(wl_output),
                            namespace: "blueish".to_string(),
                            margin: IcedMargin::default(),
                            size: Some((None, Some(40))),
                            exclusive_zone: 40,
                            size_limits: Limits::NONE,
                        },
                    )
                } else {
                    Task::none()
                }
            }
            Message::Left(msg) => self.left.update(msg).map(Message::Left),
            Message::Right(msg) => self.right.update(msg).map(Message::Right),
            Message::Center(msg) => self.center.update(msg).map(Message::Center),
        }
    }

    fn view(
        &self,
        window: Id,
    ) -> iced::core::Element<'_, Self::Message, Self::Theme, Self::Renderer> {
        if let Some(view) = self.left.popup_view(window) {
            view.map(Message::Left)
        } else if let Some(view) = self.center.popup_view(window) {
            view.map(Message::Center)
        } else if let Some(view) = self.right.popup_view(window) {
            view.map(Message::Right)
        } else if let Some(monitor) = self.bars.get(&window) {
            Row::from_iter([
                container(self.left.view(window, monitor).map(Message::Left))
                    .width(Length::Fill)
                    .align_x(Horizontal::Left)
                    .into(),
                container(self.center.view(window, monitor).map(Message::Center)).into(),
                container(self.right.view(window, monitor).map(Message::Right))
                    .width(Length::Fill)
                    .align_x(Horizontal::Right)
                    .into(),
            ])
            .padding(4)
            .spacing(4)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
        } else {
            unreachable!()
        }
    }

    fn theme(&self, _: Id) -> Self::Theme {
        iced::Theme::custom("Custom".to_string(), PALETTE)
    }

    fn subscription(&self) -> Subscription<Self::Message> {
        Subscription::batch([
            iced::event::listen_with(|event, _, _| {
                if let Event::PlatformSpecific(PlatformSpecific::Wayland(wayland::Event::Output(
                    event,
                    output,
                ))) = event
                {
                    Some(Message::WaylandOutput(event, output))
                } else {
                    None
                }
            }),
            self.left.subscription().map(Message::Left),
            self.right.subscription().map(Message::Right),
            self.center.subscription().map(Message::Center),
        ])
    }
}

fn main() -> Result<(), iced_winit::Error> {
    fmt().with_env_filter(EnvFilter::from_default_env()).init();

    iced_winit::program::run::<
        State,
        <iced::Renderer as iced_winit::graphics::compositor::Default>::Compositor,
    >(
        Default::default(),
        graphics::Settings {
            antialiasing: Some(graphics::Antialiasing::MSAAx8),
            ..Default::default()
        },
        Default::default(),
        (),
    )
}
