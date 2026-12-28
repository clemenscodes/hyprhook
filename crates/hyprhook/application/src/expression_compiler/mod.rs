pub mod expression_set;

use crate::record::rule::pattern::PatternRecord;
use domain_driven_design_application::port::DrivenPort;
use expression_set::ExpressionSet;
use std::error::Error;

pub trait ExpressionCompiler: DrivenPort {
    type ExpressionError: Error + Send + Sync + 'static;
    type ExpressionSet: ExpressionSet + Send + Sync;

    fn try_compile_patterns(
        &self,
        pattern_records: &[PatternRecord],
    ) -> Result<Self::ExpressionSet, Self::ExpressionError>;
}
