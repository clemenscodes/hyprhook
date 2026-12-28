use crate::record::window::creation::CreationRecord;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use hyprhook_core_desktop::open_windows::OpenWindows;
use hyprhook_core_window::creation::WindowCreation;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct OpenWindowRecords {
    creation_records: Vec<CreationRecord>,
}

impl Layer for OpenWindowRecords {
    type Layer = ApplicationLayer;
}

impl FromIterator<CreationRecord> for OpenWindowRecords {
    fn from_iter<Sequence: IntoIterator<Item = CreationRecord>>(sequence: Sequence) -> Self {
        let creation_records = Vec::from_iter(sequence);
        Self { creation_records }
    }
}

impl From<OpenWindowRecords> for OpenWindows {
    fn from(open_window_records: OpenWindowRecords) -> Self {
        let OpenWindowRecords { creation_records } = open_window_records;
        creation_records
            .into_iter()
            .map(WindowCreation::from)
            .collect()
    }
}
