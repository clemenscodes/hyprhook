# The compiler

`ExpressionCompiler` compiles every pattern as a regular expression without implicit anchors. The
universe becomes the expression that matches every text, a text with line breaks included. A pattern
that is no regular expression is an `ExpressionError`, whose text shows where the expression breaks.
