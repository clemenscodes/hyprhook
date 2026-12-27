# The queue of the hooks

`HookQueue` is the driven port that starts the invocations one after the other. It never blocks the watch:
a full queue drops the invocation and yields an error.
