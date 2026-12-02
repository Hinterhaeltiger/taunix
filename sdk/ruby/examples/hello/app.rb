# Hello in Ruby: the same window as apps/hello (Rust), from the same .slint file and texts.
require_relative "../../lib/taunus/ui"

HERE = File.expand_path("../../../../apps/hello", __dir__)
app = Taunus::UI.load("#{HERE}/ui/app.slint", app_id: "org.taunus.Hello", lang: "#{HERE}/lang")
hello = app.global(:Hello)
hello.on_greet { hello.count += 1 }
hello.count = Integer(ENV.fetch("HELLO_COUNT", "0"))
app.run
