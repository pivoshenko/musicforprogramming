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
- A fresh `$V up $R`; pick the slug with the smallest `byte_len` from `$V cli $R list-json -- list --json`

- **Start.** Run `$V cli $R dl -- download <slug>`. Exit `0`, stdout `Downloading <slug>.`, and it returns at once
- **Progress.** Run `$V cli $R dl-st -- status --json`. `downloads[]` has the slug with `state` `queued` or `running` and a growing `downloaded_bytes`; `instance/cache/audio/episodes/<slug>.mp3.part` exists and no `<slug>.mp3` yet
- **Cancel.** Run `$V cli $R dl-cancel -- cancel-download <slug>`. `status --json` shows `state` `cancelled`; the partial `<slug>.mp3.part` stays on disk so a later download resumes, and no `<slug>.mp3` exists
- **Complete.** Download again (it resumes from the `.part`) and poll `status --json` until `state` is `completed` and `downloaded_bytes` equals `total_bytes`; `<slug>.mp3` now exists and no `.part` remains
- **Interface view.** Run `$V tui $R dl-ui 'wait=// Episodes' keys=/ keys=<artist> 'keys=\r' snap=row`. The episode's row shows `v`
- **Delete.** Run `$V cli $R dl-delete -- delete <slug>`. Exit `0`, the `.mp3` is gone and the row loses `v`
- **Proof.** The `cli` records, a directory listing of `instance/cache/audio/episodes/` at each step, and the `dl-ui-row` snapshot

## Gotchas

- A partial transfer is never published under its final name; seeing `<slug>.mp3` before `completed` is a bug, not a race to tolerate
- `d` on an episode already downloaded does nothing by design
- `max_concurrent_downloads` (default 2) queues the rest; a third download stays `queued`
- Downloads keep running after the interface detaches; always `down` the run so a transfer does not outlive it
