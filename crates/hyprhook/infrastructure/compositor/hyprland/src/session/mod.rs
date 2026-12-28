mod listener;

use crate::CompositorError;
use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use hyprhook_application::compositor::session::Session as SessionPort;
use hyprhook_application::compositor::session::reception::Reception;
use hyprhook_application::record::window::WindowRecord;
use hyprhook_application::record::window::creation::CreationRecord;
use hyprhook_application::record::window::open_windows::OpenWindowRecords;
use hyprland::data::{Client, Clients};
use hyprland::event_listener::EventStream;
use hyprland::instance::Instance;
use hyprland::shared::{HyprData, HyprDataActiveOptional};
use listener::{Listener, ReceptionSender};
use tokio::runtime::Handle;
use tokio::sync::mpsc::{Sender, channel};
use tokio::sync::oneshot;

#[derive(Clone, Debug)]
pub struct Session {
    instance: Instance,
    request_sender: Sender<ReceptionSender>,
}

impl Layer for Session {
    type Layer = InfrastructureLayer;
}

impl Adapter for Session {}

impl Port for Session {}

impl DrivenPort for Session {}

impl Session {
    const REQUEST_CAPACITY: usize = 1;

    fn compose_window_record(client: Client) -> WindowRecord {
        WindowRecord::from((client.class, client.title))
    }

    fn compose_creation_record(client: Client) -> CreationRecord {
        let address_text = client.address.to_string();
        let window_record = Self::compose_window_record(client);
        CreationRecord::from((address_text, window_record))
    }
}

impl From<(&Handle, Instance)> for Session {
    fn from((runtime_handle, instance): (&Handle, Instance)) -> Self {
        let (request_sender, request_receiver) = channel(Self::REQUEST_CAPACITY);
        let event_stream = EventStream::instance_new(instance.clone());
        let listener = Listener::from((event_stream, request_receiver));
        runtime_handle.spawn(listener.respond_requests());
        Self {
            instance,
            request_sender,
        }
    }
}

impl SessionPort for Session {
    type SessionError = CompositorError;

    async fn try_read_open_windows(&self) -> Result<OpenWindowRecords, Self::SessionError> {
        let client_outcome = Clients::instance_get_async(&self.instance).await;
        client_outcome
            .map(|clients| {
                clients
                    .into_iter()
                    .map(Self::compose_creation_record)
                    .collect()
            })
            .map_err(CompositorError::from)
    }

    async fn try_read_focused_window(&self) -> Result<WindowRecord, Self::SessionError> {
        let client_outcome = Client::instance_get_active_async(&self.instance).await;
        client_outcome
            .map(|maybe_window_data| {
                maybe_window_data
                    .map(Self::compose_window_record)
                    .unwrap_or_default()
            })
            .map_err(CompositorError::from)
    }

    async fn try_receive_event(&self) -> Result<Reception, Self::SessionError> {
        let (reception_sender, reception_receiver) = oneshot::channel();
        let request_outcome = self.request_sender.send(reception_sender).await;
        match request_outcome {
            Ok(()) => reception_receiver
                .await
                .unwrap_or(Err(CompositorError::ListenerClosure)),
            Err(_) => Err(CompositorError::ListenerClosure),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;
    use tokio::runtime::Builder;

    #[test]
    fn a_session_whose_listener_ended_is_an_error() {
        let runtime = Builder::new_current_thread().build().unwrap();
        let instance = Instance::from_base_socket_path(env::temp_dir()).unwrap();
        let (request_sender, request_receiver) = channel(Session::REQUEST_CAPACITY);
        drop(request_receiver);
        let session = Session {
            instance,
            request_sender,
        };

        let error = runtime.block_on(session.try_receive_event()).unwrap_err();

        let expectation = "the listener for the events of Hyprland ended";
        assert_eq!(error.to_string(), expectation);
    }
}
