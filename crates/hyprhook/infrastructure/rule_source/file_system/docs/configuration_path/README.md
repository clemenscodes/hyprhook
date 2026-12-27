# The path

A user names an explicit path, or the program reads the standard path
`$XDG_CONFIG_HOME/hyprhook/config.toml`, with `$HOME/.config` where `XDG_CONFIG_HOME` is not set. An absent
file is an error at an explicit path and an empty configuration at the standard path.
