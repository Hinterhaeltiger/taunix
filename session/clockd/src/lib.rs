//! The clock model shared by taunix-clockd (which owns and persists it) and the Alarm app (which
//! shows it): alarms, one timer, one stopwatch, and what is ringing.
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

pub const SNOOZE_MS: i64 = 9 * 60_000;
/// a ring nobody stops ends by itself
pub const RING_MAX_MS: i64 = 10 * 60_000;

pub fn socket() -> std::path::PathBuf {
    taunix_core::paths::runtime_dir().join("taunix-clockd.sock")
}

pub fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Alarm {
    pub id: u64,
    pub hour: u32,
    pub minute: u32,
    /// Monday..Sunday; none set: rings once, then switches itself off
    #[serde(default)]
    pub days: [bool; 7],
    #[serde(default)]
    pub label: String,
    pub on: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Timer {
    pub total_ms: i64,
    /// running: when it ends
    pub end_ms: Option<i64>,
    /// paused: what is left
    pub left_ms: i64,
}

impl Timer {
    pub fn left(&self, now: i64) -> i64 {
        match self.end_ms {
            Some(e) => (e - now).max(0),
            None => self.left_ms,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Stopwatch {
    /// running since (the time before that is in acc_ms)
    pub since_ms: Option<i64>,
    pub acc_ms: i64,
    /// lap end times (stopwatch time)
    #[serde(default)]
    pub laps: Vec<i64>,
}

impl Stopwatch {
    pub fn elapsed(&self, now: i64) -> i64 {
        self.acc_ms + self.since_ms.map(|s| (now - s).max(0)).unwrap_or(0)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ring {
    /// "alarm" | "timer"
    pub kind: String,
    pub label: String,
    pub since_ms: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Snoozed {
    pub label: String,
    pub at_ms: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Clock {
    #[serde(default)]
    pub alarms: Vec<Alarm>,
    pub timer: Option<Timer>,
    #[serde(default)]
    pub stopwatch: Stopwatch,
    #[serde(default)]
    pub snoozed: Vec<Snoozed>,
    pub ringing: Option<Ring>,
}

fn tm_of(ms: i64) -> libc::tm {
    let t = (ms / 1000) as libc::time_t;
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    unsafe { libc::localtime_r(&t, &mut tm) };
    tm
}

/// Local time `days` days after the date of `now`, at h:m:00, in epoch ms.
fn local_at(now: i64, days: i32, h: u32, m: u32) -> i64 {
    let mut tm = tm_of(now);
    tm.tm_mday += days;
    tm.tm_hour = h as i32;
    tm.tm_min = m as i32;
    tm.tm_sec = 0;
    tm.tm_isdst = -1;
    unsafe { libc::mktime(&mut tm) as i64 * 1000 }
}

/// Monday = 0.
pub fn weekday(ms: i64) -> usize {
    ((tm_of(ms).tm_wday + 6) % 7) as usize
}

impl Alarm {
    /// The next time this alarm rings after `now` (if it is on).
    pub fn next(&self, now: i64) -> Option<i64> {
        if !self.on {
            return None;
        }
        (0..=7).map(|d| local_at(now, d, self.hour, self.minute)).find(|&t| t > now && (self.days == [false; 7] || self.days[weekday(t)]))
    }

    pub fn repeats(&self) -> bool {
        self.days != [false; 7]
    }

    /// "Once", "Every day", "Weekdays", "Weekends", "Mon, Wed, Fri"
    pub fn days_text(&self) -> String {
        const N: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
        match self.days {
            [false, false, false, false, false, false, false] => "Once".into(),
            [true, true, true, true, true, true, true] => "Every day".into(),
            [true, true, true, true, true, false, false] => "Weekdays".into(),
            [false, false, false, false, false, true, true] => "Weekends".into(),
            d => N.iter().zip(d).filter(|(_, on)| *on).map(|(n, _)| *n).collect::<Vec<_>>().join(", "),
        }
    }
}

impl Clock {
    /// The next thing that rings after `now`: (when, kind, label, alarm id).
    pub fn next_due(&self, now: i64) -> Option<(i64, &'static str, String, Option<u64>)> {
        let mut best: Option<(i64, &'static str, String, Option<u64>)> = None;
        let mut take = |t: i64, k: &'static str, l: String, id: Option<u64>| {
            if best.as_ref().is_none_or(|b| t < b.0) {
                best = Some((t, k, l, id));
            }
        };
        for a in &self.alarms {
            if let Some(t) = a.next(now) {
                take(t, "alarm", a.label.clone(), Some(a.id));
            }
        }
        // snoozes and the timer are removed when they ring: overdue ones (missed while off) ring now
        for s in &self.snoozed {
            take(s.at_ms, "alarm", s.label.clone(), None);
        }
        if let Some(e) = self.timer.as_ref().and_then(|t| t.end_ms) {
            take(e, "timer", "Timer".into(), None);
        }
        best
    }

    /// Everything that rings now: alarms due after `after` and by `now`, every snooze and the timer once they are
    /// over (also when they ran out while the device was off). Ordered by time.
    pub fn due(&self, after: i64, now: i64) -> Vec<(i64, &'static str, String, Option<u64>)> {
        let mut v: Vec<_> = self.alarms.iter().filter_map(|a| a.next(after).filter(|&t| t <= now).map(|t| (t, "alarm", a.label.clone(), Some(a.id)))).collect();
        v.extend(self.snoozed.iter().filter(|s| s.at_ms <= now).map(|s| (s.at_ms, "alarm", s.label.clone(), None)));
        if let Some(e) = self.timer.as_ref().and_then(|t| t.end_ms).filter(|&e| e <= now) {
            v.push((e, "timer", "Timer".into(), None));
        }
        v.sort_by_key(|d| d.0);
        v
    }

    /// The next alarm (for "Next: Wed 06:30"), not timers.
    pub fn next_alarm(&self, now: i64) -> Option<i64> {
        self.alarms.iter().filter_map(|a| a.next(now)).chain(self.snoozed.iter().map(|s| s.at_ms)).min()
    }
}

/// "in 5 h 12 min" / "in 3 min" / "in less than a minute"
pub fn until_text(ms: i64) -> String {
    let mins = (ms + 59_999) / 60_000;
    match (mins / 1440, mins % 1440 / 60, mins % 60) {
        (0, 0, 0) | (0, 0, 1) if ms < 60_000 => "in less than a minute".into(),
        (0, 0, m) => format!("in {m} min"),
        (0, h, 0) => format!("in {h} h"),
        (0, h, m) => format!("in {h} h {m} min"),
        (d, h, _) => format!("in {d} d {h} h"),
    }
}

pub fn hm(ms: i64) -> (u32, u32, usize) {
    let tm = tm_of(ms);
    (tm.tm_hour as u32, tm.tm_min as u32, weekday(ms))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_alarm_times() {
        let now = local_at(now_ms(), 0, 12, 0);
        let a = Alarm { id: 1, hour: 13, minute: 30, on: true, ..Default::default() };
        assert_eq!(a.next(now), Some(local_at(now, 0, 13, 30)));
        let a = Alarm { hour: 11, ..a };
        assert_eq!(a.next(now), Some(local_at(now, 1, 11, 30)));
        // only on the weekday after tomorrow
        let mut days = [false; 7];
        days[weekday(local_at(now, 2, 12, 0))] = true;
        let a = Alarm { days, ..a };
        assert_eq!(a.next(now), Some(local_at(now, 2, 11, 30)));
        assert_eq!(Alarm { on: false, ..a.clone() }.next(now), None);
        assert_eq!(a.days_text().len(), 3);
    }

    #[test]
    fn timer_and_stopwatch() {
        let t = Timer { total_ms: 60_000, end_ms: Some(1_000_000), left_ms: 0 };
        assert_eq!(t.left(970_000), 30_000);
        assert_eq!(t.left(2_000_000), 0);
        let s = Stopwatch { since_ms: Some(1000), acc_ms: 500, laps: vec![] };
        assert_eq!(s.elapsed(3000), 2500);
        let c = Clock { timer: Some(t), snoozed: vec![Snoozed { label: "x".into(), at_ms: 900_000 }], ..Default::default() };
        assert_eq!(c.next_due(0).map(|d| (d.0, d.1)), Some((900_000, "alarm")));
        assert_eq!(c.due(0, 950_000).len(), 1);
        assert_eq!(c.due(0, 1_000_000).len(), 2);
    }

    #[test]
    fn alarms_of_the_same_minute_all_ring_once() {
        let noon = local_at(now_ms(), 0, 12, 0);
        let a = Alarm { id: 1, hour: 12, minute: 0, on: true, ..Default::default() };
        let c = Clock { alarms: vec![a.clone(), Alarm { id: 2, ..a }], ..Default::default() };
        // woken a little late: both are due
        let due = c.due(noon - 20_000, noon + 5);
        assert_eq!(due.iter().map(|d| d.3).collect::<Vec<_>>(), vec![Some(1), Some(2)]);
        // and not again
        assert!(c.due(noon + 5, noon + 60_000).is_empty());
        // missed while off (checked from the start): not rung
        assert!(c.due(noon + 1000, noon + 2000).is_empty());
        assert_eq!(until_text(5 * 3600_000 + 12 * 60_000), "in 5 h 12 min");
        assert_eq!(until_text(30_000), "in less than a minute");
    }
}
