use domain_driven_design_application::layer::{Layer, PresentationLayer};
use hyprhook_application::watch::ports::WatchPorts;
use hyprhook_infrastructure_compositor_hyprland::Compositor;
use hyprhook_infrastructure_compositor_hyprland::instance_location::InstanceLocation;
use hyprhook_infrastructure_expression_compiler_regex::ExpressionCompiler;
use hyprhook_infrastructure_hook_queue_tokio::HookQueue;
use hyprhook_infrastructure_journal_tracing_subscriber::Journal;
use hyprhook_infrastructure_rule_source_file_system::RuleSource;
use hyprhook_infrastructure_rule_source_file_system::configuration_path::ConfigurationPath;
use tokio::runtime::Handle;

#[derive(Clone, Debug)]
pub(crate) struct Adapters {
    compositor: Compositor,
    expression_compiler: ExpressionCompiler,
    hook_queue: HookQueue,
    journal: Journal,
    rule_source: RuleSource,
}

impl Layer for Adapters {
    type Layer = PresentationLayer;
}

impl From<(&Handle, ConfigurationPath, Journal)> for Adapters {
    fn from(
        (runtime_handle, configuration_path, journal): (&Handle, ConfigurationPath, Journal),
    ) -> Self {
        let compositor = Compositor::from((runtime_handle, InstanceLocation::Environment));
        let expression_compiler = ExpressionCompiler::from(());
        let hook_queue = HookQueue::from((runtime_handle, journal.clone()));
        let rule_source = RuleSource::from(configuration_path);
        Self {
            compositor,
            expression_compiler,
            hook_queue,
            journal,
            rule_source,
        }
    }
}

impl WatchPorts for Adapters {
    type Compositor = Compositor;
    type ExpressionCompiler = ExpressionCompiler;
    type HookQueue = HookQueue;
    type Journal = Journal;
    type RuleSource = RuleSource;

    fn compositor(&self) -> &Self::Compositor {
        &self.compositor
    }

    fn expression_compiler(&self) -> &Self::ExpressionCompiler {
        &self.expression_compiler
    }

    fn hook_queue(&self) -> &Self::HookQueue {
        &self.hook_queue
    }

    fn journal(&self) -> &Self::Journal {
        &self.journal
    }

    fn rule_source(&self) -> &Self::RuleSource {
        &self.rule_source
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hyprhook_application::compositor::Compositor as CompositorPort;
    use hyprhook_application::expression_compiler::ExpressionCompiler as ExpressionCompilerPort;
    use hyprhook_application::rule_source::RuleSource as RuleSourcePort;
    use std::path::PathBuf;
    use tokio::runtime::Builder;

    #[test]
    fn the_adapters_fill_every_port() {
        let runtime = Builder::new_current_thread().build().unwrap();
        let configuration_path = ConfigurationPath::from(PathBuf::from("/absent/config.toml"));

        let adapters = Adapters::from((runtime.handle(), configuration_path, Journal::from(())));

        assert!(adapters.compositor().try_open_session().is_err());
        assert!(
            adapters
                .expression_compiler()
                .try_compile_patterns(&[])
                .is_ok()
        );
        assert!(adapters.rule_source().try_read_rules().is_err());
        assert!(format!("{:?}", adapters.hook_queue()).starts_with("HookQueue"));
        assert!(format!("{:?}", adapters.journal()).starts_with("Journal"));
    }
}
