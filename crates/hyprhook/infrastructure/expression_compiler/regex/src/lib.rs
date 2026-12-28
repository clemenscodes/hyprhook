mod error;
mod expression_set;

pub use error::ExpressionError;
pub use expression_set::ExpressionSet;

use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use hyprhook_application::expression_compiler::ExpressionCompiler as ExpressionCompilerPort;
use hyprhook_application::record::rule::pattern::PatternRecord;
use regex::RegexSet;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct ExpressionCompiler;

impl Layer for ExpressionCompiler {
    type Layer = InfrastructureLayer;
}

impl Adapter for ExpressionCompiler {}

impl Port for ExpressionCompiler {}

impl DrivenPort for ExpressionCompiler {}

impl From<()> for ExpressionCompiler {
    fn from(_: ()) -> Self {
        Self
    }
}

impl ExpressionCompiler {
    const UNIVERSAL_EXPRESSION: &str = "(?s:.*)";

    fn expression(pattern_record: &PatternRecord) -> &str {
        match pattern_record {
            PatternRecord::Universe => Self::UNIVERSAL_EXPRESSION,
            PatternRecord::Expression { text } => text,
        }
    }
}

impl ExpressionCompilerPort for ExpressionCompiler {
    type ExpressionError = ExpressionError;
    type ExpressionSet = ExpressionSet;

    fn try_compile_patterns(
        &self,
        pattern_records: &[PatternRecord],
    ) -> Result<Self::ExpressionSet, Self::ExpressionError> {
        let expressions = pattern_records.iter().map(Self::expression);
        RegexSet::new(expressions)
            .map(ExpressionSet::from)
            .map_err(ExpressionError::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hyprhook_application::expression_compiler::expression_set::ExpressionSet as ExpressionSetPort;
    use hyprhook_application::expression_compiler::expression_set::index_set::IndexSet;

    mod helper {
        use super::*;

        pub(super) fn try_match_text(
            expressions: &[Option<&str>],
            text: &str,
        ) -> Result<IndexSet, ExpressionError> {
            let expression_compiler = ExpressionCompiler::from(());
            let pattern_records = Vec::from_iter(
                expressions
                    .iter()
                    .map(|expression| PatternRecord::from(expression.map(String::from))),
            );
            expression_compiler
                .try_compile_patterns(&pattern_records)
                .map(|expression_set| expression_set.match_text(text))
        }
    }

    #[test]
    fn a_text_matches_every_expression_that_accepts_it() {
        let expressions = [
            Some("^gamescope$"),
            Some("^scope"),
            Some("scope"),
            Some("^kitty$"),
            None,
        ];

        let index_set = helper::try_match_text(&expressions, "gamescope").unwrap();

        assert_eq!(index_set, IndexSet::from_iter([0, 2, 4]));
    }

    #[test]
    fn the_universe_accepts_every_text() {
        for text in ["", "kitty", "a\nb"] {
            let index_set = helper::try_match_text(&[None], text).unwrap();

            assert_eq!(index_set, IndexSet::from_iter([0]));
        }
    }

    #[test]
    fn no_expressions_accept_no_text() {
        let index_set = helper::try_match_text(&[], "kitty").unwrap();

        assert_eq!(index_set, IndexSet::default());
    }

    #[test]
    fn an_invalid_expression_is_an_error() {
        let error = helper::try_match_text(&[Some("[invalid")], "kitty").unwrap_err();

        let text = error.to_string();
        assert!(text.starts_with("regex parse error:"));
        assert!(text.ends_with("error: unclosed character class"));
    }
}
