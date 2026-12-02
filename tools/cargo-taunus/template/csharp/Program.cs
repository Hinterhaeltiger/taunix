// {title} — a Taunus service-client program ({app_id}).
// It connects to the clock service and reacts to its state. Full GUI apps are written in Rust (cargo taunus new);
// C# and Ruby talk to the Taunus services over their sockets through the generated SDK.
using System;
using System.Threading;
using Taunus.Clockd;

using var clock = new ClockdClient();            // $XDG_RUNTIME_DIR/taunus-clockd.sock
clock.StateReceived += s =>
    Console.WriteLine($"{s.Clock.Alarms.Count} alarm(s), timer {(s.Clock.Timer is null ? "off" : "on")}");
clock.Start();

// Add an alarm, then keep listening for changes until Ctrl+C.
clock.SaveAlarm(new Alarm { Hour = 7, Minute = 0, Label = "{title}", On = true });

var done = new ManualResetEventSlim();
Console.CancelKeyPress += (_, e) => { e.Cancel = true; done.Set(); };
Console.WriteLine("listening; Ctrl+C to quit");
done.Wait();
