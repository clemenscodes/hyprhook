# The journal

`Journal` prints the entries of the target `hyprhook` from the severity information upward. The variable
`RUST_LOG` replaces that directive. A directive that is not valid is a caution in the journal, and the
standard directive applies.

The journal has its own dispatcher and installs none for the process.
