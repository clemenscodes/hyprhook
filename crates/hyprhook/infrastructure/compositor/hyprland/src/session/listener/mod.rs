use crate::CompositorError;
use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use futures_lite::StreamExt;
use hyprhook_application::compositor::session::reception::Reception;
use hyprhook_core_window::Window;
use hyprhook_core_window::address::WindowAddress;
use hyprhook_core_window::class::WindowClass;
use hyprhook_core_window::creation::WindowCreation;
use hyprhook_core_window::event::WindowEvent;
use hyprhook_core_window::title::WindowTitle;
use hyprland::event_listener::{Event, EventStream};
use tokio::sync::mpsc::Receiver;
use tokio::sync::oneshot;

pub(super) type ReceptionOutcome = Result<Reception, CompositorError>;

pub(super) type ReceptionSender = oneshot::Sender<ReceptionOutcome>;

pub(super) struct Listener {
    event_stream: EventStream,
    request_receiver: Receiver<ReceptionSender>,
}

impl Layer for Listener {
    type Layer = InfrastructureLayer;
}

impl From<(EventStream, Receiver<ReceptionSender>)> for Listener {
    fn from((event_stream, request_receiver): (EventStream, Receiver<ReceptionSender>)) -> Self {
        Self {
            event_stream,
            request_receiver,
        }
    }
}

impl Listener {
    pub(super) async fn respond_requests(mut self) {
        while let Some(reception_sender) = self.request_receiver.recv().await {
            let reception_outcome = self.try_receive_event().await;
            if reception_sender.send(reception_outcome).is_err() {
                return;
            }
        }
    }

    async fn try_receive_event(&mut self) -> ReceptionOutcome {
        while let Some(event_outcome) = self.event_stream.next().await {
            match event_outcome.map(Self::maybe_window_event) {
                Ok(Some(window_event)) => return Ok(Reception::Event { window_event }),
                Ok(None) => {}
                Err(error) => return Err(CompositorError::from(error)),
            }
        }
        Ok(Reception::SessionEnd)
    }

    fn maybe_window_event(event: Event) -> Option<WindowEvent> {
        match event {
            Event::WindowOpened(window_data) => {
                let window_address = WindowAddress::from(window_data.window_address.to_string());
                let window_class = WindowClass::from(window_data.window_class);
                let window_title = WindowTitle::from(window_data.window_title);
                let window = Window::from((window_class, window_title));
                let window_creation = WindowCreation::from((window_address, window));
                Some(WindowEvent::Creation { window_creation })
            }
            Event::WindowClosed(address) => {
                let window_address = WindowAddress::from(address.to_string());
                Some(WindowEvent::Closure { window_address })
            }
            Event::ActiveWindowChanged(Some(window_data)) => {
                let window_class = WindowClass::from(window_data.class);
                let window_title = WindowTitle::from(window_data.title);
                let window = Window::from((window_class, window_title));
                Some(WindowEvent::Focus { window })
            }
            Event::ActiveWindowChanged(None) => {
                let window = Window::default();
                Some(WindowEvent::Focus { window })
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hyprland::instance::Instance;
    use std::env;
    use tokio::runtime::Builder;
    use tokio::sync::mpsc::channel;

    #[test]
    fn a_listener_ends_without_a_session() {
        let runtime = Builder::new_current_thread().enable_all().build().unwrap();
        let instance = Instance::from_base_socket_path(env::temp_dir()).unwrap();
        let (request_sender, request_receiver) = channel(1);
        let event_stream = EventStream::instance_new(instance);
        let listener = Listener::from((event_stream, request_receiver));
        drop(request_sender);

        runtime.block_on(listener.respond_requests());

        assert_eq!(runtime.metrics().num_alive_tasks(), 0);
    }

    #[test]
    fn a_listener_ends_where_a_request_has_no_receiver() {
        let runtime = Builder::new_current_thread().enable_all().build().unwrap();
        let instance = Instance::from_base_socket_path(env::temp_dir()).unwrap();
        let (request_sender, request_receiver) = channel(1);
        let event_stream = EventStream::instance_new(instance);
        let listener = Listener::from((event_stream, request_receiver));
        let (reception_sender, reception_receiver) = oneshot::channel();
        drop(reception_receiver);
        request_sender.try_send(reception_sender).unwrap();

        runtime.block_on(listener.respond_requests());

        assert!(request_sender.is_closed());
    }
}
