# Roadmap

This document states the finished product and nothing else: no history, no progress and no dates.

## Goal

hyprhook runs commands on the events of the windows of Hyprland. A user states rules in one file. Each
rule selects windows by class and title and names a command for the creation, the closure, the gain of the
focus and the loss of the focus.

## Requirements

- The product ships for `x86_64-unknown-linux-gnu`.
- The configuration is one TOML file. A user writes it, or the NixOS module generates it.
- A change of a window costs one pass over its class and one over its title, however many rules there are.
- Hooks start one after the other and never block the events. A full queue drops a hook and reports it.
- A rule that matches every window is a caution, and a configuration without a rule ends the program with
  success.
- An error of the configuration names the file. An error of the compositor names what the program needs.
- The options `services.hyprhook` of the NixOS module and the fields of the configuration are stable.

## Approach

The family `crates/hyprhook` is the product.

| Layer | What it contains |
|---|---|
| `core` | the window, the invocation, the desktop and the rule |
| `application` | the watch over the windows and its ports |
| `infrastructure` | the adapters for the TOML file, Hyprland, the queue on tokio and the journal |
| `presentation` | the program `hyprhook` |
