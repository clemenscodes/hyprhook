# hyprhook_infrastructure_hook_queue_tokio

The adapter of the port `HookQueue` that starts the hooks on a runtime of tokio. Its tests reach a real service, so the
default filter of `.config/nextest.toml` leaves the crate out. They run with
`cargo nextest run --profile debug --ignore-default-filter -p hyprhook_infrastructure_hook_queue_tokio`.

## The book

- [The queue](docs/hook_queue/README.md)
- [The worker](docs/worker/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
