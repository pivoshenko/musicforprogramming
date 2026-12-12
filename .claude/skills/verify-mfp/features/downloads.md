# Downloads

A user saves an episode for offline play, watches it progress, cancels it while it runs, and deletes the local copy, from keys or subcommands. A finished download is played from disk and seeks instantly.

## Sub-Features

- `dl-start` queues a download (`d`, `mfp download <slug>`)
- `dl-progress` reports progress in the list row and in `status --json` `downloads[]`
- `dl-cancel` stops a running download (`x` on a transferring episode, `mfp cancel-download <slug>`)
- `dl-delete` removes a finished copy (`x` on a downloaded episode, `mfp delete <slug>`)
- `dl-local-play` plays a downloaded episode with `source` `local`

## How to Get to It (User POV)

- Press `d` on an episode in the interface, `x` to cancel or delete
- Run `mfp download <slug>`, `mfp cancel-download <slug>`, `mfp delete <slug>`

## Driving It With mfp-verify

Preconditions:

- The user agreed to a transfer of roughly 100 MB per episode (`byte_len` in `mfp list --json`)
- Network access to the episode's `enclosure_url` host
- A fresh `$V up $R`; from `$V cli $R list-json -- list --json` pick `<slug>`, the newest episode, whose `byte_len` is large enough that a transfer is still running when the next command lands. A 50 MB episode can finish in a few seconds on a fast link

- **Bad input.** Run `$V cli $R bad-dl -- download no-such-episode` and `$V cli $R bad-del -- delete no-such-episode` (each exit `1`, `No episode with identifier no-such-episode`) and `$V cli $R bad-cancel -- cancel-download <slug>` (exit `1`, `No download in progress for <slug>`). No transfer
- **Start and cancel.** Run `$V cli $R dl -- download <slug> && $V cli $R dl-cancel -- cancel-download <slug>` as one line. `download` exits `0` with `Downloading <slug>.` and returns at once; `cancel-download` exits `0` with `Cancelled the download of <slug>.`. `$V cli $R dl-st -- status --json` shows `downloads[]` with the slug, `state` `cancelled` and `error` null; `instance/cache/audio/episodes/<slug>.mp3.part` stays on disk so a later download resumes, and no `<slug>.mp3` exists
- **Keys and progress.** Run `$V tui $R dl-key 'wait=// Episodes' keys=d 'rx=^.>\s+\d+ .+\d+%' snap=progress keys=x 'rx=^.>\s+\d+ .+\s\d+:\d+:\d+' snap=cancelled` with the newest episode selected. While it transfers the row shows a block glyph and a percentage in place of the duration; `x` cancels and the duration returns
- **Complete.** Run `$V cli $R dl2 -- download <slug>` and poll `status --json` until `state` is `completed` and `downloaded_bytes` equals `total_bytes`. The first poll already shows at least the `.part`'s size, because the transfer resumed; `<slug>.mp3` now exists and no `.part` remains. Downloading it again exits `0` with `Downloading <slug>.` and changes nothing
- **Interface view.** Run `$V tui $R dl-ui 'wait=// Episodes' 'rx=^.>\s+\d+ .+v\s+\d+:\d+' snap=row keys=d sleep=1 snap=after-d`. The row shows `v`, and `d` on it starts no new transfer
- **Local play.** Run `$V cli $R lplay -- play <slug>`; `status --json` shows `source` `local`. While it plays, `$V cli $R del-busy -- delete <slug>` exits `1` with `<slug> is playing from its local file and cannot be evicted`. Then `$V cli $R lstop -- stop`. Audible, so it needs the playback consent too
- **Delete.** Run `$V tui $R dl-xdel 'wait=// Episodes' 'rx=^.>\s+\d+ .+v\s+\d+:\d+' snap=before keys=x 'rx=^.>\s+\d+ [^v]+\s\d+:\d+:\d+' snap=after` to delete with `x`, or `$V cli $R dl-delete -- delete <slug>` (exit `0`, `Deleted the local copy of <slug>.`). The `.mp3` is gone, the row loses `v`, and `downloads[]` no longer lists the slug. Deleting an episode that has no local copy also exits `0` with the same line
- **Proof.** The `cli` records, a directory listing of `instance/cache/audio/episodes/` at each step, and the `dl-key-*`, `dl-ui-*` and `dl-xdel-*` snapshots

## Gotchas

- A partial transfer is never published under its final name; seeing `<slug>.mp3` before `completed` is a bug, not a race to tolerate
- `state` is one of `queued`, `running`, `completed`, `failed` or `cancelled`; `error` is set only on `failed`
- `d` on an episode already downloaded does nothing by design
- `max_concurrent_downloads` (default 2) queues the rest; a third download stays `queued`
- Downloads keep running after the interface detaches with ctrl+c; `q` shuts the daemon down and every transfer with it. Always `down` the run so a transfer does not outlive it
- The `rx` waits on the selected row assume an artist name without a `v`; pick a different episode, or a tighter regex, when it has one
