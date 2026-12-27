pub mod reception;

use domain_driven_design_core::port::DrivenPort;
use hyprhook_core_desktop::open_windows::OpenWindows;
use hyprhook_core_window::Window;
use reception::Reception;
use std::error::Error;

pub trait Session: DrivenPort {
    type SessionError: Error + Send + Sync + 'static;

    fn try_read_open_windows(
        &self,
    ) -> impl Future<Output = Result<OpenWindows, Self::SessionError>> + Send;

    fn try_read_focused_window(
        &self,
    ) -> impl Future<Output = Result<Window, Self::SessionError>> + Send;

    fn try_receive_event(
        &self,
    ) -> impl Future<Output = Result<Reception, Self::SessionError>> + Send;
}
