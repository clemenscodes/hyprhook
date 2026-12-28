use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use std::env;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ConfigurationPath {
    Explicit { path: PathBuf },
    Standard { path: PathBuf },
}

impl Layer for ConfigurationPath {
    type Layer = InfrastructureLayer;
}

impl ConfigurationPath {
    pub(crate) fn path(&self) -> &Path {
        match self {
            Self::Explicit { path } => path,
            Self::Standard { path } => path,
        }
    }
}

impl From<PathBuf> for ConfigurationPath {
    fn from(path: PathBuf) -> Self {
        Self::Explicit { path }
    }
}

impl From<(Option<OsString>, Option<OsString>)> for ConfigurationPath {
    fn from((maybe_configuration_home, maybe_home): (Option<OsString>, Option<OsString>)) -> Self {
        let configuration_home = match maybe_configuration_home {
            Some(configuration_home) => PathBuf::from(configuration_home),
            None => Path::new("/")
                .join(maybe_home.unwrap_or_default())
                .join(".config"),
        };
        let path = configuration_home.join("hyprhook/config.toml");
        Self::Standard { path }
    }
}

impl From<()> for ConfigurationPath {
    fn from(_: ()) -> Self {
        let maybe_configuration_home = env::var_os("XDG_CONFIG_HOME");
        let maybe_home = env::var_os("HOME");
        Self::from((maybe_configuration_home, maybe_home))
    }
}

impl From<Option<PathBuf>> for ConfigurationPath {
    fn from(maybe_path: Option<PathBuf>) -> Self {
        match maybe_path {
            Some(path) => Self::from(path),
            None => Self::from(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_configuration_home_contains_the_standard_path() {
        let maybe_configuration_home = Some(OsString::from("/settings"));
        let maybe_home = Some(OsString::from("/home/user"));

        let configuration_path = ConfigurationPath::from((maybe_configuration_home, maybe_home));

        let path = PathBuf::from("/settings/hyprhook/config.toml");
        assert_eq!(configuration_path, ConfigurationPath::Standard { path });
    }

    #[test]
    fn without_a_configuration_home_the_home_contains_the_standard_path() {
        let maybe_home = Some(OsString::from("/home/user"));

        let configuration_path = ConfigurationPath::from((None, maybe_home));

        let path = PathBuf::from("/home/user/.config/hyprhook/config.toml");
        assert_eq!(configuration_path, ConfigurationPath::Standard { path });
    }

    #[test]
    fn a_path_is_explicit_and_no_path_is_the_standard_path() {
        let path = PathBuf::from("rules.toml");

        let explicit_path = ConfigurationPath::from(Some(path.clone()));
        let standard_path = ConfigurationPath::from(None);

        assert_eq!(explicit_path, ConfigurationPath::Explicit { path });
        assert_eq!(standard_path, ConfigurationPath::from(()));
        assert!(standard_path.path().ends_with("hyprhook/config.toml"));
    }
}
