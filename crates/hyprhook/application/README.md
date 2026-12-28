# hyprhook_application

The use case of hyprhook: the watch over the windows. `watch::Watch` is the application service, and it
handles the command `window_watch::WindowWatch`. The crate declares every driven port the watch needs,
and the adapters below `crates/hyprhook/infrastructure` fill them. Its tests run with
`cargo nextest run --profile debug -p hyprhook_application`.

## The book

- [The watch](docs/watch/README.md)
- [The command](docs/window_watch/README.md)
- [The source of the rules](docs/rule_source/README.md)
- [The compositor](docs/compositor/README.md)
- [The compiler of the expressions](docs/expression_compiler/README.md)
- [The queue of the hooks](docs/hook_queue/README.md)
- [The journal](docs/journal/README.md)
- [The records](docs/record/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
