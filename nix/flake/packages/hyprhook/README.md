# hyprhook

The program `hyprhook` of the crate `crates/hyprhook/presentation/command_line`, the package `hyprhook`
and the package `default` of the flake. crane builds it from the paths `nix/lib/crate_paths` derives for
that crate, without its symbols. The package installs the completions for bash, fish and zsh, which the
program prints itself.

```
nix build .#hyprhook
./result/bin/hyprhook --help
```
