pub mod session;

use domain_driven_design_application::port::DrivenPort;
use session::Session;
use std::error::Error;

pub trait Compositor: DrivenPort {
    type CompositorError: Error + Send + Sync + 'static;
    type Session: Session<SessionError = Self::CompositorError> + Send + Sync;

    fn try_open_session(&self) -> Result<Self::Session, Self::CompositorError>;
}
