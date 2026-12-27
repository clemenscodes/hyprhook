# hyprhook_infrastructure_compositor_hyprland

The adapter of the port `Compositor` for Hyprland, over the two sockets of an instance. Its tests reach a real service, so the
default filter of `.config/nextest.toml` leaves the crate out. They run with
`cargo nextest run --profile debug --ignore-default-filter -p hyprhook_infrastructure_compositor_hyprland`.

## The book

- [The compositor](docs/compositor/README.md)
- [The session](docs/session/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
