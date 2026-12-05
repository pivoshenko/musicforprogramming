# Favourites

A user marks the selected episode as a favourite with one key, sees a `*` on its row, and finds it still marked after leaving and reopening the player, because the daemon stores it.

## Sub-Features

- `fav-add` marks the selected episode with `f`
- `fav-remove` unmarks it with `f` again
- `fav-persist` keeps the mark across interface sessions and in `state.json`

## How to Get to It (User POV)

- Press `f` on an episode in the interface's episode list
- There is no subcommand to change a favourite; `mfp status --json` reports them in `favourites`

## Driving It With mfp-verify

Preconditions:

- A fresh `$V up $R`, so `favourites` is empty
- `$V cli $R fav-0 -- status --json` shows `"favourites":[]`

- **Add.** Run `$V tui $R fav-add 'wait=// Episodes' 'wait=Nothing loaded' snap=before keys=f 'rx=^.>\s+\d+ .+\*\s+\d+:\d+' snap=after`. The selected row gains `*` before its duration
- **Second view.** Run `$V cli $R fav-1 -- status --json`. `favourites` holds the selected episode's slug (the first slug of `mfp list` for the default selection), and `instance/state/state.json` lists it under `favourites`
- **Persist.** Run `$V tui $R fav-reopen 'wait=// Episodes' 'rx=^.>\s+\d+ .+\*\s+\d+:\d+' snap=reopened`. A new interface session shows the mark straight away
- **Remove.** Run `$V tui $R fav-remove 'wait=// Episodes' 'rx=^.>\s+\d+ .+\*\s+\d+:\d+' keys=f 'gone=*' snap=after`, then `$V cli $R fav-2 -- status --json`. The `*` is gone and `favourites` is empty again
- **Proof.** The `fav-add-before`/`fav-add-after` pair, the three `fav-*` CLI records, and `final-state.json` after `down`

## Gotchas

- `gone=*` is only safe when nothing else on screen has an asterisk; a track title containing `*` makes it hang. Use a regex on the selected row instead when the listing has one
- The mark is drawn from the daemon's snapshot, not from the key press. A `*` that never appears means the daemon rejected or never saw the command, so check `final-daemon.log`
- Favourites survive `mfp shutdown` because they live in `state.json`; a fresh run id starts with none
