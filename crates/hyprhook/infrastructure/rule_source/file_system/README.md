# hyprhook_infrastructure_rule_source_file_system

The adapter of the port `RuleSource` that reads the rules from a TOML file. Its tests reach a real service, so the
default filter of `.config/nextest.toml` leaves the crate out. They run with
`cargo nextest run --profile debug --ignore-default-filter -p hyprhook_infrastructure_rule_source_file_system`.

## The book

- [The source](docs/rule_source/README.md)
- [The path](docs/configuration_path/README.md)
- [The document](docs/document/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
