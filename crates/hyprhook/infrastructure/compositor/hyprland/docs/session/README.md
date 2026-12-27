# The session

`Session` asks the first socket for the open windows and for the focused window. The second socket streams
the events. A `Listener` owns that stream on a task of its own and answers one request of the session after
the other. It passes over every event that is about no window. A stream that closes is the end of the
session.
