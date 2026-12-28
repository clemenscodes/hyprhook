use crate::CompositorError;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use futures_lite::StreamExt;
use hyprhook_application::compositor::session::reception::Reception;
use hyprhook_application::record::window::WindowRecord;
use hyprhook_application::record::window::creation::CreationRecord;
use hyprhook_application::record::window::event::EventRecord;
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
            match event_outcome.map(Self::maybe_event_record) {
                Ok(Some(event_record)) => return Ok(Reception::Event { event_record }),
                Ok(None) => {}
                Err(error) => return Err(CompositorError::from(error)),
            }
        }
        Ok(Reception::SessionEnd)
    }

    fn maybe_event_record(event: Event) -> Option<EventRecord> {
        match event {
            Event::WindowOpened(window_data) => {
                let address_text = window_data.window_address.to_string();
                let window_texts = (window_data.window_class, window_data.window_title);
                let window_record = WindowRecord::from(window_texts);
                let creation_record = CreationRecord::from((address_text, window_record));
                Some(EventRecord::Creation { creation_record })
            }
            Event::WindowClosed(address) => {
                let address_text = address.to_string();
                Some(EventRecord::Closure { address_text })
            }
            Event::ActiveWindowChanged(Some(window_data)) => {
                let window_record = WindowRecord::from((window_data.class, window_data.title));
                Some(EventRecord::Focus { window_record })
            }
            Event::ActiveWindowChanged(None) => {
                let window_record = WindowRecord::default();
                Some(EventRecord::Focus { window_record })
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
