use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use hyprhook_application::journal::Journal as JournalPort;
use hyprhook_application::journal::severity::Severity;
use std::env;
use std::ffi::OsString;
use std::fmt::Display;
use std::io;
use tracing::{Dispatch, dispatcher, error, info, warn};
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::{EnvFilter, fmt};

#[derive(Clone, Debug)]
pub struct Journal {
    dispatch: Dispatch,
}

impl Layer for Journal {
    type Layer = InfrastructureLayer;
}

impl Adapter for Journal {}

impl Port for Journal {}

impl DrivenPort for Journal {}

impl Journal {
    const STANDARD_DIRECTIVE: &str = "hyprhook=info";
}

impl<WriterType> From<(EnvFilter, WriterType)> for Journal
where
    WriterType: for<'writer> MakeWriter<'writer> + Send + Sync + 'static,
{
    fn from((filter, writer): (EnvFilter, WriterType)) -> Self {
        let subscriber = fmt().with_env_filter(filter).with_writer(writer).finish();
        let dispatch = Dispatch::new(subscriber);
        Self { dispatch }
    }
}

impl<WriterType> From<(Option<OsString>, WriterType)> for Journal
where
    WriterType: for<'writer> MakeWriter<'writer> + Send + Sync + 'static,
{
    fn from((maybe_directive, writer): (Option<OsString>, WriterType)) -> Self {
        let directive = maybe_directive.unwrap_or(OsString::from(Self::STANDARD_DIRECTIVE));
        match EnvFilter::try_new(directive.to_string_lossy()) {
            Ok(filter) => Self::from((filter, writer)),
            Err(error) => {
                let standard_filter = EnvFilter::new(Self::STANDARD_DIRECTIVE);
                let journal = Self::from((standard_filter, writer));
                journal.record_entry(Severity::Caution, &error);
                journal
            }
        }
    }
}

impl From<()> for Journal {
    fn from(_: ()) -> Self {
        let maybe_directive = env::var_os("RUST_LOG");
        Self::from((maybe_directive, io::stdout))
    }
}

impl JournalPort for Journal {
    fn record_entry(&self, severity: Severity, entry: &dyn Display) {
        dispatcher::with_default(&self.dispatch, || match severity {
            Severity::Information => info!(target: "hyprhook", "{entry}"),
            Severity::Caution => warn!(target: "hyprhook", "{entry}"),
            Severity::Error => error!(target: "hyprhook", "{entry}"),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    mod helper {
        use super::*;
        use std::io::Write;

        #[derive(Clone, Default)]
        pub(super) struct TextWriter {
            bytes: Arc<Mutex<Vec<u8>>>,
        }

        impl TextWriter {
            pub(super) fn text(&self) -> String {
                let bytes = self.bytes.lock().unwrap().clone();
                String::from_utf8(bytes).unwrap()
            }
        }

        impl Write for TextWriter {
            fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
                self.bytes.lock().unwrap().write(bytes)
            }

            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }

        pub(super) fn writer_text(maybe_directive: Option<&str>) -> String {
            let text_writer = TextWriter::default();
            let writer = text_writer.clone();
            let journal = Journal::from((maybe_directive.map(OsString::from), move || {
                writer.clone()
            }));
            journal.record_entry(Severity::Information, &"loaded rules");
            journal.record_entry(Severity::Caution, &"queue full");
            journal.record_entry(Severity::Error, &"no socket");
            text_writer.text()
        }
    }

    #[test]
    fn every_severity_is_recorded_by_the_standard_directive() {
        let text = helper::writer_text(None);

        let entries = Vec::from_iter(text.lines());
        assert_eq!(entries.len(), 3);
        assert!(entries[0].contains("INFO") && entries[0].ends_with("loaded rules"));
        assert!(entries[1].contains("WARN") && entries[1].ends_with("queue full"));
        assert!(entries[2].contains("ERROR") && entries[2].ends_with("no socket"));
        assert!(entries.iter().all(|entry| entry.contains("hyprhook")));
    }

    #[test]
    fn a_directive_selects_the_severity() {
        let text = helper::writer_text(Some("hyprhook=error"));

        assert_eq!(text.lines().count(), 1);
        assert!(text.contains("no socket"));
    }

    #[test]
    fn an_invalid_directive_is_a_caution_and_the_standard_directive_applies() {
        let text = helper::writer_text(Some("hyprhook=loud"));

        assert_eq!(text.lines().count(), 4);
        assert!(text.contains("error parsing level filter"));
    }

    #[test]
    fn the_journal_for_the_standard_output_records() {
        let journal = Journal::from(());

        journal.record_entry(Severity::Information, &"loaded rules");

        assert!(format!("{journal:?}").contains("Journal"));
    }
}
