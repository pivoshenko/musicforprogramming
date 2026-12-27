# Daemon Lifecycle

The player keeps playing when the interface closes: ctrl+c only detaches, `q` and `mfp shutdown` stop the daemon, and any client starts the daemon when nothing is listening. Every subcommand reports its outcome through a fixed exit code.

## Sub-Features

- `life-detach` leaves the interface with ctrl+c and the daemon keeps running
- `life-quit` quits with `q`, which shuts the daemon down
- `life-shutdown` stops the daemon with `mfp shutdown`
- `life-autostart` starts `mfp-daemon` from the first client when nothing is listening
- `life-race` makes a second daemon started against a live socket give way and exit quietly
- `life-exit-codes` maps outcomes to `0` ok, `1` rejected, `2` usage, `3` unreachable

## How to Get to It (User POV)

- Press ctrl+c or `q` in the interface
- Run `mfp shutdown`
- Run any `mfp` command, or `mfp` alone, with no daemon running

## Driving It With mfp-verify

Preconditions:

- A fresh `$V up $R` and a passing `$V doctor $R`

- **Detach.** Run `$V tui $R detach 'wait=// Episodes' snap=open`. The helper ends with ctrl+c and logs `exit: 0`; `$V doctor $R` still passes with the same PID
- **Quit.** Run `$V tui $R quit 'wait=// Episodes' keys=q`. The log shows `exit: 0`; `$V doctor $R` now fails `daemon alive`, `socket accepts`, `status --json exits 0` and `catalog non-empty`, and `/tmp/mfp-verify-$R/` is empty
- **Unreachable.** With the daemon still stopped, run `(eval "$($V env $R)"; MFP_DAEMON=/nonexistent target/debug/mfp status; echo rc=$?)`. It prints `The daemon is unreachable: Cannot start /nonexistent: No such file or directory (os error 2); see <daemon.log>` and `rc=3`. The same with `status --json` prints `{"error":"Cannot start /nonexistent: ...","unreachable":true}` on stdout, also `rc=3`
- **Autostart.** Run `$V cli $R auto -- status --json`. Exit `0`: the client started a new `mfp-daemon` from `MFP_DAEMON`, and `lsof -t /tmp/mfp-verify-$R/daemon.sock` (or `fuser /tmp/mfp-verify-$R/daemon.sock` where `lsof` is missing) names a PID different from `instance/daemon.pid`
- **Race.** With the autostarted daemon listening, run `(eval "$($V env $R)"; target/debug/mfp-daemon; echo rc=$?)`. It prints `rc=0` at once and nothing else, `daemon.log` gains no lines, and the same holder command names the same PID as before
- **Usage and rejection.** Run `$V cli $R usage -- seek banana` (exit `2`, decided before any connection) and `$V cli $R reject -- play no-such-episode` (exit `1`, `No episode with identifier no-such-episode`)
- **Shutdown.** Run `$V cli $R stop -- shutdown`. Exit `0`, stdout `Shutting down.`, and `/tmp/mfp-verify-$R/` is empty within a second
- **Proof.** The `detach.log` and `quit.log` transcripts, the doctor output before and after the quit, the unreachable and race output, and the `auto`, `usage`, `reject` and `stop` records

## Gotchas

- An autostarted daemon is not the PID in `instance/daemon.pid`, so `doctor` fails `daemon alive` after the autostart step. `down` still stops it through `mfp shutdown` on the run's socket; run `down` before reusing the run id
- `mfp-verify tui` refuses to open with no daemon listening, so autostart is proven from the CLI
- Any `cli` step that connects autostarts a daemon when none is listening, so the unreachable check has to come before the next connecting command
- A healthy start writes nothing to `daemon.log` (no `RUST_LOG` is set), so an empty log is not a failure
- A daemon that finds the socket already live gives way: it exits `0` and logs nothing. Never start a client before `up` prints `READY`, because the client autostarts its own daemon and the one `up` started can be the one that gives way: `up` then fails with `mfp-daemon exited with 0`, or reports `READY` with a dead PID that `doctor` catches
- `idle_timeout_secs` is unset by default, so a daemon never exits on its own; a leftover run keeps its daemon until `down`
- Run `doctor` a moment after `q`: straight after the interface exits the daemon can still be shutting down, so `daemon alive` and `socket accepts` may still read `ok` and flip to FAIL a second later
- With no `lsof` (common on minimal Linux), `doctor` skips its `socket owned by that pid` line and `down` finds only the recorded PID; the `fuser` and `ss -xlp` equivalents give the same holder PID
