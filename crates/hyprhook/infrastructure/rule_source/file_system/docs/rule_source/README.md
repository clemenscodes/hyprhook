# The source

`RuleSource` reads the file at a `ConfigurationPath`, parses it and compiles its patterns. A file that is
not readable, a text that is not valid and a pattern that is no regular expression are each a
`RuleSourceError` that names the path.
