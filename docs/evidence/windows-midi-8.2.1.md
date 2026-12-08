# Windows MIDI editing on Studio Pro 8.2.1

A local stdio MCP client connected to the Rust server on Windows x64 (build 26300.9974), with Studio Pro 8.2.1 build 115414 and a dedicated loopMIDI port. The optional native add-on was absent. The source was a synthetic two-note MIDI file opened in Studio Pro.

1. `doctor --live` reported a current installation and a verified connection. The client initialized MCP and fetched the active document token from `host_status`.
2. `notes_read` returned two notes on one instrument track. The client split its part at 1 second using `operation_run` and independently read back two parts.
3. `notes_edit` moved pitch 64 by 0.25 quarter-note beats, using a pitch filter and the document token. The receipt was `applied_unverified`. A separate `notes_read` showed the following values.

| Part start (s) | Pitch | Start before → after (beat) | Start before → after (s) | Length (s) | Velocity |
| --- | --- | --- | --- | --- | --- |
| 0 | 60 | 0 → 0 | 0 → 0 | 0.5 | 89 |
| 1 | 64 | 2 → 2.25 | 1 → 1.125 | 0.5 | 100 |

4. One Undo of the note move restored the exact two-part readback, including note times and velocities. The comparison sorted the parts by start time because the DAW returned them in reverse chronological order.

5. `tracks_edit` with `addNotes` and `part: 2` inserted pitch 60 into the second part at beat 2.5 with velocity 77 and length 0.25 beats. The first part already contained pitch 60. Its full readback stayed identical. Undo restored both parts.
6. In separate edits, the client transposed pitch 64 to 66, set velocity to 75, shortened the note to 0.5 beats, and deleted it. A fresh read matched the expected complete two-part state after each change and after each Undo.
7. The client moved the note off grid to beat 2.125, then quantized to a 0.5-beat grid at full strength. Readback showed beat 2.0 and Undo restored 2.125. Undo of the earlier preparatory move did not immediately restore beat 2.0. Check note and part state after each Undo in a sequence.

The track-wide note filter in these tests distinguished notes by pitch. Selecting one of several notes with identical pitch and start, controller-lane edits, persistence after saving, and physical MIDI output were outside this run.
