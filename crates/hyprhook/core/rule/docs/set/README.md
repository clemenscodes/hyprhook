# The set of rules

`RuleSet` contains the rules in their order. It compiles the patterns of every class into one automaton
and those of every title into another, so a change costs one pass over the class and one over the title,
however many rules there are.

It is the policy for a `WindowChange`: its reaction is the invocations of every rule that matches, in the
order of the rules. A pattern that is no regular expression is a `RuleSetError`.
