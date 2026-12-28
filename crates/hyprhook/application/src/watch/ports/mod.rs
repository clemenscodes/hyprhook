use crate::compositor::Compositor;
use crate::expression_compiler::ExpressionCompiler;
use crate::hook_queue::HookQueue;
use crate::journal::Journal;
use crate::rule_source::RuleSource;

pub trait WatchPorts {
    type Compositor: Compositor + Send + Sync;
    type ExpressionCompiler: ExpressionCompiler + Send + Sync;
    type HookQueue: HookQueue + Send + Sync;
    type Journal: Journal + Send + Sync;
    type RuleSource: RuleSource + Send + Sync;

    fn compositor(&self) -> &Self::Compositor;

    fn expression_compiler(&self) -> &Self::ExpressionCompiler;

    fn hook_queue(&self) -> &Self::HookQueue;

    fn journal(&self) -> &Self::Journal;

    fn rule_source(&self) -> &Self::RuleSource;
}
