pub mod configuration_path;

mod document;
mod error;

pub use error::RuleSourceError;

use configuration_path::ConfigurationPath;
use document::Document;
use domain_driven_design_core::adapter::Adapter;
use domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use domain_driven_design_core::port::{DrivenPort, Port};
use hyprhook_application::rule_source::RuleSource as RuleSourcePort;
use hyprhook_core_rule::Rule;
use hyprhook_core_rule::set::RuleSet;
use std::fmt;
use std::fs;
use std::io::ErrorKind;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RuleSource {
    configuration_path: ConfigurationPath,
}

impl Layer for RuleSource {
    type Layer = InfrastructureLayer;
}

impl Adapter for RuleSource {}

impl Port for RuleSource {}

impl DrivenPort for RuleSource {}

impl From<ConfigurationPath> for RuleSource {
    fn from(configuration_path: ConfigurationPath) -> Self {
        Self { configuration_path }
    }
}

impl fmt::Display for RuleSource {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.configuration_path.path().display())
    }
}

impl RuleSource {
    fn try_read_text(&self) -> Result<String, RuleSourceError> {
        let path = self.configuration_path.path();
        match (fs::read_to_string(path), &self.configuration_path) {
            (Ok(text), _) => Ok(text),
            (Err(error), ConfigurationPath::Standard { .. })
                if error.kind() == ErrorKind::NotFound => Ok(String::new()),
            (Err(error), _) => {
                let path = path.to_path_buf();
                Err(RuleSourceError::File { path, error })
            }
        }
    }

    fn try_parse_rules(&self, text: &str) -> Result<Vec<Rule>, RuleSourceError> {
        toml::from_str::<Document>(text)
            .map(Vec::from)
            .map_err(|error| {
                let path = self.configuration_path.path().to_path_buf();
                RuleSourceError::Syntax { path, error }
            })
    }
}

impl RuleSourcePort for RuleSource {
    type RuleSourceError = RuleSourceError;

    fn try_read_rule_set(&self) -> Result<RuleSet, Self::RuleSourceError> {
        let text = self.try_read_text()?;
        let rules = self.try_parse_rules(&text)?;
        RuleSet::try_from(rules).map_err(|error| {
            let path = self.configuration_path.path().to_path_buf();
            RuleSourceError::Pattern { path, error }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    mod helper {
        use super::*;

        pub(super) fn document_path(file_name: &str) -> PathBuf {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("tests/assets")
                .join(file_name)
        }

        pub(super) fn error_text(file_name: &str) -> String {
            let path = document_path(file_name);
            let rule_source = RuleSource::from(ConfigurationPath::from(path));
            let error = rule_source.try_read_rule_set().unwrap_err();
            error.to_string()
        }
    }

    #[test]
    fn the_rules_in_a_file_become_a_rule_set() {
        let path = helper::document_path("rules.toml");
        let rule_source = RuleSource::from(ConfigurationPath::from(path.clone()));

        let rule_set = rule_source.try_read_rule_set().unwrap();

        assert_eq!(rule_set.rule_count(), 2);
        assert_eq!(rule_source.to_string(), path.display().to_string());
    }

    #[test]
    fn an_absent_standard_file_has_no_rules() {
        let path = helper::document_path("absent.toml");
        let rule_source = RuleSource::from(ConfigurationPath::Standard { path });

        let rule_set = rule_source.try_read_rule_set().unwrap();

        assert_eq!(rule_set.rule_count(), 0);
    }

    #[test]
    fn an_absent_explicit_file_is_an_error() {
        let text = helper::error_text("absent.toml");

        assert!(text.starts_with("cannot read config "));
    }

    #[test]
    fn a_standard_path_that_is_no_file_is_an_error() {
        let path = helper::document_path("");
        let rule_source = RuleSource::from(ConfigurationPath::Standard { path });

        let error = rule_source.try_read_rule_set().unwrap_err();

        assert!(error.to_string().starts_with("cannot read config "));
    }

    #[test]
    fn a_syntax_error_is_an_error() {
        let text = helper::error_text("syntax_error.toml");

        assert!(text.starts_with("config parse error in "));
    }

    #[test]
    fn an_invalid_pattern_is_an_error() {
        let text = helper::error_text("pattern_error.toml");

        assert!(text.starts_with("invalid regex in config "));
    }
}
