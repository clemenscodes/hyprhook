# The records

A record is a value that crosses a port. The records mirror the values of the core, and the application
translates between the two, so no adapter knows the core.

- `WindowRecord` is a window, `CreationRecord` a window with its address, `EventRecord` an event about a
  window and `OpenWindowRecords` every open window.
- `RuleRecord` is a rule with its `PatternRecord` for the class and for the title and its `HookRecord`s.
  `RuleSetRecord` contains the rules in their order.
- `InvocationRecord` is a program and its arguments.
