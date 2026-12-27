mod hook_report;

use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use hook_report::HookReport;
use hyprhook_application::journal::Journal;
use hyprhook_application::journal::severity::Severity;
use hyprhook_core_invocation::Invocation;
use tokio::process::Command;
use tokio::sync::mpsc::Receiver;

#[derive(Debug)]
pub(crate) struct Worker<JournalType> {
    invocation_receiver: Receiver<Invocation>,
    journal: JournalType,
}

impl<JournalType> Layer for Worker<JournalType> {
    type Layer = InfrastructureLayer;
}

impl<JournalType> From<(Receiver<Invocation>, JournalType)> for Worker<JournalType> {
    fn from((invocation_receiver, journal): (Receiver<Invocation>, JournalType)) -> Self {
        Self {
            invocation_receiver,
            journal,
        }
    }
}

impl<JournalType: Journal + Sync> Worker<JournalType> {
    pub(crate) async fn drain_queue(mut self) {
        while let Some(invocation) = self.invocation_receiver.recv().await {
            self.spawn_invocation(&invocation).await;
        }
    }

    async fn spawn_invocation(&self, invocation: &Invocation) {
        let program = invocation.program();
        let start_report = HookReport::Start { program };
        self.journal
            .record_entry(Severity::Information, &start_report);
        let mut command = Command::new(program);
        command.args(invocation.arguments());
        match command.status().await {
            Ok(exit_status) if exit_status.success() => {}
            Ok(exit_status) => {
                let exit_error = HookReport::ExitError {
                    program,
                    exit_status,
                };
                self.journal.record_entry(Severity::Caution, &exit_error);
            }
            Err(error) => {
                let spawn_error = HookReport::SpawnError { program, error };
                self.journal.record_entry(Severity::Error, &spawn_error);
            }
        }
    }
}
