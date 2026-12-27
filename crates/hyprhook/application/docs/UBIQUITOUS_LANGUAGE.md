# The ubiquitous language

| Word | What it means |
|---|---|
| Caution | The severity of an entry about a problem the program survives. |
| Compositor | The driven port to the compositor that owns the windows. |
| Compositor Error | The error of the compositor or of its session. |
| Enqueue Invocation | Add an invocation to the queue of the hooks. |
| Enqueue Reaction | Add every invocation the rules select for a change to the queue of the hooks. |
| Entry | One message in the journal. |
| Hook Queue | The driven port that starts the invocations one after the other. |
| Hook Queue Error | The error of a queue that drops an invocation. |
| Hyprhook Application | The crate hyprhook_application, the watch over the windows and its ports. |
| Information | The severity of an entry about the normal course. |
| Journal | The driven port that records what the program reports. |
| Load Rule Set | Read the rules and report their count. |
| Open Session | Open a session with the compositor. |
| Read Desktop | Read the open windows and the focused window of a session. |
| Read Focused Window | Read the window that has the focus. |
| Read Open Windows | Read every open window. |
| Read Rule Set | Read the rules from their source. |
| Receive Events | Answer every event of a session until its end. |
| Reception | What a session receives: an event of a window or its end. |
| Record Caution | Add an error to the journal as a caution. |
| Record Entry | Add an entry to the journal. |
| Resolve Outcome | Turn an error into a warning and a default value. |
| Rule Absence | The report of a configuration without a rule. |
| Rule Source | The driven port that reads the rules. |
| Rule Source Error | The error of a source whose rules are not usable. |
| Rule Source Type | The type of the adapter that reads the rules. |
| Session | The driven port of one connection to the compositor. |
| Session End | The end of a session, after which it has no event. |
| Session Error | The error of a session. |
| Severity | How grave an entry in the journal is. |
| Universal Rule | A rule whose patterns match every window, and the report about it. |
| Value | The value an outcome yields. |
| Watch | The application service that starts the hooks for every change of a window. |
| Watch Error | The error that ends the watch. |
| Watch Port | A driven port the watch needs. |
| Watch Report | What the watch reports about the rules. |
| Watch Windows | Read the rules and answer every event of the compositor. |
| Window Watch | The command that starts the watch. |
