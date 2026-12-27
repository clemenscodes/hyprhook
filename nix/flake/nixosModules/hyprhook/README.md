# hyprhook

The NixOS module `services.hyprhook`, which the flake offers as `nixosModules.hyprhook` and
`nixosModules.default`. It generates the TOML file from `services.hyprhook.rules`, leaves out every
field that is null or empty, and wraps the package so that it reads that file. The wrapped package is
`services.hyprhook.finalPackage`, and the module adds it to the packages of the system. Nothing starts
it: Hyprland does, through its `exec-once`.

The module receives `self`, because the package it installs by default is the one of this flake.
