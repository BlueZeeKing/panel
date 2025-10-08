use std::fmt::Debug;

use iced::{color, theme::Palette, widget::Row, window::Id, Element, Subscription, Task};
use tokio::sync::OnceCell;
use zbus::Connection;

pub use theme::MaterialTheme;

pub const PALETTE: Palette = Palette {
    background: color!(0x111318),
    text: color!(0xe2e2e9),
    primary: color!(0xaac7ff),
    success: color!(0xdcbce0),
    danger: color!(0xffb4ab),
};

pub trait Applet: Sized {
    type Message: Send + Debug + 'static;

    fn new() -> (Self, Task<Self::Message>);

    fn update(&mut self, message: Self::Message) -> Task<Self::Message>;

    fn view<'a>(
        &'a self,
        window: Id,
        monitor_name: &'a str,
    ) -> Element<'a, Self::Message, iced::Theme, iced::Renderer>;

    fn popup_view(
        &self,
        window: Id,
    ) -> Option<Element<'_, Self::Message, iced::Theme, iced::Renderer>>;

    fn subscription(&self) -> Subscription<Self::Message>;
}

macro_rules! applet_group {
    ($message_all:ident, $($message:ident; $applet:ident; $idx:tt),+) => {
        #[derive(Debug)]
        pub enum $message_all<$($message: Debug),+> {
            $($message($message),)+
        }

        impl<$($applet: Applet),+> Applet for ($($applet,)+) {
            type Message = $message_all<$($applet::Message),+>;

            fn new() -> (Self, Task<Self::Message>) {

                $(#[allow(non_snake_case)] let ($applet, $message) = $applet::new();)+

                (
                    ($($applet,)+),
                    Task::batch([
                        $($message.map($message_all::$message),)+
                    ]),
                )
            }

            fn update(&mut self, message: Self::Message) -> Task<Self::Message> {
                match message {
                    $($message_all::$message(msg) => self.$idx.update(msg).map($message_all::$message),)+
                }
            }

            fn view<'a>(
                &'a self,
                window: Id,
                monitor_name: &'a str,
            ) -> Element<'a, Self::Message, iced::Theme, iced::Renderer> {
                Row::from_iter([
                    $(self.$idx.view(window, monitor_name).map($message_all::$message),)+
                ])
                .spacing(4)
                .into()
            }

            fn popup_view(
                &self,
                window: Id,
            ) -> Option<Element<'_, Self::Message, iced::Theme, iced::Renderer>> {
                $(if let Some(view) = self.$idx.popup_view(window) {
                    return Some(view.map($message_all::$message));
                })+

                None
            }

            fn subscription(&self) -> Subscription<Self::Message> {
                Subscription::batch([
                    $(self.$idx.subscription().map($message_all::$message),)+
                ])
            }
        }
    };
}

applet_group!(Message1, M0; T0; 0);
applet_group!(Message2, M0; T0; 0, M1; T1; 1);
applet_group!(Message3, M0; T0; 0, M1; T1; 1, M2; T2; 2);
applet_group!(Message4, M0; T0; 0, M1; T1; 1, M2; T2; 2, M3; T3; 3);
applet_group!(Message5, M0; T0; 0, M1; T1; 1, M2; T2; 2, M3; T3; 3, M4; T4; 4);
applet_group!(Message6, M0; T0; 0, M1; T1; 1, M2; T2; 2, M3; T3; 3, M4; T4; 4, M5; T5; 5);
applet_group!(Message7, M0; T0; 0, M1; T1; 1, M2; T2; 2, M3; T3; 3, M4; T4; 4, M5; T5; 5, M6; T6; 6);
applet_group!(Message8, M0; T0; 0, M1; T1; 1, M2; T2; 2, M3; T3; 3, M4; T4; 4, M5; T5; 5, M6; T6; 6, M7; T7; 7);
applet_group!(Message9, M0; T0; 0, M1; T1; 1, M2; T2; 2, M3; T3; 3, M4; T4; 4, M5; T5; 5, M6; T6; 6, M7; T7; 7, M8; T8; 8);
applet_group!(Message10, M0; T0; 0, M1; T1; 1, M2; T2; 2, M3; T3; 3, M4; T4; 4, M5; T5; 5, M6; T6; 6, M7; T7; 7, M8; T8; 8, M9; T9; 9);

impl Applet for () {
    type Message = ();

    fn new() -> (Self, Task<Self::Message>) {
        ((), Task::none())
    }

    fn update(&mut self, _: Self::Message) -> Task<Self::Message> {
        Task::none()
    }

    fn view<'a>(
        &'a self,
        _: Id,
        _: &'a str,
    ) -> Element<'a, Self::Message, iced::Theme, iced::Renderer> {
        Row::from_iter([]).spacing(4).into()
    }

    fn popup_view(&self, _: Id) -> Option<Element<'_, Self::Message, iced::Theme, iced::Renderer>> {
        None
    }

    fn subscription(&self) -> Subscription<Self::Message> {
        Subscription::none()
    }
}

pub async fn get_system_connection() -> &'static Connection {
    static SYSTEM: OnceCell<Connection> = OnceCell::const_new();

    SYSTEM
        .get_or_init(|| async {
            Connection::system()
                .await
                .expect("Failed to connect to system dbus")
        })
        .await
}

#[macro_export]
macro_rules! icon {
    ($name:literal) => {
        include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../icons/",
            $name,
            ".svg"
        ))
    };
}
