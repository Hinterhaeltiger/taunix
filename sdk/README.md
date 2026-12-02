# SDK: the Taunus services from other languages

Bindings for the services that apps may use ([`apis.txt`](apis.txt)): the clock (`clockd`), the online accounts
(`accountsd`), the voice assistant (`voice`), the shell's app commands (`shell`) and the passcode proof (`auth`).
The system's own sockets (keyd, authd, tdtd, devtools, the compositor) are not part of it. The bindings use the services'
JSON-line sockets, generated from each service's `api.toml` by `tools/apigen`.
Nothing here is written by hand except the runtime that the generated clients share (`tools/apigen/runtime/`).

    cargo xtask sdk      # same, only when an input changed; `cargo xtask test` and `rootfs` run it first

    cargo run --manifest-path tools/apigen/Cargo.toml -- csharp sdk/csharp/src @sdk/apis.txt
    cargo run --manifest-path tools/apigen/Cargo.toml -- ruby sdk/ruby/lib @sdk/apis.txt

`cargo xtask test` fails when `sdk/` does not match the `api.toml` files, and when an `api.toml` no longer matches the
service's Rust types (`session/*/tests/api.rs`).

## C# (`csharp/`, .NET 8+, Native AOT)

```csharp
using Taunus.Clockd;

using var clock = new ClockdClient();                 // connects to $XDG_RUNTIME_DIR/taunus-clockd.sock
clock.StateReceived += s => Console.WriteLine($"{s.Clock.Alarms.Count} alarms");
clock.Start();
clock.SaveAlarm(new Alarm { Hour = 6, Minute = 30, Label = "Wake up", On = true });
clock.StartTimer(60_000);

using var accounts = new AccountsdClient();           // requests that get an answer are async and throw ApiException
accounts.Start();
var events = await accounts.ListEvents(new TimeRange { From = from, To = to });
new ShellClient().OpenApp("org.taunus.Settings");     // the shell and the passcode proof: one text command each
```

No reflection: System.Text.Json source generation, so `PublishAot` works (`tests/ClockdSmoke` is the check: it talks to a
running `taunus-clockd` and `taunus-accountsd` (`Smoke clockd|accountsd`) and stand-in servers for the rest (`Smoke services`);
`dotnet publish -r linux-x64 -p:PublishAot=true` gives a 3.5 MB native program that passes all three).
On the device use `-r linux-musl-arm64`.

## Ruby (`ruby/`, 3.0+, standard library only)

```ruby
require "taunus"

clock = Taunus::Clockd::Client.new                    # connects to $XDG_RUNTIME_DIR/taunus-clockd.sock
clock.on_state { |s| puts "#{s.clock.alarms.size} alarms" }
clock.start
clock.save_alarm(Taunus::Clockd::Alarm.new(hour: 6, minute: 30, label: "Wake up", on: true))
clock.start_timer(60_000)
```

Requests that get an answer block (`timeout:` seconds) and raise `Taunus::ApiError` when the service says no. Handlers run
on the reader thread. The checks are in `test/`: `clockd_smoke.rb` and `accountsd_smoke.rb` against the running services,
`services_smoke.rb` against stand-in servers.

## Adding a service

Write its `api.toml` next to it (format: `tools/apigen/README.md`), add a conformance test like
`session/clockd/tests/api.rs`, and add the file to the commands above.
