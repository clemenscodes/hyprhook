# The ubiquitous language

| Word | What it means |
|---|---|
| Address Text | The text of the address of a window, as the compositor names it. |
| Caution | The severity of an entry about a problem the program survives. |
| Class Expression | The compiled patterns for the classes, and the error of one of them. |
| Class Match | The positions of the rules whose expression accepts a class. |
| Class Record | The record of the pattern for the class of a window. |
| Class Text | The text of the class of a window. |
| Compile Patterns | Turn the patterns of the rules into a set of expressions. |
| Compile Rules | Turn the patterns of every rule into the automaton of the rules. |
| Compositor | The driven port to the compositor that owns the windows. |
| Compositor Error | The error of the compositor or of its session. |
| Creation Record | The creation of a window in the language of the application: its address and its window. |
| Enqueue Invocation | Add an invocation to the queue of the hooks. |
| Enqueue Reaction | Add every invocation the rules select for a change to the queue of the hooks. |
| Entry | One message in the journal. |
| Event Record | An event about a window in the language of the application. |
| Expression Compiler | The driven port that compiles the patterns of the rules. |
| Expression Error | The error of a pattern that is no regular expression. |
| Expression Set | The driven port of the compiled patterns, which answers which of them accept a text. |
| Expression Set Type | The type of the adapter that contains the compiled patterns. |
| Hook Queue | The driven port that starts the invocations one after the other. |
| Hook Queue Error | The error of a queue that drops an invocation. |
| Hook Record | A hook in the language of the application: its occasion and its invocation. |
| Hyprhook Application | The crate hyprhook_application, the watch over the windows and its ports. |
| Index | The position of a pattern among those compiled with it. |
| Index Set | The positions of the patterns that accept a text. |
| Information | The severity of an entry about the normal course. |
| Invocation Record | An invocation in the language of the application: its program and its arguments. |
| Journal | The driven port that records what the program reports. |
| Load Rules | Read the rules, compile them and report their count. |
| Match Text | Compute the positions of the patterns that accept a text. |
| Occasion Record | The kind of a change of a window in the language of the application. |
| Open Session | Open a session with the compositor. |
| Open Window Record | The records of every open window. |
| Pattern Record | A pattern in the language of the application: an expression or the universe. |
| Ports Automaton | The automaton of the rules over the adapters of the ports. |
| Read Desktop | Read the open windows and the focused window of a session. |
| Read Focused Window | Read the window that has the focus. |
| Read Open Windows | Read every open window. |
| Read Rules | Read the rules from their source. |
| Receive Events | Answer every event of a session until its end. |
| Reception | What a session receives: an event of a window or its end. |
| Record | A value in the language of the application, which crosses a port. |
| Record Entry | Add an entry to the journal. |
| Report Caution | Add an error to the journal as a caution. |
| Report Rule Set | Report the rules of a set to the journal. |
| Resolve Outcome | Turn an error into a warning and a default value. |
| Rule Absence | The report of a configuration without a rule. |
| Rule Automaton | The rules with their compiled patterns for the classes and for the titles. |
| Rule Record | A rule in the language of the application: its patterns and its hooks. |
| Rule Set Record | The records of every rule in their order. |
| Rule Source | The driven port that reads the rules. |
| Rule Source Error | The error of a source whose rules are not usable. |
| Rule Source Type | The type of the adapter that reads the rules. |
| Select Invocations | Compute the invocations of the rules that match the window of a change. |
| Session | The driven port of one connection to the compositor. |
| Session End | The end of a session, after which it has no event. |
| Session Error | The error of a session. |
| Severity | How grave an entry in the journal is. |
| Source Text | The text that names where the rules come from. |
| Title Expression | The compiled patterns for the titles, and the error of one of them. |
| Title Match | The positions of the rules whose expression accepts a title. |
| Title Record | The record of the pattern for the title of a window. |
| Title Text | The text of the title of a window. |
| Universal Rule | A rule whose patterns match every window, and the report about it. |
| Value | The value an outcome yields. |
| Watch | The application service that starts the hooks for every change of a window. |
| Watch Error | The error that ends the watch. |
| Watch Port | A driven port the watch needs. |
| Watch Report | What the watch reports about the rules. |
| Watch Windows | Read the rules and answer every event of the compositor. |
| Window Record | A window in the language of the application: its class and its title. |
| Window Watch | The command that starts the watch. |
