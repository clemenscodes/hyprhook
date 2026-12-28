use crate::record::invocation::InvocationRecord;
use domain_driven_design_application::port::DrivenPort;
use std::error::Error;

pub trait HookQueue: DrivenPort {
    type HookQueueError: Error + Send + Sync + 'static;

    fn try_enqueue_invocation(
        &self,
        invocation_record: InvocationRecord,
    ) -> Result<(), Self::HookQueueError>;
}
