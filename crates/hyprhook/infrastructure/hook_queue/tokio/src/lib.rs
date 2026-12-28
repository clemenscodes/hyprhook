mod error;
mod worker;

pub use error::HookQueueError;

use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use hyprhook_application::hook_queue::HookQueue as HookQueuePort;
use hyprhook_application::journal::Journal;
use hyprhook_application::record::invocation::InvocationRecord;
use tokio::runtime::Handle;
use tokio::sync::mpsc::{Sender, channel};
use worker::Worker;

#[derive(Clone, Debug)]
pub struct HookQueue {
    invocation_sender: Sender<InvocationRecord>,
}

impl Layer for HookQueue {
    type Layer = InfrastructureLayer;
}

impl Adapter for HookQueue {}

impl Port for HookQueue {}

impl DrivenPort for HookQueue {}

impl HookQueue {
    const CAPACITY: usize = 64;
}

impl<JournalType> From<(&Handle, JournalType)> for HookQueue
where
    JournalType: Journal + Send + Sync + 'static,
{
    fn from((runtime_handle, journal): (&Handle, JournalType)) -> Self {
        let (invocation_sender, invocation_receiver) = channel(Self::CAPACITY);
        let worker = Worker::from((invocation_receiver, journal));
        runtime_handle.spawn(worker.drain_queue());
        Self { invocation_sender }
    }
}

impl HookQueuePort for HookQueue {
    type HookQueueError = HookQueueError;

    fn try_enqueue_invocation(
        &self,
        invocation_record: InvocationRecord,
    ) -> Result<(), Self::HookQueueError> {
        self.invocation_sender
            .try_send(invocation_record)
            .map_err(HookQueueError::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hyprhook_application::record::invocation::tests::fixture::invocation_record_factory;
    use tokio::runtime::{Builder, Runtime};
    use tokio::sync::mpsc::UnboundedReceiver;

    mod helper {
        use super::*;
        use hyprhook_application::journal::severity::Severity;
        use std::fmt::Display;
        use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};

        pub(super) struct EntryJournal {
            entry_sender: UnboundedSender<String>,
        }

        impl Layer for EntryJournal {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for EntryJournal {}

        impl Port for EntryJournal {}

        impl DrivenPort for EntryJournal {}

        impl Journal for EntryJournal {
            fn record_entry(&self, severity: Severity, entry: &dyn Display) {
                let text = format!("{severity:?} {entry}");
                self.entry_sender.send(text).unwrap();
            }
        }

        pub(super) fn hook_queue_factory(
            runtime: &Runtime,
        ) -> (HookQueue, UnboundedReceiver<String>) {
            let (entry_sender, entry_receiver) = unbounded_channel();
            let entry_journal = EntryJournal { entry_sender };
            let hook_queue = HookQueue::from((runtime.handle(), entry_journal));
            (hook_queue, entry_receiver)
        }

        pub(super) fn runtime_factory() -> Runtime {
            Builder::new_current_thread().enable_all().build().unwrap()
        }

        pub(super) fn entries(
            runtime: &Runtime,
            mut entry_receiver: UnboundedReceiver<String>,
        ) -> Vec<String> {
            runtime.block_on(async {
                let mut entries = Vec::new();
                while let Some(entry) = entry_receiver.recv().await {
                    entries.push(entry);
                }
                entries
            })
        }
    }

    #[test]
    fn invocations_start_one_after_the_other_and_every_error_is_recorded() {
        let runtime = helper::runtime_factory();
        let (hook_queue, entry_receiver) = helper::hook_queue_factory(&runtime);
        let invocations = [
            invocation_record_factory("sh", &["-c", "sleep 0.1; exit 3"]),
            invocation_record_factory("true", &[]),
            invocation_record_factory("/absent/program", &[]),
        ];

        for invocation_record in invocations {
            hook_queue
                .try_enqueue_invocation(invocation_record)
                .unwrap();
        }
        drop(hook_queue);
        let entries = helper::entries(&runtime, entry_receiver);

        assert_eq!(
            entries[..4],
            [
                "Information running hook command=sh",
                "Caution hook exited with non-zero status command=sh exit_status=exit status: 3",
                "Information running hook command=true",
                "Information running hook command=/absent/program",
            ]
        );
        assert!(entries[4].starts_with("Error hook failed to spawn command=/absent/program: "));
        assert_eq!(entries.len(), 5);
    }

    #[test]
    fn a_full_queue_is_an_error() {
        let runtime = helper::runtime_factory();
        let (hook_queue, _entry_receiver) = helper::hook_queue_factory(&runtime);
        let invocation_record = invocation_record_factory("true", &[]);
        for _ in 0..HookQueue::CAPACITY {
            hook_queue
                .try_enqueue_invocation(invocation_record.clone())
                .unwrap();
        }

        let error = hook_queue
            .try_enqueue_invocation(invocation_record.clone())
            .unwrap_err();

        assert_eq!(error, HookQueueError::Overflow { invocation_record });
    }
}
