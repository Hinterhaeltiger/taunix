# frozen_string_literal: true

# Generated from session/clockd/api.toml by tools/apigen. Do not edit; change the api.toml and regenerate.
require_relative "runtime"

module Taunus
module Clockd
  # One alarm. Send it with id 0 to add a new one.
  class Alarm
    attr_accessor :id
    attr_accessor :hour
    attr_accessor :minute
    # Monday to Sunday; none set: rings once, then switches itself off.
    attr_accessor :days
    attr_accessor :label
    # A taunus-ringtones id; empty: the built-in one.
    attr_accessor :ringtone
    attr_accessor :on

    def initialize(id: 0, hour: 0, minute: 0, days: Array.new(7) { false }, label: "", ringtone: "", on: false)
      @id = id
      @hour = hour
      @minute = minute
      @days = days
      @label = label
      @ringtone = ringtone
      @on = on
    end

    def self.from_h(h)
      new(
        id: h["id"].nil? ? 0 : h["id"],
        hour: h["hour"].nil? ? 0 : h["hour"],
        minute: h["minute"].nil? ? 0 : h["minute"],
        days: h["days"].nil? ? Array.new(7) { false } : h["days"],
        label: h["label"].nil? ? "" : h["label"],
        ringtone: h["ringtone"].nil? ? "" : h["ringtone"],
        on: h["on"].nil? ? false : h["on"]
      )
    end

    def to_h
      {
        "id" => @id,
        "hour" => @hour,
        "minute" => @minute,
        "days" => @days,
        "label" => @label,
        "ringtone" => @ringtone,
        "on" => @on
      }
    end
  end

  class Timer
    attr_accessor :total_ms
    # Running: when it ends (epoch ms).
    attr_accessor :end_ms
    # Paused: what is left.
    attr_accessor :left_ms

    def initialize(total_ms: 0, end_ms: nil, left_ms: 0)
      @total_ms = total_ms
      @end_ms = end_ms
      @left_ms = left_ms
    end

    def self.from_h(h)
      new(
        total_ms: h["total_ms"].nil? ? 0 : h["total_ms"],
        end_ms: (h["end_ms"].nil? ? nil : h["end_ms"]),
        left_ms: h["left_ms"].nil? ? 0 : h["left_ms"]
      )
    end

    def to_h
      {
        "total_ms" => @total_ms,
        "end_ms" => (@end_ms.nil? ? nil : @end_ms),
        "left_ms" => @left_ms
      }
    end
  end

  class Stopwatch
    # Running since (the time before that is in acc_ms).
    attr_accessor :since_ms
    attr_accessor :acc_ms
    # Lap end times (stopwatch time).
    attr_accessor :laps

    def initialize(since_ms: nil, acc_ms: 0, laps: [])
      @since_ms = since_ms
      @acc_ms = acc_ms
      @laps = laps
    end

    def self.from_h(h)
      new(
        since_ms: (h["since_ms"].nil? ? nil : h["since_ms"]),
        acc_ms: h["acc_ms"].nil? ? 0 : h["acc_ms"],
        laps: h["laps"].nil? ? [] : h["laps"]
      )
    end

    def to_h
      {
        "since_ms" => (@since_ms.nil? ? nil : @since_ms),
        "acc_ms" => @acc_ms,
        "laps" => @laps
      }
    end
  end

  # What rings now.
  class Ring
    # "alarm" or "timer".
    attr_accessor :kind
    attr_accessor :label
    attr_accessor :ringtone
    attr_accessor :since_ms

    def initialize(kind: "", label: "", ringtone: "", since_ms: 0)
      @kind = kind
      @label = label
      @ringtone = ringtone
      @since_ms = since_ms
    end

    def self.from_h(h)
      new(
        kind: h["kind"].nil? ? "" : h["kind"],
        label: h["label"].nil? ? "" : h["label"],
        ringtone: h["ringtone"].nil? ? "" : h["ringtone"],
        since_ms: h["since_ms"].nil? ? 0 : h["since_ms"]
      )
    end

    def to_h
      {
        "kind" => @kind,
        "label" => @label,
        "ringtone" => @ringtone,
        "since_ms" => @since_ms
      }
    end
  end

  class Snoozed
    attr_accessor :label
    attr_accessor :at_ms
    attr_accessor :ringtone

    def initialize(label: "", at_ms: 0, ringtone: "")
      @label = label
      @at_ms = at_ms
      @ringtone = ringtone
    end

    def self.from_h(h)
      new(
        label: h["label"].nil? ? "" : h["label"],
        at_ms: h["at_ms"].nil? ? 0 : h["at_ms"],
        ringtone: h["ringtone"].nil? ? "" : h["ringtone"]
      )
    end

    def to_h
      {
        "label" => @label,
        "at_ms" => @at_ms,
        "ringtone" => @ringtone
      }
    end
  end

  # Everything clockd keeps.
  class Clock
    attr_accessor :alarms
    attr_accessor :timer
    # What the timer rings with (kept while there is no timer).
    attr_accessor :timer_ringtone
    attr_accessor :stopwatch
    attr_accessor :snoozed
    attr_accessor :ringing

    def initialize(alarms: [], timer: nil, timer_ringtone: "", stopwatch: Stopwatch.new, snoozed: [], ringing: nil)
      @alarms = alarms
      @timer = timer
      @timer_ringtone = timer_ringtone
      @stopwatch = stopwatch
      @snoozed = snoozed
      @ringing = ringing
    end

    def self.from_h(h)
      new(
        alarms: h["alarms"].nil? ? [] : h["alarms"].map { |x| Alarm.from_h(x) },
        timer: (h["timer"].nil? ? nil : Timer.from_h(h["timer"])),
        timer_ringtone: h["timer_ringtone"].nil? ? "" : h["timer_ringtone"],
        stopwatch: h["stopwatch"].nil? ? Stopwatch.new : Stopwatch.from_h(h["stopwatch"]),
        snoozed: h["snoozed"].nil? ? [] : h["snoozed"].map { |x| Snoozed.from_h(x) },
        ringing: (h["ringing"].nil? ? nil : Ring.from_h(h["ringing"]))
      )
    end

    def to_h
      {
        "alarms" => @alarms.map { |x| x.to_h },
        "timer" => (@timer.nil? ? nil : @timer.to_h),
        "timer_ringtone" => @timer_ringtone,
        "stopwatch" => @stopwatch.to_h,
        "snoozed" => @snoozed.map { |x| x.to_h },
        "ringing" => (@ringing.nil? ? nil : @ringing.to_h)
      }
    end
  end

  # The whole state, on connecting and after every change.
  class StateEvent
    attr_accessor :clock
    # The device's time (epoch ms).
    attr_accessor :now

    def initialize(clock: Clock.new, now: 0)
      @clock = clock
      @now = now
    end

    def self.from_h(h)
      new(
        clock: h["clock"].nil? ? Clock.new : Clock.from_h(h["clock"]),
        now: h["now"].nil? ? 0 : h["now"]
      )
    end

    def to_h
      {
        "clock" => @clock.to_h,
        "now" => @now
      }
    end
  end

  # Alarms, one timer, one stopwatch, and what is ringing. Every client gets the state on connecting and after each change.
  class Client < Taunus::Client
    def initialize
      super("taunus-clockd.sock")
    end

    # The whole state, on connecting and after every change.
    def on_state(&block)
      on(:state, &block)
    end

    private

    def handle(message)
      return emit(:state, StateEvent.from_h(message)) if message.key?("clock")
    end

    public

    # Add (id 0) or replace an alarm.
    def save_alarm(alarm)
      send_json({ "alarm" => alarm.to_h })
    end

    def delete_alarm(id)
      send_json({ "delete" => id })
    end

    def start_timer(ms)
      send_json({ "timer" => "start", "ms" => ms })
    end

    def pause_timer
      send_json({ "timer" => "pause" })
    end

    def resume_timer
      send_json({ "timer" => "resume" })
    end

    def cancel_timer
      send_json({ "timer" => "cancel" })
    end

    def add_to_timer(ms)
      send_json({ "timer" => "add", "ms" => ms })
    end

    def set_timer_ringtone(ringtone)
      send_json({ "timer_ringtone" => ringtone })
    end

    def start_stopwatch
      send_json({ "stopwatch" => "start" })
    end

    def pause_stopwatch
      send_json({ "stopwatch" => "pause" })
    end

    def lap_stopwatch
      send_json({ "stopwatch" => "lap" })
    end

    def reset_stopwatch
      send_json({ "stopwatch" => "reset" })
    end

    def stop_ring
      send_json({ "ring" => "stop" })
    end

    def snooze_ring
      send_json({ "ring" => "snooze" })
    end
  end
end
end
