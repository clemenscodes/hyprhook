# The outputs

Every output of the flake is a row of this table, and the gate `outputs` refuses a flake and a table
that do not state the same thing. A row whose name contains `<crate>` is a row for every crate under
`crates`. The kind `nixos` is a module of NixOS under `nixosModules`.

| Output | Kind | What it is |
|---|---|---|
| `<crate>` | check | the crate, built and tested |
| `coverage-<crate>` | check | the regions of the crate its tests reach |
| `gates` | check | every gate that judges the tree |
| `gates` | package | the program that judges the tree, the coverage and the message of a commit |
| `hyprhook` | package | the program, with its completions for bash, fish and zsh |
| `default` | package | the package `hyprhook` |
| `hyprhook` | nixos | the module `services.hyprhook` of NixOS |
| `default` | nixos | the module `hyprhook` of NixOS |
| `default` | shell | the dev shell `hyprhook` |
| `formatter` | formatter | the formatter of `nix fmt` |

A crate tagged `nostd` adds a row of its own, `compilation-web_assembly-<name of the crate>`.
