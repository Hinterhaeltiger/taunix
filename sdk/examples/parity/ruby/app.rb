# The parity app in Ruby, on the generated sdk/ruby bindings. Same sequence and output as spec.md.
#   ruby -I../../ruby/lib app.rb
require "taunus"
require "timeout"

LETTERS = %w[M T W T F S S].freeze

def num(x)
  x.nil? ? "null" : x.to_s
end

def render(label, state)
  c = state.clock
  s = +"== #{label} ==\nalarms:\n"
  alarms = c.alarms.sort_by(&:id)
  s << "  (none)\n" if alarms.empty?
  alarms.each do |a|
    days = a.days.each_with_index.map { |d, i| d ? LETTERS[i] : "." }.join
    s << format("  id=%d %02d:%02d on=%s days=%s label=%s\n", a.id, a.hour, a.minute, a.on, days, a.label)
  end
  t = c.timer
  s << (t.nil? ? "timer: none\n" : "timer: total=#{num(t.total_ms)} end=#{num(t.end_ms)} left=#{num(t.left_ms)}\n")
  w = c.stopwatch
  s << (w.nil? ? "stopwatch: none\n" : "stopwatch: since=#{num(w.since_ms)} acc=#{num(w.acc_ms)} laps=#{w.laps.size}\n")
  r = c.ringing
  s << (r.nil? ? "ringing: none\n" : "ringing: #{r.kind} #{r.label}\n")
  s << "now=#{num(state.now)}"
  s
end

clock = Taunus::Clockd::Client.new
states = Queue.new
clock.on_state { |s| states << s }
clock.start

def nxt(states)
  Timeout.timeout(5) { states.pop }
end

A = Taunus::Clockd::Alarm
blocks = []
state = nxt(states)
blocks << render("connect", state)

clock.save_alarm(A.new(hour: 6, minute: 30, days: [true, true, true, true, true, false, false], label: "Wake up", on: true))
blocks << render("add wake", nxt(states))

clock.save_alarm(A.new(hour: 7, minute: 0, days: [false, false, false, false, false, true, true], label: "Weekend", on: true))
state = nxt(states)
blocks << render("add weekend", state)

clock.start_timer(60_000)
blocks << render("timer", nxt(states))

clock.start_stopwatch
blocks << render("stopwatch", nxt(states))

clock.pause_timer
blocks << render("pause timer", nxt(states))

first = state.clock.alarms.map(&:id).min
clock.delete_alarm(first)
blocks << render("delete wake", nxt(states))

clock.close
puts blocks.join("\n\n")
