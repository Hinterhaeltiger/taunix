# The app the three languages implement

Connect to `clockd` (`$XDG_RUNTIME_DIR/taunus-clockd.sock`). Read the state once on connect, then for each step: send
the request, read the one state the service sends back, and print the block below for that step. Steps, in order:

| label        | call                                                                               |
|--------------|------------------------------------------------------------------------------------|
| `connect`    | (none; the state received on connecting)                                           |
| `add wake`   | save_alarm 06:30 "Wake up", days Mon–Fri, on                                        |
| `add weekend`| save_alarm 07:00 "Weekend", days Sat–Sun, on                                        |
| `timer`      | start_timer 60000                                                                  |
| `stopwatch`  | start_stopwatch                                                                    |
| `pause timer`| pause_timer                                                                        |
| `delete wake`| delete_alarm (the id of the first alarm)                                           |

## Output format (exact bytes, LF line ends)

For each step one block, blocks separated by a single blank line:

```
== <label> ==
alarms:
  id=<id> <HH:MM> on=<true|false> days=<7 chars> label=<label>
  ...                          (one line per alarm, sorted by id; "  (none)" when there are none)
timer: <none | total=<n> end=<n|null> left=<n>>
stopwatch: <none | since=<n|null> acc=<n> laps=<n>>
ringing: <none | <kind> <label>>
now=<n>
```

`days` is 7 characters, Monday first: the weekday's letter `MTWTFSS` when that day is set, `.` otherwise.
Booleans render as `true`/`false`, a missing optional number as `null`. No trailing spaces.
