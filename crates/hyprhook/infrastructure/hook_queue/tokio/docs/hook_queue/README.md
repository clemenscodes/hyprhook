# The queue

`HookQueue` adds an invocation to a queue of a fixed capacity and returns at once. A full queue drops the
invocation with a `HookQueueError` that names its program.
