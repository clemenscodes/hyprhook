# The watch

`Watch` reads the rules and reports their count. Without a rule it ends at once with success. With rules
it opens a session with the compositor, reads the open windows and the focused window, and then answers
every event until the session ends.

For every change of an event it adds the invocations of the rules to the queue of the hooks. A snapshot
that is not readable and an invocation the queue drops are cautions in the journal, and the watch goes on.
Rules or events that are not readable end the watch with a `WatchError`.

`WatchPorts` is the set of the ports. A composition implements it and names an adapter for each.
