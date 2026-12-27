pub mod ports;

mod error;
mod watch_report;

pub use error::WatchError;

use crate::compositor::Compositor;
use crate::compositor::session::Session;
use crate::compositor::session::reception::Reception;
use crate::hook_queue::HookQueue;
use crate::journal::Journal;
use crate::journal::severity::Severity;
use crate::rule_source::RuleSource;
use crate::window_watch::WindowWatch;
use domain_driven_design_core::application_service::ApplicationService;
use domain_driven_design_core::command::CommandHandler;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use domain_driven_design_core::policy::Policy;
use hyprhook_core_desktop::Desktop;
use hyprhook_core_rule::set::RuleSet;
use hyprhook_core_window::change::WindowChange;
use ports::WatchPorts;
use std::error::Error;
use watch_report::WatchReport;

type CompositorError<WatchPortsType> = <<WatchPortsType as WatchPorts>::Compositor as Compositor>::CompositorError;

type WatchPortsError<WatchPortsType> = WatchError<
    <<WatchPortsType as WatchPorts>::RuleSource as RuleSource>::RuleSourceError,
    CompositorError<WatchPortsType>,
>;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Watch<WatchPortsType> {
    watch_ports: WatchPortsType,
}

impl<WatchPortsType> Layer for Watch<WatchPortsType> {
    type Layer = ApplicationLayer;
}

impl<WatchPortsType> ApplicationService for Watch<WatchPortsType> {}

impl<WatchPortsType> From<WatchPortsType> for Watch<WatchPortsType> {
    fn from(watch_ports: WatchPortsType) -> Self {
        Self { watch_ports }
    }
}

impl<WatchPortsType: WatchPorts + Sync> Watch<WatchPortsType> {
    fn try_load_rule_set(&self) -> Result<RuleSet, WatchPortsError<WatchPortsType>> {
        let rule_source = self.watch_ports.rule_source();
        let journal = self.watch_ports.journal();
        let rule_set = rule_source
            .try_read_rule_set()
            .map_err(|error| WatchError::RuleSource { error })?;
        if rule_set.universal_rule_count() > 0 {
            let watch_report: WatchReport<'_, WatchPortsType::RuleSource> = WatchReport::UniversalRule;
            journal.record_entry(Severity::Caution, &watch_report);
        }
        let rule_count = rule_set.rule_count();
        let watch_report = WatchReport::RuleCount {
            rule_count,
            rule_source,
        };
        journal.record_entry(Severity::Information, &watch_report);
        Ok(rule_set)
    }

    fn resolve_outcome<Value: Default>(
        &self,
        outcome: Result<Value, CompositorError<WatchPortsType>>,
    ) -> Value {
        match outcome {
            Ok(value) => value,
            Err(error) => {
                self.record_caution(&error);
                Value::default()
            }
        }
    }

    fn record_caution(&self, error: &impl Error) {
        let journal = self.watch_ports.journal();
        journal.record_entry(Severity::Caution, error);
    }

    async fn read_desktop(
        &self,
        session: &<WatchPortsType::Compositor as Compositor>::Session,
    ) -> Desktop {
        let open_windows_outcome = session.try_read_open_windows().await;
        let open_windows = self.resolve_outcome(open_windows_outcome);
        let focused_window_outcome = session.try_read_focused_window().await;
        let focused_window = self.resolve_outcome(focused_window_outcome);
        Desktop::from((open_windows, focused_window))
    }

    fn enqueue_reaction(&self, rule_set: &RuleSet, window_change: &WindowChange) {
        let hook_queue = self.watch_ports.hook_queue();
        for invocation in rule_set.compute_reaction(window_change) {
            if let Err(error) = hook_queue.try_enqueue_invocation(invocation) {
                self.record_caution(&error);
            }
        }
    }

    async fn try_receive_events(
        &self,
        rule_set: RuleSet,
    ) -> Result<(), CompositorError<WatchPortsType>> {
        let session = self.watch_ports.compositor().try_open_session()?;
        let mut desktop = self.read_desktop(&session).await;
        while let Reception::Event { window_event } = session.try_receive_event().await? {
            let transition = desktop.receive_event(window_event);
            for window_change in transition.window_changes() {
                self.enqueue_reaction(&rule_set, window_change);
            }
            desktop = Desktop::from(transition);
        }
        Ok(())
    }

    async fn try_watch_windows(&self) -> Result<(), WatchPortsError<WatchPortsType>> {
        let rule_set = self.try_load_rule_set()?;
        if rule_set.rule_count() == 0 {
            let watch_report: WatchReport<'_, WatchPortsType::RuleSource> = WatchReport::RuleAbsence;
            let journal = self.watch_ports.journal();
            journal.record_entry(Severity::Caution, &watch_report);
            return Ok(());
        }
        self.try_receive_events(rule_set)
            .await
            .map_err(|error| WatchError::Compositor { error })
    }
}

impl<WatchPortsType: WatchPorts + Sync> CommandHandler<WindowWatch> for Watch<WatchPortsType> {
    type Outcome = Result<(), WatchPortsError<WatchPortsType>>;

    fn dispatch_command(&self, _: WindowWatch) -> impl Future<Output = Self::Outcome> + Send {
        self.try_watch_windows()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hyprhook_core_invocation::tests::fixture::invocation_factory;
    use hyprhook_core_rule::Rule;
    use hyprhook_core_rule::hooks::hook::Hook;
    use hyprhook_core_rule::set::tests::fixture::rule_factory;
    use hyprhook_core_window::address::WindowAddress;
    use hyprhook_core_window::change::occasion::Occasion;
    use hyprhook_core_window::creation::tests::fixture::window_creation_factory;
    use hyprhook_core_window::event::WindowEvent;
    use hyprhook_core_window::tests::fixture::window_factory;
    use tokio::runtime::Builder;

    mod fixture {
        use super::*;
        use domain_driven_design_core::adapter::Adapter;
        use domain_driven_design_core::layer::InfrastructureLayer;
        use domain_driven_design_core::port::{DrivenPort, Port};
        use hyprhook_core_desktop::open_windows::OpenWindows;
        use hyprhook_core_invocation::Invocation;
        use hyprhook_core_window::Window;
        use std::collections::VecDeque;
        use std::fmt;
        use std::sync::Mutex;

        #[derive(Clone, Debug, PartialEq, Eq)]
        pub(super) struct PortError {
            pub(super) text: &'static str,
        }

        impl fmt::Display for PortError {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(formatter, "{}", self.text)
            }
        }

        impl Error for PortError {}

        #[derive(Clone, Debug)]
        pub(super) struct Session {
            pub(super) open_windows: Result<OpenWindows, PortError>,
            pub(super) focused_window: Result<Window, PortError>,
            pub(super) window_events: Vec<WindowEvent>,
            pub(super) last_reception: Result<Reception, PortError>,
        }

        impl Default for Session {
            fn default() -> Self {
                Self {
                    open_windows: Ok(OpenWindows::default()),
                    focused_window: Ok(Window::default()),
                    window_events: Vec::new(),
                    last_reception: Ok(Reception::SessionEnd),
                }
            }
        }

        #[derive(Debug)]
        pub(super) struct OpenSession {
            session: Session,
            window_events: Mutex<VecDeque<WindowEvent>>,
        }

        #[derive(Debug)]
        pub(super) struct Ports {
            pub(super) rules: Result<Vec<Rule>, PortError>,
            pub(super) session: Result<Session, PortError>,
            pub(super) hook_error: Option<PortError>,
            pub(super) invocations: Mutex<Vec<Invocation>>,
            pub(super) entries: Mutex<Vec<String>>,
        }

        impl From<(Vec<Rule>, Session)> for Ports {
            fn from((rules, session): (Vec<Rule>, Session)) -> Self {
                Self {
                    rules: Ok(rules),
                    session: Ok(session),
                    hook_error: None,
                    invocations: Mutex::default(),
                    entries: Mutex::default(),
                }
            }
        }

        impl Layer for Ports {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for Ports {}

        impl Port for Ports {}

        impl DrivenPort for Ports {}

        impl fmt::Display for Ports {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(formatter, "config.toml")
            }
        }

        impl RuleSource for Ports {
            type RuleSourceError = PortError;

            fn try_read_rule_set(&self) -> Result<RuleSet, Self::RuleSourceError> {
                self.rules
                    .clone()
                    .map(|rules| RuleSet::try_from(rules).unwrap())
            }
        }

        impl Compositor for Ports {
            type CompositorError = PortError;
            type Session = OpenSession;

            fn try_open_session(&self) -> Result<Self::Session, Self::CompositorError> {
                self.session.clone().map(|session| {
                    let window_events = Mutex::new(VecDeque::from(session.window_events.clone()));
                    OpenSession {
                        session,
                        window_events,
                    }
                })
            }
        }

        impl HookQueue for Ports {
            type HookQueueError = PortError;

            fn try_enqueue_invocation(
                &self,
                invocation: Invocation,
            ) -> Result<(), Self::HookQueueError> {
                self.invocations.lock().unwrap().push(invocation);
                self.hook_error.clone().map_or(Ok(()), Err)
            }
        }

        impl Journal for Ports {
            fn record_entry(&self, severity: Severity, entry: &dyn fmt::Display) {
                let text = format!("{severity:?} {entry}");
                self.entries.lock().unwrap().push(text);
            }
        }

        impl WatchPorts for Ports {
            type Compositor = Self;
            type HookQueue = Self;
            type Journal = Self;
            type RuleSource = Self;

            fn compositor(&self) -> &Self::Compositor {
                self
            }

            fn hook_queue(&self) -> &Self::HookQueue {
                self
            }

            fn journal(&self) -> &Self::Journal {
                self
            }

            fn rule_source(&self) -> &Self::RuleSource {
                self
            }
        }

        impl Layer for OpenSession {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for OpenSession {}

        impl Port for OpenSession {}

        impl DrivenPort for OpenSession {}

        impl crate::compositor::session::Session for OpenSession {
            type SessionError = PortError;

            async fn try_read_open_windows(&self) -> Result<OpenWindows, Self::SessionError> {
                self.session.open_windows.clone()
            }

            async fn try_read_focused_window(&self) -> Result<Window, Self::SessionError> {
                self.session.focused_window.clone()
            }

            async fn try_receive_event(&self) -> Result<Reception, Self::SessionError> {
                match self.window_events.lock().unwrap().pop_front() {
                    Some(window_event) => Ok(Reception::Event { window_event }),
                    None => self.session.last_reception.clone(),
                }
            }
        }

        pub(super) fn rules_factory() -> Vec<Rule> {
            let occasions = [
                (Occasion::Creation, "creation"),
                (Occasion::Closure, "closure"),
                (Occasion::FocusGain, "focus_gain"),
                (Occasion::FocusLoss, "focus_loss"),
            ];
            let hooks = occasions.map(|(occasion, program)| {
                Hook::from((occasion, invocation_factory(program, &[])))
            });
            vec![rule_factory(Some("^kitty$"), None, &hooks)]
        }
    }

    mod helper {
        use super::*;

        type Outcome = Result<(), WatchError<fixture::PortError, fixture::PortError>>;

        pub(super) fn try_dispatch_watch(watch: &Watch<fixture::Ports>) -> Outcome {
            let runtime = Builder::new_current_thread().build().unwrap();
            let window_watch = WindowWatch::from(());
            runtime.block_on(watch.dispatch_command(window_watch))
        }

        pub(super) fn programs(watch: &Watch<fixture::Ports>) -> Vec<String> {
            let invocations = watch.watch_ports.invocations.lock().unwrap();
            Vec::from_iter(
                invocations
                    .iter()
                    .map(|invocation| String::from(invocation.program())),
            )
        }

        pub(super) fn entries(watch: &Watch<fixture::Ports>) -> Vec<String> {
            watch.watch_ports.entries.lock().unwrap().clone()
        }
    }

    #[test]
    fn every_event_enqueues_the_hooks_for_its_changes_in_order() {
        let window = window_factory("kitty", "~/");
        let window_creation = window_creation_factory("0x1", window.clone());
        let window_address = window_creation.window_address().clone();
        let session = fixture::Session {
            window_events: vec![
                WindowEvent::Creation { window_creation },
                WindowEvent::Focus { window },
                WindowEvent::Focus {
                    window: window_factory("firefox", "GitHub"),
                },
                WindowEvent::Closure { window_address },
            ],
            ..fixture::Session::default()
        };
        let watch = Watch::from(fixture::Ports::from((fixture::rules_factory(), session)));

        let outcome = helper::try_dispatch_watch(&watch);

        assert_eq!(outcome, Ok(()));
        assert_eq!(
            helper::programs(&watch),
            ["creation", "focus_gain", "focus_loss", "closure"]
        );
        assert_eq!(
            helper::entries(&watch),
            ["Information loaded rules count=1 config=config.toml"]
        );
    }

    #[test]
    fn the_windows_before_the_first_event_are_known() {
        let window = window_factory("kitty", "~/");
        let window_creation = window_creation_factory("0x1", window.clone());
        let window_address = window_creation.window_address().clone();
        let session = fixture::Session {
            open_windows: Ok([window_creation].into_iter().collect()),
            focused_window: Ok(window),
            window_events: vec![
                WindowEvent::Closure { window_address },
                WindowEvent::Focus {
                    window: window_factory("firefox", "GitHub"),
                },
            ],
            ..fixture::Session::default()
        };
        let watch = Watch::from(fixture::Ports::from((fixture::rules_factory(), session)));

        let outcome = helper::try_dispatch_watch(&watch);

        assert_eq!(outcome, Ok(()));
        assert_eq!(helper::programs(&watch), ["closure", "focus_loss"]);
    }

    #[test]
    fn a_desktop_that_is_not_readable_is_a_caution_and_starts_empty() {
        let window_address = WindowAddress::from(String::from("0x1"));
        let session = fixture::Session {
            open_windows: Err(fixture::PortError { text: "no windows" }),
            focused_window: Err(fixture::PortError { text: "no focus" }),
            window_events: vec![WindowEvent::Closure { window_address }],
            ..fixture::Session::default()
        };
        let watch = Watch::from(fixture::Ports::from((fixture::rules_factory(), session)));

        let outcome = helper::try_dispatch_watch(&watch);

        assert_eq!(outcome, Ok(()));
        assert!(helper::programs(&watch).is_empty());
        assert_eq!(
            helper::entries(&watch)[1..],
            ["Caution no windows", "Caution no focus"]
        );
    }

    #[test]
    fn a_full_hook_queue_is_a_caution() {
        let window = window_factory("kitty", "~/");
        let session = fixture::Session {
            window_events: vec![WindowEvent::Focus { window }],
            ..fixture::Session::default()
        };
        let mut watch_ports = fixture::Ports::from((fixture::rules_factory(), session));
        watch_ports.hook_error = Some(fixture::PortError {
            text: "the queue is full",
        });
        let watch = Watch::from(watch_ports);

        let outcome = helper::try_dispatch_watch(&watch);

        assert_eq!(outcome, Ok(()));
        assert_eq!(helper::entries(&watch)[1..], ["Caution the queue is full"]);
    }

    #[test]
    fn no_rules_end_the_watch_without_a_session() {
        let mut watch_ports = fixture::Ports::from((Vec::new(), fixture::Session::default()));
        watch_ports.session = Err(fixture::PortError {
            text: "no compositor",
        });
        let watch = Watch::from(watch_ports);

        let outcome = helper::try_dispatch_watch(&watch);

        assert_eq!(outcome, Ok(()));
        assert_eq!(
            helper::entries(&watch),
            [
                "Information loaded rules count=0 config=config.toml",
                "Caution no rules configured, nothing to do",
            ]
        );
    }

    #[test]
    fn a_universal_rule_is_a_caution() {
        let rules = vec![rule_factory(None, None, &[])];
        let watch_ports = fixture::Ports::from((rules, fixture::Session::default()));
        let watch = Watch::from(watch_ports);

        let outcome = helper::try_dispatch_watch(&watch);

        assert_eq!(outcome, Ok(()));
        assert_eq!(
            helper::entries(&watch),
            [
                "Caution rule with no class or title filter matches every window event",
                "Information loaded rules count=1 config=config.toml",
            ]
        );
    }

    #[test]
    fn rules_that_are_not_readable_are_an_error() {
        let mut watch_ports = fixture::Ports::from((Vec::new(), fixture::Session::default()));
        watch_ports.rules = Err(fixture::PortError { text: "no file" });
        let watch = Watch::from(watch_ports);

        let error = helper::try_dispatch_watch(&watch).unwrap_err();

        assert_eq!(error.to_string(), "the rules are not usable: no file");
    }

    #[test]
    fn a_compositor_that_is_not_reachable_is_an_error() {
        let session = fixture::Session::default();
        let mut watch_ports = fixture::Ports::from((fixture::rules_factory(), session));
        watch_ports.session = Err(fixture::PortError { text: "no socket" });
        let watch = Watch::from(watch_ports);

        let error = helper::try_dispatch_watch(&watch).unwrap_err();

        let expectation = "the compositor is not reachable: no socket";
        assert_eq!(error.to_string(), expectation);
    }

    #[test]
    fn an_event_that_is_not_readable_is_an_error() {
        let session = fixture::Session {
            last_reception: Err(fixture::PortError {
                text: "broken event",
            }),
            ..fixture::Session::default()
        };
        let watch = Watch::from(fixture::Ports::from((fixture::rules_factory(), session)));

        let error = helper::try_dispatch_watch(&watch).unwrap_err();

        let expectation = "the compositor is not reachable: broken event";
        assert_eq!(error.to_string(), expectation);
    }
}
