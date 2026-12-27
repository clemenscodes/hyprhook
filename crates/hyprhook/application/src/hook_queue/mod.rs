use domain_driven_design_core::port::DrivenPort;
use hyprhook_core_invocation::Invocation;
use std::error::Error;

pub trait HookQueue: DrivenPort {
    type HookQueueError: Error + Send + Sync + 'static;

    fn try_enqueue_invocation(&self, invocation: Invocation) -> Result<(), Self::HookQueueError>;
}
