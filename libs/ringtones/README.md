# taunix-ringtones

The ringtones of the device, for every app and service that rings (alarms, timer, later apps).

    for r in taunix_ringtones::all() { /* r.id, r.name, r.artist */ }
    let r = taunix_ringtones::resolve(&saved_id);          // gone or "": the built-in Chime
    let playing = taunix_ringtones::Player::start(&r.id, "Alarm");   // loops until dropped

- Files: `/usr/share/taunix/ringtones/` (from `assets/ringtones/` in the repository);
  `$TAUNIX_RINGTONES` points elsewhere (PC previews, tests).
- Store a ringtone as its `id` (the file name; `""` is the built-in Chime).
- Name and artist come from the file's tags; without a title the file name is the name.
- `Player` plays through PipeWire (`pw-play`, with the given media role). A file that is gone or cannot be played
  becomes the Chime: a ring is never silent because of a bad file.
