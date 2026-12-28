# The watch

`Watch` reads the rules, compiles their patterns and reports their count. Without a rule it ends at once with success. With rules
it opens a session with the compositor, reads the open windows and the focused window, and then answers
every event until the session ends.

For every change of an event it matches the class and the title of the window against the compiled
patterns, and it adds the invocations of the rules that match to the queue of the hooks. A snapshot
that is not readable and an invocation the queue drops are cautions in the journal, and the watch goes on.
Rules or events that are not readable and a pattern that is no regular expression end the watch with a `WatchError`.

`WatchPorts` is the set of the ports. A composition implements it and names an adapter for each.
