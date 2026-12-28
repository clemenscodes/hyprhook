pub mod reception;

use crate::record::window::WindowRecord;
use crate::record::window::open_windows::OpenWindowRecords;
use domain_driven_design_application::port::DrivenPort;
use reception::Reception;
use std::error::Error;

pub trait Session: DrivenPort {
    type SessionError: Error + Send + Sync + 'static;

    fn try_read_open_windows(
        &self,
    ) -> impl Future<Output = Result<OpenWindowRecords, Self::SessionError>> + Send;

    fn try_read_focused_window(
        &self,
    ) -> impl Future<Output = Result<WindowRecord, Self::SessionError>> + Send;

    fn try_receive_event(
        &self,
    ) -> impl Future<Output = Result<Reception, Self::SessionError>> + Send;
}
