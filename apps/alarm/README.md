# taunix-alarm (Clock)

Alarms, timer and stopwatch. This app is only a view: `taunix-clockd` keeps them and rings, also when the app is
closed. The app remembers which page was open.

The model both share is in `../../session/clockd/src/lib.rs`. Source: `src/main.rs`, `ui/app.slint`.
