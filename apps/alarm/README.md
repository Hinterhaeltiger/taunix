# taunus-alarm (Clock)

Alarms, timer and stopwatch. Each alarm and the timer has a ringtone to pick (`libs/media/ringtones`). This app is only a view: `taunus-clockd` keeps them and rings, also when the app is
closed. The app remembers which page was open.

The model both share is in `../../session/clockd/src/lib.rs`. Source: `src/` (`sounds.rs`: the ringtone picker), `ui/app.slint` (the window; one file per page beside it).
