//! Generate messages when content pops in and out of view.
use iced::core::layout;
use iced::core::mouse;
use iced::core::overlay;
use iced::core::renderer;
use iced::core::time::{Duration, Instant};
use iced::core::widget;
use iced::core::widget::tree::{self, Tree};
use iced::core::window;
use iced::core::{
    self, Clipboard, Element, Event, Layout, Length, Pixels, Rectangle, Shell, Size, Vector, Widget,
};
use iced::Limits;
use iced::Point;

/// A widget that can generate messages when its content pops in and out of view.
///
/// It can even notify you with anticipation at a given distance!
#[allow(missing_debug_implementations)]
pub struct Sensor<'a, Func, Key, Message, Theme = iced::Theme, Renderer = iced::Renderer> {
    content: Element<'a, Message, Theme, Renderer>,
    key: Key,
    apply_height_limit: bool,
    apply_width_limit: bool,
    on_bounds: Option<Func>,
}

impl<'a, Func, Message, Theme, Renderer> Sensor<'a, Func, (), Message, Theme, Renderer>
where
    Message: Clone,
    Renderer: core::Renderer,
{
    /// Creates a new [`Sensor`] widget with the given content.
    pub fn new(content: impl Into<Element<'a, Message, Theme, Renderer>>) -> Self {
        Self {
            content: content.into(),
            key: (),
            apply_height_limit: true,
            apply_width_limit: true,
            on_bounds: None,
        }
    }
}

impl<'a, Func, Key, Message, Theme, Renderer> Sensor<'a, Func, Key, Message, Theme, Renderer>
where
    Message: Clone,
    Key: self::Key,
    Renderer: core::Renderer,
    Func: Fn(Rectangle) -> Message + 'a,
{
    /// Sets the message to be produced when the widget bounds are determined
    ///
    /// The closure will receive the [`Rectangle`] of the content in that moment.
    pub fn on_bounds(mut self, on_bounds: Func) -> Self {
        self.on_bounds = Some(on_bounds);
        self
    }

    pub fn apply_width_limit(mut self, apply_width_limit: bool) -> Self {
        self.apply_width_limit = apply_width_limit;
        self
    }

    pub fn apply_height_limit(mut self, apply_height_limit: bool) -> Self {
        self.apply_height_limit = apply_height_limit;
        self
    }

    /// Sets the key of the [`Sensor`] widget, for continuity.
    ///
    /// If the key changes, the [`Sensor`] widget will trigger again.
    pub fn key<K>(self, key: K) -> Sensor<'a, Func, impl self::Key, Message, Theme, Renderer>
    where
        K: Clone + PartialEq + 'static,
    {
        Sensor {
            content: self.content,
            key: OwnedKey(key),
            on_bounds: self.on_bounds,
            apply_width_limit: self.apply_width_limit,
            apply_height_limit: self.apply_height_limit,
        }
    }

    /// Sets the key of the [`Sensor`], for continuity; using a reference.
    ///
    /// If the key changes, the [`Sensor`] will trigger again.
    pub fn key_ref<K>(self, key: &'a K) -> Sensor<'a, Func, &'a K, Message, Theme, Renderer>
    where
        K: ToOwned + PartialEq<K::Owned> + ?Sized,
        K::Owned: 'static,
    {
        Sensor {
            content: self.content,
            key,
            on_bounds: self.on_bounds,
            apply_width_limit: self.apply_width_limit,
            apply_height_limit: self.apply_height_limit,
        }
    }
}

#[derive(Debug, Clone)]
struct State<Key> {
    has_notified: bool,
    last_bounds: Option<Rectangle>,
    last_key: Key,
}

impl<'a, Func, Key, Message, Theme, Renderer> Widget<Message, Theme, Renderer>
    for Sensor<'a, Func, Key, Message, Theme, Renderer>
where
    Key: self::Key,
    Message: Clone,
    Renderer: core::Renderer,
    Func: Fn(Rectangle) -> Message + 'a,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<Key::Owned>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            has_notified: false,
            last_bounds: None,
            last_key: self.key.to_owned(),
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&mut self, tree: &mut Tree) {
        tree.diff_children(&mut [&mut self.content]);
    }

    fn on_event(
        &mut self,
        tree: &mut Tree,
        event: Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) -> iced::event::Status {
        if let Event::Window(window::Event::RedrawRequested(_)) = &event {
            let state = tree.state.downcast_mut::<State<Key::Owned>>();

            let should_notify = !state.has_notified
                || !self.key.eq(&state.last_key)
                || state
                    .last_bounds
                    .is_none_or(|bounds| bounds != layout.bounds());

            if let Some(on_bounds) = &self.on_bounds
                && should_notify
            {
                shell.publish(on_bounds(layout.bounds()));
                layout.bounds();
            }

            state.has_notified = true;
            state.last_key = self.key.to_owned();
            state.last_bounds = Some(layout.bounds());
        }

        self.content.as_widget_mut().on_event(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        )
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(
        &self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let limits = Limits::new(
            limits.min(),
            Size::new(
                if self.apply_width_limit {
                    limits.max().width
                } else {
                    f32::INFINITY
                },
                if self.apply_height_limit {
                    limits.max().height
                } else {
                    f32::INFINITY
                },
            ),
        );

        self.content
            .as_widget()
            .layout(&mut tree.children[0], renderer, &limits)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: layout::Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn operate(
        &self,
        tree: &mut Tree,
        layout: core::Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        self.content
            .as_widget()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: core::Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn overlay<'b>(
        &'b mut self,
        state: &'b mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        self.content
            .as_widget_mut()
            .overlay(&mut state.children[0], layout, renderer, translation)
    }
}

impl<'a, Func, Key, Message, Theme, Renderer> From<Sensor<'a, Func, Key, Message, Theme, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: Clone + 'a,
    Key: self::Key + 'a,
    Renderer: core::Renderer + 'a,
    Theme: 'a,
    Func: Fn(Rectangle) -> Message + 'a,
{
    fn from(value: Sensor<'a, Func, Key, Message, Theme, Renderer>) -> Self {
        Element::new(value)
    }
}

/// The key of a widget.
///
/// You should generally not need to care about this trait.
pub trait Key {
    /// The owned version of the key.
    type Owned: 'static;

    /// Returns the owned version of the key.
    fn to_owned(&self) -> Self::Owned;

    /// Compares the key with the given owned version.
    fn eq(&self, other: &Self::Owned) -> bool;
}

impl<T> Key for &T
where
    T: ToOwned + PartialEq<T::Owned> + ?Sized,
    T::Owned: 'static,
{
    type Owned = T::Owned;

    fn to_owned(&self) -> <Self as Key>::Owned {
        ToOwned::to_owned(*self)
    }

    fn eq(&self, other: &Self::Owned) -> bool {
        *self == other
    }
}

struct OwnedKey<T>(T);

impl<T> Key for OwnedKey<T>
where
    T: PartialEq + Clone + 'static,
{
    type Owned = T;

    fn to_owned(&self) -> Self::Owned {
        self.0.clone()
    }

    fn eq(&self, other: &Self::Owned) -> bool {
        &self.0 == other
    }
}

impl<T> PartialEq<T> for OwnedKey<T>
where
    T: PartialEq,
{
    fn eq(&self, other: &T) -> bool {
        &self.0 == other
    }
}

impl Key for () {
    type Owned = ();

    fn to_owned(&self) -> Self::Owned {}

    fn eq(&self, _other: &Self::Owned) -> bool {
        true
    }
}
