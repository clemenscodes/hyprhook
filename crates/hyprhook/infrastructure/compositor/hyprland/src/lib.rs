pub mod instance_location;
pub mod session;

mod error;

pub use error::CompositorError;

use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use hyprhook_application::compositor::Compositor as CompositorPort;
use instance_location::InstanceLocation;
use session::Session;
use tokio::runtime::Handle;

#[derive(Clone, Debug)]
pub struct Compositor {
    runtime_handle: Handle,
    instance_location: InstanceLocation,
}

impl Layer for Compositor {
    type Layer = InfrastructureLayer;
}

impl Adapter for Compositor {}

impl Port for Compositor {}

impl DrivenPort for Compositor {}

impl From<(&Handle, InstanceLocation)> for Compositor {
    fn from((runtime_handle, instance_location): (&Handle, InstanceLocation)) -> Self {
        Self {
            runtime_handle: runtime_handle.clone(),
            instance_location,
        }
    }
}

impl CompositorPort for Compositor {
    type CompositorError = CompositorError;
    type Session = Session;

    fn try_open_session(&self) -> Result<Self::Session, Self::CompositorError> {
        self.instance_location
            .try_open_instance()
            .map(|instance| Session::from((&self.runtime_handle, instance)))
            .map_err(CompositorError::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hyprhook_application::compositor::session::Session as SessionPort;
    use hyprhook_application::compositor::session::reception::Reception;
    use hyprhook_application::record::window::WindowRecord;
    use hyprhook_application::record::window::creation::CreationRecord;
    use hyprhook_application::record::window::event::EventRecord;
    use hyprhook_application::record::window::open_windows::OpenWindowRecords;
    use hyprhook_application::record::window::tests::fixture::window_record_factory;
    use tokio::runtime::{Builder, Runtime};

    mod fixture {
        use super::*;
        use std::fs;
        use std::io::{Read, Write};
        use std::os::unix::net::UnixListener;
        use std::path::PathBuf;
        use std::process;
        use std::thread;

        pub(super) struct Instance {
            pub(super) path: PathBuf,
        }

        impl Instance {
            pub(super) fn request_listener(&self, texts: Vec<String>) {
                let listener = UnixListener::bind(self.path.join(".socket.sock")).unwrap();
                thread::spawn(move || {
                    for text in texts {
                        let (mut stream, _) = listener.accept().unwrap();
                        let mut request = [0; 64];
                        let request_count = stream.read(&mut request).unwrap();
                        assert_ne!(request_count, 0);
                        stream.write_all(text.as_bytes()).unwrap();
                    }
                });
            }

            pub(super) fn event_listener(&self, text: &'static str) {
                let listener = UnixListener::bind(self.path.join(".socket2.sock")).unwrap();
                thread::spawn(move || {
                    let (mut stream, _) = listener.accept().unwrap();
                    stream.write_all(text.as_bytes()).unwrap();
                });
            }
        }

        impl Drop for Instance {
            fn drop(&mut self) {
                fs::remove_dir_all(&self.path).unwrap();
            }
        }

        pub(super) fn instance_factory(name: &str) -> Instance {
            let process_identifier = process::id();
            let directory_name = format!("hyprhook-{process_identifier}-{name}");
            let path = std::env::temp_dir().join(directory_name);
            fs::create_dir(&path).unwrap();
            Instance { path }
        }

        pub(super) fn session_factory(runtime: &Runtime, instance: &Instance) -> Session {
            let path = instance.path.clone();
            let instance_location = InstanceLocation::Directory { path };
            Compositor::from((runtime.handle(), instance_location))
                .try_open_session()
                .unwrap()
        }

        pub(super) fn runtime_factory() -> Runtime {
            Builder::new_current_thread().enable_all().build().unwrap()
        }

        pub(super) fn window_text(address: &str, class: &str, title: &str) -> String {
            format!(
                r#"{{"address":"{address}","at":[0,0],"size":[1,1],"workspace":{{"id":1,"name":"1"}},"floating":false,"fullscreen":0,"fullscreenClient":0,"monitor":0,"initialClass":"","class":"{class}","initialTitle":"","title":"{title}","pid":1,"xwayland":false,"pinned":false,"grouped":[],"mapped":true,"swallowing":"0x0","focusHistoryID":0}}"#
            )
        }
    }

    #[test]
    fn a_session_reads_the_open_windows_and_the_focused_window() {
        let runtime = fixture::runtime_factory();
        let instance = fixture::instance_factory("windows");
        let window_text = fixture::window_text("0x1", "kitty", "~/");
        instance.request_listener(vec![format!("[{window_text}]"), window_text]);
        let session = fixture::session_factory(&runtime, &instance);

        let open_windows = runtime.block_on(session.try_read_open_windows()).unwrap();
        let focused_window = runtime.block_on(session.try_read_focused_window()).unwrap();

        let window_record = window_record_factory("kitty", "~/");
        let creation_record = CreationRecord::from((String::from("0x1"), window_record.clone()));
        assert_eq!(
            open_windows,
            OpenWindowRecords::from_iter([creation_record])
        );
        assert_eq!(focused_window, window_record);
    }

    #[test]
    fn without_a_focused_window_the_focused_window_is_empty() {
        let runtime = fixture::runtime_factory();
        let instance = fixture::instance_factory("focus");
        instance.request_listener(vec![String::from("{}")]);
        let session = fixture::session_factory(&runtime, &instance);

        let focused_window = runtime.block_on(session.try_read_focused_window()).unwrap();

        assert_eq!(focused_window, WindowRecord::default());
    }

    #[test]
    fn an_absent_request_socket_is_an_error() {
        let runtime = fixture::runtime_factory();
        let instance = fixture::instance_factory("request");
        let session = fixture::session_factory(&runtime, &instance);

        let open_windows = runtime.block_on(session.try_read_open_windows());
        let focused_window = runtime.block_on(session.try_read_focused_window());

        assert!(open_windows.is_err());
        assert!(focused_window.is_err());
    }

    #[test]
    fn a_session_receives_the_events_for_windows_until_the_end() {
        let runtime = fixture::runtime_factory();
        let instance = fixture::instance_factory("events");
        instance.event_listener(
            "openwindow>>1,1,kitty,~/\nfullscreen>>1\nactivewindow>>kitty,~/\nactivewindowv2>>1\nactivewindow>>,\nactivewindowv2>>\nclosewindow>>1\n",
        );
        let session = fixture::session_factory(&runtime, &instance);

        let receptions = runtime.block_on(async {
            let mut receptions = Vec::new();
            for _ in 0..5 {
                receptions.push(session.try_receive_event().await.unwrap());
            }
            receptions
        });

        let window_record = window_record_factory("kitty", "~/");
        let creation_record = CreationRecord::from((String::from("0x1"), window_record.clone()));
        let address_text = String::from("0x1");
        let event_records = [
            EventRecord::Creation { creation_record },
            EventRecord::Focus { window_record },
            EventRecord::Focus {
                window_record: WindowRecord::default(),
            },
            EventRecord::Closure { address_text },
        ];
        let events = event_records.map(|event_record| Reception::Event { event_record });
        assert_eq!(receptions[..4], events);
        assert_eq!(receptions[4], Reception::SessionEnd);
    }

    #[test]
    fn an_absent_event_socket_is_an_error() {
        let runtime = fixture::runtime_factory();
        let instance = fixture::instance_factory("absence");
        let session = fixture::session_factory(&runtime, &instance);

        let error = runtime.block_on(session.try_receive_event()).unwrap_err();

        let text = error.to_string();
        assert!(text.starts_with(
            "the IPC of Hyprland failed, is Hyprland running and HYPRLAND_INSTANCE_SIGNATURE set? "
        ));
    }

    #[test]
    fn an_absent_instance_is_an_error() {
        let runtime = fixture::runtime_factory();
        let compositor = Compositor::from((runtime.handle(), InstanceLocation::Environment));

        let outcome = compositor.try_open_session();

        assert!(outcome.is_err());
    }
}
