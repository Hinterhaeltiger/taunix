#!/bin/sh
# Runs {title} with the Taunus Ruby SDK on the load path. Regenerate the SDK with `cargo xtask sdk` in the checkout.
exec ruby -I"{sdk_ruby_lib}" "$(dirname "$0")/app.rb" "$@"
