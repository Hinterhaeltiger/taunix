# taunus-clockd

User daemon that keeps the alarms, one timer and one stopwatch, and rings when one is due, also with the Clock app
closed and the device locked or off. It plays the alarm's or the timer's ringtone ([taunus-ringtones](../../libs/media/ringtones/README.md)) and asks the shell to wake the screen and show
Snooze / Stop.

- Socket: `$XDG_RUNTIME_DIR/taunus-clockd.sock`, JSON lines. Each client gets `{"clock":{…},"now":ms}` on connect
  and after every change.
- State: `~/.local/share/taunus/clock.json`.

Requests:

    {"alarm":{…}}                        add or replace (id 0 = new); "ringtone": its sound
    {"timer_ringtone":id}                what the timer rings with
    {"delete":id}
    {"timer":"start","ms":N}             also "pause", "resume", "cancel", "add"
    {"stopwatch":"start"}                also "pause", "lap", "reset"
    {"ring":"stop"}                      or "snooze"

Any program that has to act at a set time can use it. `src/lib.rs` is the shared model, `src/main.rs` the daemon.
Started and restarted by the session's autostart.
