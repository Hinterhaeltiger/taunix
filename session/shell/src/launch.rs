//! App launch: the app opens out of its icon. A card grows from the tapped tile to the whole screen, its icon
//! turning into the app (its last picture if it has one). When the app is on screen the card fades away.
//!
//! One spring (`p`: 0 = the icon, 1 = the screen) drives the growth; a second one the fade. No app after a few
//! seconds (it failed to start): the card shrinks back into its icon.
use crate::lifecycle::Key;
use crate::Shell;
use slint::ComponentHandle;
use std::time::{Duration, Instant};
use taunix_core::apps::App;
use taunix_core::motion::Spring;
use taunix_nav::State;

#[derive(PartialEq, Clone, Copy)]
enum Phase {
    /// growing, then waiting for the app
    Grow,
    /// the app is up: fading away
    Reveal,
    /// the app never came: back into the icon
    Shrink,
}

pub struct Launch {
    p: Spring,
    fade: Spring,
    pub active: bool,
    phase: Phase,
    app: Option<App>,
    since: Instant,
    /// the app has been in front since
    seen: Option<Instant>,
}

impl Launch {
    pub fn new() -> Launch {
        Launch {
            p: Spring::new(0.0, 0.40, 1.0, 0.002),
            fade: Spring::new(0.0, 0.22, 1.0, 0.004),
            active: false,
            phase: Phase::Grow,
            app: None,
            since: Instant::now(),
            seen: None,
        }
    }
}

/// The size of an app icon tile on the home screen.
pub const TILE: f32 = 88.0;

impl Shell {
    pub fn setup_launch(&mut self) {
        // nothing on it takes touches: the home screen and the app below stay usable
        crate::input(self.w.launch.window(), Some(&[]));
    }

    /// The icon of `app` at (x, y) was tapped (it is being opened): start the animation.
    pub fn launch_begin(&mut self, app: &App, x: f32, y: f32, has_icon: bool) {
        self.launch_begin_sized(app, x, y, has_icon, TILE, if has_icon { TILE } else { 48.0 });
    }

    /// The same from a tile of any size (`tile`) with the icon `icon` px big on it.
    pub fn launch_begin_sized(&mut self, app: &App, x: f32, y: f32, has_icon: bool, tile: f32, icon_px: f32) {
        let (icon, _) = self.app_look(&app.id);
        // its last picture: from the running window, else from Recents
        let key = self
            .ordered()
            .into_iter()
            .find(|h| app.matches(&self.tops[h].app_id))
            .map(Key::Win)
            .or_else(|| self.ghosts.iter().find(|g| app.matches(&g.app_id)).map(|g| Key::Ghost(g.key)));
        let thumb = key.and_then(|k| self.key_thumb(&k));
        let ui = &self.w.launch;
        ui.set_from_x(x);
        ui.set_from_y(y);
        ui.set_from_size(tile);
        ui.set_icon_from(icon_px);
        ui.set_tinted(!has_icon);
        ui.set_app_icon(icon);
        ui.set_has_thumb(thumb.is_some());
        ui.set_thumb(thumb.unwrap_or_default());
        ui.set_fade(0.0);
        ui.set_p(0.0);
        let l = &mut self.launch;
        l.p = Spring::new(0.0, 0.40, 1.0, 0.002);
        l.fade = Spring::new(0.0, 0.22, 1.0, 0.004);
        l.p.to(1.0, None, None);
        l.active = true;
        l.phase = Phase::Grow;
        l.app = Some(app.clone());
        l.since = Instant::now();
        l.seen = None;
        let _ = ui.show();
        crate::raise(ui.window());
        self.animate();
    }

    /// Something else took the screen (screen off, Recents, ...): no animation, gone.
    pub fn launch_cancel(&mut self) {
        if self.launch.active {
            self.launch.active = false;
            let _ = self.w.launch.hide();
        }
    }

    pub fn launch_step(&mut self, dt: f32) -> bool {
        if !self.launch.active {
            return false;
        }
        if !matches!(self.nav.state, State::Home | State::App) {
            self.launch_cancel();
            return false;
        }
        let up = self.launch_app_up();
        let l = &mut self.launch;
        l.p.step(dt);
        self.w.launch.set_p(l.p.value);
        match l.phase {
            Phase::Grow => {
                if up {
                    l.seen.get_or_insert_with(Instant::now);
                } else {
                    l.seen = None;
                }
                // grown, and on screen for a moment (its first picture is drawn by then)
                if l.p.value > 0.9 && l.seen.is_some_and(|t| t.elapsed() > Duration::from_millis(120)) {
                    l.phase = Phase::Reveal;
                    l.fade.to(1.0, None, None);
                } else if l.since.elapsed() > Duration::from_secs(6) && !up {
                    l.phase = Phase::Shrink;
                    l.p.to(0.0, Some(0.36), None);
                }
            }
            Phase::Reveal => {
                l.fade.step(dt);
                self.w.launch.set_fade(l.fade.value.clamp(0.0, 1.0));
                if l.fade.settled() {
                    self.launch_cancel();
                    return false;
                }
            }
            Phase::Shrink => {
                if l.p.settled() {
                    self.launch_cancel();
                    return false;
                }
            }
        }
        true
    }

    /// The app being launched is the one in front.
    fn launch_app_up(&self) -> bool {
        let Some(app) = &self.launch.app else { return false };
        self.nav.state == State::App && self.front().is_some_and(|h| app.matches(&self.tops[&h].app_id))
    }
}
