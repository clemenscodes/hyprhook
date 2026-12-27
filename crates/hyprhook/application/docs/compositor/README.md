# The compositor

`Compositor` is the driven port that opens a `Session`. A session reads the open windows and the focused
window, and it receives one `Reception` after the other: an event of a window, or the end of the session.
