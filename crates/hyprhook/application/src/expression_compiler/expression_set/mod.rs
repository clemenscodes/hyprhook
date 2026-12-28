pub mod index_set;

use domain_driven_design_application::port::DrivenPort;
use index_set::IndexSet;

pub trait ExpressionSet: DrivenPort {
    fn match_text(&self, text: &str) -> IndexSet;
}
