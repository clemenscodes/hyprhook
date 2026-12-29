pub mod ports;

mod error;
mod rule_automaton;
mod watch_report;

pub use error::WatchError;

use crate::compositor::Compositor;
use crate::compositor::session::Session;
use crate::compositor::session::reception::Reception;
use crate::expression_compiler::ExpressionCompiler;
use crate::hook_queue::HookQueue;
use crate::journal::Journal;
use crate::journal::severity::Severity;
use crate::record::invocation::InvocationRecord;
use crate::record::rule::pattern::PatternRecord;
use crate::rule_source::RuleSource;
use crate::window_watch::WindowWatch;
use domain_driven_design_application::application_service::ApplicationService;
use domain_driven_design_application::command::CommandHandler;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use hyprhook_core_desktop::Desktop;
use hyprhook_core_desktop::open_windows::OpenWindows;
use hyprhook_core_rule::set::RuleSet;
use hyprhook_core_rule::window_pattern::WindowPattern;
use hyprhook_core_window::Window;
use hyprhook_core_window::change::WindowChange;
use hyprhook_core_window::event::WindowEvent;
use ports::WatchPorts;
use rule_automaton::RuleAutomaton;
use std::error::Error;
use watch_report::WatchReport;

type CompositorError<WatchPortsType> = <<WatchPortsType as WatchPorts>::Compositor as Compositor>::CompositorError;

type ExpressionError<WatchPortsType> = <<WatchPortsType as WatchPorts>::ExpressionCompiler as ExpressionCompiler>::ExpressionError;

type PortsAutomaton<WatchPortsType> = RuleAutomaton<
    <<WatchPortsType as WatchPorts>::ExpressionCompiler as ExpressionCompiler>::ExpressionSet,
>;

type WatchPortsError<WatchPortsType> = WatchError<
    <<WatchPortsType as WatchPorts>::RuleSource as RuleSource>::RuleSourceError,
    ExpressionError<WatchPortsType>,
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
    fn try_load_rules(
        &self,
    ) -> Result<PortsAutomaton<WatchPortsType>, WatchPortsError<WatchPortsType>> {
        let rule_set_record = self
            .watch_ports
            .rule_source()
            .try_read_rules()
            .map_err(|error| WatchError::RuleSource { error })?;
        let rule_set = RuleSet::from(rule_set_record);
        let rule_automaton = self.try_compile_rules(rule_set)?;
        self.report_rule_set(rule_automaton.rule_set());
        Ok(rule_automaton)
    }

    fn try_compile_rules(
        &self,
        rule_set: RuleSet,
    ) -> Result<PortsAutomaton<WatchPortsType>, WatchPortsError<WatchPortsType>> {
        let expression_compiler = self.watch_ports.expression_compiler();
        let class_patterns = rule_set.window_patterns().map(WindowPattern::class_pattern);
        let class_records = Vec::from_iter(class_patterns.map(PatternRecord::from));
        let class_expressions = expression_compiler
            .try_compile_patterns(&class_records)
            .map_err(|error| {
                let source_text = self.watch_ports.rule_source().to_string();
                WatchError::ClassExpression { source_text, error }
            })?;
        let title_patterns = rule_set.window_patterns().map(WindowPattern::title_pattern);
        let title_records = Vec::from_iter(title_patterns.map(PatternRecord::from));
        let title_expressions = expression_compiler
            .try_compile_patterns(&title_records)
            .map_err(|error| {
                let source_text = self.watch_ports.rule_source().to_string();
                WatchError::TitleExpression { source_text, error }
            })?;
        let rule_automaton = RuleAutomaton::from((rule_set, class_expressions, title_expressions));
        Ok(rule_automaton)
    }

    fn report_rule_set(&self, rule_set: &RuleSet) {
        let rule_source = self.watch_ports.rule_source();
        let journal = self.watch_ports.journal();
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
    }

    fn resolve_outcome<Value: Default>(
        &self,
        outcome: Result<Value, CompositorError<WatchPortsType>>,
    ) -> Value {
        match outcome {
            Ok(value) => value,
            Err(error) => {
                self.report_caution(&error);
                Value::default()
            }
        }
    }

    fn report_caution(&self, error: &impl Error) {
        let journal = self.watch_ports.journal();
        journal.record_entry(Severity::Caution, error);
    }

    async fn read_desktop(
        &self,
        session: &<WatchPortsType::Compositor as Compositor>::Session,
    ) -> Desktop {
        let open_windows_outcome = session.try_read_open_windows().await;
        let open_window_records = self.resolve_outcome(open_windows_outcome);
        let open_windows = OpenWindows::from(open_window_records);
        let focused_window_outcome = session.try_read_focused_window().await;
        let window_record = self.resolve_outcome(focused_window_outcome);
        let focused_window = Window::from(window_record);
        Desktop::from((open_windows, focused_window))
    }

    fn enqueue_reaction(
        &self,
        rule_automaton: &PortsAutomaton<WatchPortsType>,
        window_change: &WindowChange,
    ) {
        let hook_queue = self.watch_ports.hook_queue();
        for invocation in rule_automaton.select_invocations(window_change) {
            let invocation_record = InvocationRecord::from(&invocation);
            if let Err(error) = hook_queue.try_enqueue_invocation(invocation_record) {
                self.report_caution(&error);
            }
        }
    }

    async fn try_receive_events(
        &self,
        rule_automaton: PortsAutomaton<WatchPortsType>,
    ) -> Result<(), CompositorError<WatchPortsType>> {
        let session = self.watch_ports.compositor().try_open_session()?;
        let mut desktop = self.read_desktop(&session).await;
        while let Reception::Event { event_record } = session.try_receive_event().await? {
            let window_event = WindowEvent::from(event_record);
            let transition = desktop.receive_event(window_event);
            for window_change in transition.window_changes() {
                self.enqueue_reaction(&rule_automaton, window_change);
            }
            desktop = Desktop::from(transition);
        }
        Ok(())
    }

    async fn try_watch_windows(&self) -> Result<(), WatchPortsError<WatchPortsType>> {
        let rule_automaton = self.try_load_rules()?;
        if rule_automaton.rule_set().rule_count() == 0 {
            let watch_report: WatchReport<'_, WatchPortsType::RuleSource> = WatchReport::RuleAbsence;
            let journal = self.watch_ports.journal();
            journal.record_entry(Severity::Caution, &watch_report);
            return Ok(());
        }
        self.try_receive_events(rule_automaton)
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
    use crate::record::invocation::tests::fixture::invocation_record_factory;
    use crate::record::rule::RuleRecord;
    use crate::record::rule::hook::HookRecord;
    use crate::record::rule::hook::occasion::OccasionRecord;
    use crate::record::window::creation::CreationRecord;
    use crate::record::window::event::EventRecord;
    use crate::record::window::tests::fixture::window_record_factory;
    use tokio::runtime::Builder;

    mod fixture {
        use super::*;
        use crate::expression_compiler::expression_set::ExpressionSet;
        use crate::expression_compiler::expression_set::index_set::IndexSet;
        use crate::record::rule::set::RuleSetRecord;
        use crate::record::window::WindowRecord;
        use crate::record::window::open_windows::OpenWindowRecords;
        use domain_driven_design_application::adapter::Adapter;
        use domain_driven_design_application::layer::InfrastructureLayer;
        use domain_driven_design_application::port::{DrivenPort, Port};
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
            pub(super) open_windows: Result<OpenWindowRecords, PortError>,
            pub(super) focused_window: Result<WindowRecord, PortError>,
            pub(super) event_records: Vec<EventRecord>,
            pub(super) last_reception: Result<Reception, PortError>,
        }

        impl Default for Session {
            fn default() -> Self {
                Self {
                    open_windows: Ok(OpenWindowRecords::default()),
                    focused_window: Ok(WindowRecord::default()),
                    event_records: Vec::new(),
                    last_reception: Ok(Reception::SessionEnd),
                }
            }
        }

        #[derive(Debug)]
        pub(super) struct OpenSession {
            session: Session,
            event_records: Mutex<VecDeque<EventRecord>>,
        }

        #[derive(Debug)]
        pub(super) struct Ports {
            pub(super) rules: Result<Vec<RuleRecord>, PortError>,
            pub(super) session: Result<Session, PortError>,
            pub(super) expression_error: Option<(&'static str, PortError)>,
            pub(super) hook_error: Option<PortError>,
            pub(super) invocations: Mutex<Vec<InvocationRecord>>,
            pub(super) entries: Mutex<Vec<String>>,
        }

        impl From<(Vec<RuleRecord>, Session)> for Ports {
            fn from((rules, session): (Vec<RuleRecord>, Session)) -> Self {
                Self {
                    rules: Ok(rules),
                    session: Ok(session),
                    expression_error: None,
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

            fn try_read_rules(&self) -> Result<RuleSetRecord, Self::RuleSourceError> {
                self.rules.clone().map(RuleSetRecord::from_iter)
            }
        }

        #[derive(Clone, Debug)]
        pub(super) struct TextSet {
            pattern_records: Vec<PatternRecord>,
        }

        impl Layer for TextSet {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for TextSet {}

        impl Port for TextSet {}

        impl DrivenPort for TextSet {}

        impl ExpressionSet for TextSet {
            fn match_text(&self, text: &str) -> IndexSet {
                let expression = PatternRecord::from(Some(String::from(text)));
                let text_records = [expression, PatternRecord::Universe];
                self.pattern_records
                    .iter()
                    .enumerate()
                    .filter(|(_, pattern_record)| text_records.contains(pattern_record))
                    .map(|(index, _)| index)
                    .collect()
            }
        }

        impl ExpressionCompiler for Ports {
            type ExpressionError = PortError;
            type ExpressionSet = TextSet;

            fn try_compile_patterns(
                &self,
                pattern_records: &[PatternRecord],
            ) -> Result<Self::ExpressionSet, Self::ExpressionError> {
                let pattern_records = pattern_records.to_vec();
                match &self.expression_error {
                    Some((text, error))
                        if pattern_records
                            .contains(&PatternRecord::from(Some(String::from(*text)))) => {
                        Err(error.clone())
                    }
                    _ => Ok(TextSet { pattern_records }),
                }
            }
        }

        impl Compositor for Ports {
            type CompositorError = PortError;
            type Session = OpenSession;

            fn try_open_session(&self) -> Result<Self::Session, Self::CompositorError> {
                self.session.clone().map(|session| {
                    let event_records = Mutex::new(VecDeque::from(session.event_records.clone()));
                    OpenSession {
                        session,
                        event_records,
                    }
                })
            }
        }

        impl HookQueue for Ports {
            type HookQueueError = PortError;

            fn try_enqueue_invocation(
                &self,
                invocation_record: InvocationRecord,
            ) -> Result<(), Self::HookQueueError> {
                self.invocations.lock().unwrap().push(invocation_record);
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
            type ExpressionCompiler = Self;
            type HookQueue = Self;
            type Journal = Self;
            type RuleSource = Self;

            fn compositor(&self) -> &Self::Compositor {
                self
            }

            fn expression_compiler(&self) -> &Self::ExpressionCompiler {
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

            async fn try_read_open_windows(&self) -> Result<OpenWindowRecords, Self::SessionError> {
                self.session.open_windows.clone()
            }

            async fn try_read_focused_window(&self) -> Result<WindowRecord, Self::SessionError> {
                self.session.focused_window.clone()
            }

            async fn try_receive_event(&self) -> Result<Reception, Self::SessionError> {
                match self.event_records.lock().unwrap().pop_front() {
                    Some(event_record) => Ok(Reception::Event { event_record }),
                    None => self.session.last_reception.clone(),
                }
            }
        }

        pub(super) fn rule_record_factory(
            class_expression: Option<&str>,
            title_expression: Option<&str>,
        ) -> RuleRecord {
            let occasions = [
                (OccasionRecord::Creation, "creation"),
                (OccasionRecord::Closure, "closure"),
                (OccasionRecord::FocusGain, "focus_gain"),
                (OccasionRecord::FocusLoss, "focus_loss"),
            ];
            let hook_records = occasions.map(|(occasion_record, program)| {
                HookRecord::from((occasion_record, invocation_record_factory(program, &[])))
            });
            let class_record = PatternRecord::from(class_expression.map(String::from));
            let title_record = PatternRecord::from(title_expression.map(String::from));
            RuleRecord::from((class_record, title_record, hook_records.to_vec()))
        }

        pub(super) fn rules_factory() -> Vec<RuleRecord> {
            vec![rule_record_factory(Some("kitty"), None)]
        }
    }

    mod helper {
        use super::*;

        type Outcome = Result<
            (),
            WatchError<fixture::PortError, fixture::PortError, fixture::PortError>,
        >;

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
        let window_record = window_record_factory("kitty", "~/");
        let address_text = String::from("0x1");
        let creation_record = CreationRecord::from((address_text.clone(), window_record.clone()));
        let session = fixture::Session {
            event_records: vec![
                EventRecord::Creation { creation_record },
                EventRecord::Focus { window_record },
                EventRecord::Focus {
                    window_record: window_record_factory("firefox", "GitHub"),
                },
                EventRecord::Closure { address_text },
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
        let window_record = window_record_factory("kitty", "~/");
        let address_texts = ["0x1", "0x2"].map(String::from);
        let creation_records = address_texts
            .clone()
            .map(|address_text| CreationRecord::from((address_text, window_record.clone())));
        let [first_address, last_address] = address_texts;
        let session = fixture::Session {
            open_windows: Ok(creation_records.into_iter().collect()),
            focused_window: Ok(window_record),
            event_records: vec![
                EventRecord::Closure {
                    address_text: first_address,
                },
                EventRecord::Closure {
                    address_text: last_address,
                },
                EventRecord::Focus {
                    window_record: window_record_factory("firefox", "GitHub"),
                },
            ],
            ..fixture::Session::default()
        };
        let watch = Watch::from(fixture::Ports::from((fixture::rules_factory(), session)));

        let outcome = helper::try_dispatch_watch(&watch);

        assert_eq!(outcome, Ok(()));
        assert_eq!(
            helper::programs(&watch),
            ["closure", "closure", "focus_loss"]
        );
    }

    #[test]
    fn a_desktop_that_is_not_readable_is_a_caution_and_starts_empty() {
        let address_text = String::from("0x1");
        let session = fixture::Session {
            open_windows: Err(fixture::PortError { text: "no windows" }),
            focused_window: Err(fixture::PortError { text: "no focus" }),
            event_records: vec![EventRecord::Closure { address_text }],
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
        let window_record = window_record_factory("kitty", "~/");
        let session = fixture::Session {
            event_records: vec![EventRecord::Focus { window_record }],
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
        let rules = vec![fixture::rule_record_factory(None, None)];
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

    #[test]
    fn a_rule_selects_its_hooks_where_its_class_and_its_title_match() {
        let window_records = [
            ("kitty", "~/", 1),
            ("kitty", "vim", 0),
            ("firefox", "~/", 0),
            ("firefox", "GitHub", 0),
        ];

        for (class_text, title_text, program_count) in window_records {
            let window_record = window_record_factory(class_text, title_text);
            let session = fixture::Session {
                event_records: vec![EventRecord::Focus { window_record }],
                ..fixture::Session::default()
            };
            let rules = vec![fixture::rule_record_factory(Some("kitty"), Some("~/"))];
            let watch = Watch::from(fixture::Ports::from((rules, session)));

            let outcome = helper::try_dispatch_watch(&watch);

            assert_eq!(outcome, Ok(()));
            assert_eq!(helper::programs(&watch).len(), program_count);
        }
    }

    #[test]
    fn every_matching_rule_selects_its_own_hook() {
        let expectations = [
            ("kitty", "~/", vec!["class", "universe"]),
            ("firefox", "GitHub", vec!["title", "universe"]),
            ("kitty", "GitHub", vec!["class", "title", "universe"]),
            ("steam", "", vec!["universe"]),
        ];

        for (class_text, title_text, programs) in expectations {
            let window_record = window_record_factory(class_text, title_text);
            let creation_record = CreationRecord::from((String::from("0x1"), window_record));
            let session = fixture::Session {
                event_records: vec![EventRecord::Creation { creation_record }],
                ..fixture::Session::default()
            };
            let rules = [
                (Some("kitty"), None, "class"),
                (None, Some("GitHub"), "title"),
                (None, None, "universe"),
            ]
            .map(|(class_expression, title_expression, program)| {
                let class_record = PatternRecord::from(class_expression.map(String::from));
                let title_record = PatternRecord::from(title_expression.map(String::from));
                let invocation_record = invocation_record_factory(program, &[]);
                let hook_record = HookRecord::from((OccasionRecord::Creation, invocation_record));
                RuleRecord::from((class_record, title_record, vec![hook_record]))
            });
            let watch = Watch::from(fixture::Ports::from((rules.to_vec(), session)));

            let outcome = helper::try_dispatch_watch(&watch);

            assert_eq!(outcome, Ok(()));
            assert_eq!(helper::programs(&watch), programs);
        }
    }

    #[test]
    fn an_expression_that_does_not_compile_is_an_error() {
        let expectations = [
            (
                "kitty",
                "the rules are not usable: invalid regex in config config.toml: the class of a rule is no valid regex: no expression",
            ),
            (
                "~/",
                "the rules are not usable: invalid regex in config config.toml: the title of a rule is no valid regex: no expression",
            ),
        ];

        for (text, expectation) in expectations {
            let rules = vec![fixture::rule_record_factory(Some("kitty"), Some("~/"))];
            let mut watch_ports = fixture::Ports::from((rules, fixture::Session::default()));
            let port_error = fixture::PortError {
                text: "no expression",
            };
            watch_ports.expression_error = Some((text, port_error));
            let watch = Watch::from(watch_ports);

            let error = helper::try_dispatch_watch(&watch).unwrap_err();

            assert_eq!(error.to_string(), expectation);
            assert!(helper::entries(&watch).is_empty());
        }
    }
}
