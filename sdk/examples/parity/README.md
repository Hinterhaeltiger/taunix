# Parity test: one app, three languages, identical output

The same little app written against the Taunus SDK in Rust, C# and Ruby. It drives a clock service through a fixed
sequence of calls and prints a canonical text rendering of the state after each step. The three must print exactly the
same bytes.

- `spec.md` — the sequence and the output format the three implementations follow.
- `rust/` — hand client (there is no Rust generator) + the app, plus the deterministic mock `clockd` all three use.
- `csharp/` — uses the generated `sdk/csharp` bindings.
- `ruby/` — uses the generated `sdk/ruby` bindings.
- `run.sh` — builds and runs all three against the mock and diffs their output and their wire traffic.

    sdk/examples/parity/run.sh

Determinism: the mock fixes `now = 0` and assigns alarm ids 1, 2, … in order, so nothing depends on the wall clock.
The real device `clockd` has real timestamps and kept alarms, so it is not used for the equality check.
