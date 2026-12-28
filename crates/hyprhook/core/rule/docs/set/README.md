# The set of rules

`RuleSet` contains the rules in their order.

A `WindowMatch` is the occasion of a change, the positions of the rules whose pattern accepts the class of
the window, and the positions of those whose pattern accepts its title. The set is the policy for it: its
reaction is the invocations for that occasion from every rule at a position in both, in the order of the
rules.
