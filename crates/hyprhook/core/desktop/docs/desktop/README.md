# The desktop

`Desktop` contains the open windows and the focused window. `receive_event` consumes a desktop and an
event and yields the transition to the next one.

- A creation adds the window and is a change of that window.
- A closure removes the window. The change contains the class and the title from its creation, because
  the event of a closure names only an address. An unknown address is no change.
- A focus is two changes: first the loss of the focus for the window before, then the gain for the
  window after. Both happen even where the two windows are equal.
