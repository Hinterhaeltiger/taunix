# {title}

A Taunus **service-client** program in C# ({app_id}). It uses the generated Taunus SDK to talk to the device's
services (here: the clock). GUI apps are written in Rust — see `cargo taunus new`.

## Run

Needs the services running (on the device, or a stand-in). On the device, push the published binary with `tdt`.

    dotnet run                      # on this computer, against a running service
    dotnet publish -r linux-musl-arm64 -p:PublishAot=true   # a native binary for the device

The SDK is referenced by path (`{sdk_csproj}`). Regenerate it in the taunix checkout with `cargo xtask sdk`.
