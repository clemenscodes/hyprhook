# The document

Every table `[[rule]]` is one rule. All of its fields are optional.

| Field | What it states |
|---|---|
| `class` | the regular expression for the class of a window |
| `title` | the regular expression for the title of a window |
| `on_open` | the command for the creation of a window |
| `on_close` | the command for the closure of a window |
| `on_focus` | the command for the gain of the focus |
| `on_unfocus` | the command for the loss of the focus |

A command is a list: its first entry is the program, the rest are the arguments. An empty list is no
hook.
