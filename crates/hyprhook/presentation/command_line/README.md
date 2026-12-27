# hyprhook_presentation_command_line

The program `hyprhook`. It parses the command line, composes the adapters and starts the watch. Its tests reach a real service, so the
default filter of `.config/nextest.toml` leaves the crate out. They run with
`cargo nextest run --profile debug --ignore-default-filter -p hyprhook_presentation_command_line`.

## The book

- [The arguments](docs/arguments/README.md)
- [The adapters](docs/adapters/README.md)
- [The command line](docs/command_line/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
