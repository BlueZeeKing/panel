use iced::{
    mouse,
    widget::canvas::{self, Geometry},
    Color, Point, Radius, Rectangle, Renderer, Size, Theme,
};

use crate::DataState;

pub struct HyprlandRenderer<'a> {
    pub state: &'a DataState,
    pub monitor: &'a str,
    pub cache: &'a canvas::Cache,
}

pub const WIDTH: f32 = 10.0;
pub const SPACING: f32 = 10.0;

impl<'a, Message> canvas::Program<Message> for HyprlandRenderer<'a> {
    type State = ();

    fn draw(
        &self,
        _: &Self::State,
        renderer: &Renderer,
        _: &Theme,
        bounds: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<Geometry<Renderer>> {
        vec![self.cache.draw(renderer, bounds.size(), |frame| {
            let mut x = frame.height() / 2.0;
            let y = frame.height() / 2.0;

            let global_min = *self.state.workspaces.keys().min().unwrap();

            let (min, max) = self
                .state
                .monitors
                .get(self.monitor)
                .into_iter()
                .flat_map(|value| value.iter())
                .fold((i32::MAX, i32::MIN), |(min, max), value| {
                    (min.min(*value), max.max(*value))
                });

            let min = if global_min == min { 1 } else { min };

            for workspace in (min..=max)
                .filter(|id| {
                    self.state
                        .workspaces
                        .get(id)
                        .is_none_or(|space| space.monitor == self.monitor)
                })
                .map(|id| {
                    self.state
                        .workspaces
                        .get(&id)
                        .cloned()
                        .unwrap_or(crate::WorkspaceState {
                            current: false,
                            alert: false,
                            number_of_windows: 0,
                            monitor: "".to_string(),
                            name: id.to_string(),
                        })
                })
            {
                if !workspace.current {
                    frame.fill(
                        &canvas::Path::circle(Point::new(x, y), WIDTH / 2.0),
                        if workspace.alert {
                            Color::WHITE
                        } else if workspace.number_of_windows > 0 {
                            Color::from_rgb8(128, 128, 128)
                        } else {
                            Color::from_rgb8(64, 64, 64)
                        },
                    );
                    x += SPACING + WIDTH;
                } else {
                    frame.fill(
                        &canvas::Path::rounded_rectangle(
                            Point::new(x - WIDTH / 2.0, y - WIDTH / 2.0),
                            Size::new(WIDTH * 2.0, WIDTH),
                            Radius::new(WIDTH / 2.0),
                        ),
                        Color::WHITE,
                    );
                    x += SPACING + WIDTH * 2.0;
                }
            }
        })]
    }
}
