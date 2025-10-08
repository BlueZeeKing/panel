use std::{
    pin::Pin,
    task::{Context, Poll},
};

use futures_lite::{Stream, StreamExt};
use hyprland::event_listener::{Event, EventStream};

pub struct RestartingEventStream(EventStream);

impl Default for RestartingEventStream {
    fn default() -> Self {
        Self(EventStream::new())
    }
}

impl RestartingEventStream {
    fn new() -> Self {
        Self::default()
    }
}

impl Stream for RestartingEventStream {
    type Item = Event;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        match self.as_mut().0.poll_next(cx) {
            Poll::Ready(None) | Poll::Ready(Some(Err(_))) => {
                self.as_mut().0 = EventStream::new();
                self.poll_next(cx)
            }
            Poll::Pending => Poll::Pending,
            Poll::Ready(Some(Ok(val))) => Poll::Ready(Some(val)),
        }
    }
}
