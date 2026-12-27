# The worker

`Worker` starts one invocation after the other and waits for each to exit, so a quick change of the focus
never floods the sockets of the compositor. A hook has the standard streams of hyprhook. The worker
records every start, every exit with an error and every program that does not start.
