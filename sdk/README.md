# SDK: the Taunus services from other languages

Bindings for the services' JSON-line sockets, generated from each service's `api.toml` by `tools/apigen`.
Nothing here is written by hand except the runtime that the generated clients share (`tools/apigen/runtime/`).

    cargo run --manifest-path tools/apigen/Cargo.toml -- csharp sdk/csharp/src session/clockd/api.toml
    cargo run --manifest-path tools/apigen/Cargo.toml -- ruby sdk/ruby/lib session/clockd/api.toml

`cargo xtask test` fails when `sdk/` does not match the `api.toml` files, and when an `api.toml` no longer matches the
service's Rust types (`session/clockd/tests/api.rs`).

## C# (`csharp/`, .NET 8+, Native AOT)

```csharp
using Taunus.Clockd;

using var clock = new ClockdClient();                 // connects to $XDG_RUNTIME_DIR/taunus-clockd.sock
clock.StateReceived += s => Console.WriteLine($"{s.Clock.Alarms.Count} alarms");
clock.Start();
clock.SaveAlarm(new Alarm { Hour = 6, Minute = 30, Label = "Wake up", On = true });
clock.StartTimer(60_000);
```

No reflection: System.Text.Json source generation, so `PublishAot` works (`tests/ClockdSmoke` is the check: it talks to a
running `taunus-clockd`, and `dotnet publish -r linux-x64 -p:PublishAot=true` gives a 3 MB native program).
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

Handlers run on the reader thread. `test/clockd_smoke.rb` is the check against a running `taunus-clockd`
(`ruby -Ilib test/clockd_smoke.rb`).

## Adding a service

Write its `api.toml` next to it (format: `tools/apigen/README.md`), add a conformance test like
`session/clockd/tests/api.rs`, and add the file to the commands above.
