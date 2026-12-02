# {title} — a Taunus service-client program ({app_id}).
# It connects to the clock service and reacts to its state. Full GUI apps are written in Rust (cargo taunus new);
# C# and Ruby talk to the Taunus services over their sockets through the generated SDK.
require "taunus"

clock = Taunus::Clockd::Client.new            # $XDG_RUNTIME_DIR/taunus-clockd.sock
clock.on_state do |s|
  puts "#{s.clock.alarms.size} alarm(s), timer #{s.clock.timer ? "on" : "off"}"
end
clock.on_disconnect { |e| warn "disconnected: #{e&.message}"; exit 1 }
clock.start

# Add an alarm, then keep listening for changes until Ctrl+C.
clock.save_alarm(Taunus::Clockd::Alarm.new(hour: 7, minute: 0, label: "{title}", on: true))

puts "listening; Ctrl+C to quit"
trap("INT") { clock.close; exit 0 }
sleep
