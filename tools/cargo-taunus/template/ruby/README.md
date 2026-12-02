# {title}

A Taunus **service-client** program in Ruby ({app_id}). It uses the generated Taunus SDK (standard library only, Ruby
3.0+) to talk to the device's services (here: the clock). GUI apps are written in Rust — see `cargo taunus new`.

## Run

Needs the services running (on the device, or a stand-in).

    ./run.sh                        # sets -I to the SDK lib and runs app.rb

The SDK lib is at `{sdk_ruby_lib}`. On the device, push `app.rb` with `tdt` and run it with the SDK on `-I`.
