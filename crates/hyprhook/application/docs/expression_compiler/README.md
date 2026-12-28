# The compiler of the expressions

`ExpressionCompiler` is the driven port that compiles the patterns of the rules into an `ExpressionSet`. A
pattern that is no regular expression is an error. The set is a driven port as well: for a text it yields
the `IndexSet`, the positions of the patterns that accept the text.
