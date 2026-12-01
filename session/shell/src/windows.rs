//! The shell's layer surfaces: one per job, created once at start.
use crate::*;

pub struct Wins {
    pub home: HomeWindow,
    pub stage: StageWindow,
    pub kbd: KeyboardWindow,
    pub pill: PillWindow,
    pub hud: HudWindow,
    pub dialog: DialogWindow,
    pub lock: LockWindow,
    pub blackout: BlackoutWindow,
    pub launch: LaunchWindow,
    pub aod: AodWindow,
    pub auth: AuthWindow,
    pub catcher: CatcherWindow,
    pub privacy: PrivacyWindow,
    pub ring: RingWindow,
    /// takes the keys for home (keys.rs)
    pub keys: KeysWindow,
    /// the end of the boot screen, until it has faded (boot.rs)
    pub boot: Option<BootWindow>,
}

pub fn layer_spec(layer: LayerKind, anchor: Anchor, namespace: &'static str) -> LayerSpec {
    LayerSpec { layer, anchor, exclusive: -1, namespace, ..Default::default() }
}

pub fn make<T>(spec: LayerSpec, f: impl FnOnce() -> Result<T, slint::PlatformError>) -> T {
    taunix_wl::with_layer(spec, f).unwrap_or_else(|e| panic!("taunix-shell: window: {e}"))
}

pub fn layer_of(w: &slint::Window) -> Option<Rc<taunix_wl::Layer>> {
    taunix_wl::layer(w)
}

pub fn input(w: &slint::Window, rects: Option<&[(i32, i32, i32, i32)]>) {
    if let Some(l) = layer_of(w) {
        l.set_input_region(rects);
    }
}

/// Unmap and map a surface again: a freshly mapped layer surface lands on top of its layer.
pub fn raise(w: &slint::Window) {
    if w.is_visible() {
        let _ = w.hide();
        let _ = w.show();
    }
}

pub fn create_windows(boot: Option<BootWindow>) -> Wins {
    let all = Anchor::all();
    let home = make(layer_spec(LayerKind::Background, all, "taunix-home"), HomeWindow::new);
    // the stage and the keyboard sit on the top layer: every overlay (pill, banner, lock, system
    // bar) stays above them without restacking
    let stage = make(layer_spec(LayerKind::Top, all, "taunix-stage"), StageWindow::new);
    let kbd = make(layer_spec(LayerKind::Top, all, "taunix-keyboard"), KeyboardWindow::new);
    let pill = make(
        LayerSpec { size: PILL_ZONE, exclusive: 0, ..layer_spec(LayerKind::Overlay, Anchor::BOTTOM, "taunix-pill") },
        PillWindow::new,
    );
    let hud = make(
        LayerSpec { size: (0, 300), ..layer_spec(LayerKind::Overlay, Anchor::TOP | Anchor::LEFT | Anchor::RIGHT, "taunix-hud") },
        HudWindow::new,
    );
    let dialog = make(layer_spec(LayerKind::Overlay, all, "taunix-dialog"), DialogWindow::new);
    // keyboard: exclusive only while locked (labwc gives an unmapped exclusive surface the focus too)
    let lock = make(layer_spec(LayerKind::Overlay, all, "taunix-lock"), LockWindow::new);
    lock.set_debug_build(taunix_core::DEBUG_BUILD);
    let blackout = make(layer_spec(LayerKind::Overlay, all, "taunix-blackout"), BlackoutWindow::new);
    let auth = make(layer_spec(LayerKind::Overlay, all, "taunix-auth"), AuthWindow::new);
    let aod = make(layer_spec(LayerKind::Overlay, all, "taunix-aod"), AodWindow::new);
    let launch = make(layer_spec(LayerKind::Top, all, "taunix-launch"), LaunchWindow::new);
    let catcher = make(layer_spec(LayerKind::Overlay, all, "taunix-privacy-dismiss"), CatcherWindow::new);
    let ring = make(layer_spec(LayerKind::Overlay, all, "taunix-ring"), RingWindow::new);
    let keys = make(
        LayerSpec { size: (1, 1), ..layer_spec(LayerKind::Top, Anchor::TOP | Anchor::LEFT, "taunix-keys") },
        KeysWindow::new,
    );
    let privacy = make(
        // placed for its mode (corner pill / experimental system bar) in setup_privacy
        LayerSpec {
            size: (privacy::window_width(130.0), privacy::corner_height()),
            exclusive: 0,
            ..layer_spec(LayerKind::Overlay, Anchor::TOP | Anchor::RIGHT, "taunix-privacy")
        },
        PrivacyWindow::new,
    );
    // names as in `tdt layout`
    taunix_devtools::register("home", &home);
    taunix_devtools::register("stage", &stage);
    taunix_devtools::register("keyboard", &kbd);
    taunix_devtools::register("pill", &pill);
    taunix_devtools::register("hud", &hud);
    taunix_devtools::register("dialog", &dialog);
    taunix_devtools::register("lock", &lock);
    taunix_devtools::register("blackout", &blackout);
    taunix_devtools::register("aod", &aod);
    taunix_devtools::register("launch", &launch);
    taunix_devtools::register("auth", &auth);
    taunix_devtools::register("privacy-dismiss", &catcher);
    taunix_devtools::register("privacy", &privacy);
    taunix_devtools::register("ring", &ring);
    if let Some(b) = &boot {
        boot::on_top(b);
        taunix_devtools::register("boot", b);
    }
    Wins { home, stage, kbd, pill, hud, dialog, lock, blackout, launch, aod, auth, catcher, privacy, ring, keys, boot }
}

/// Colours, wallpaper and text size go into every window (Slint globals are per window).
macro_rules! each_theme {
    ($w:expr, |$t:ident| $body:expr) => {{
        let w = &$w;
        { let $t = w.home.global::<Theme>(); $body; }
        { let $t = w.stage.global::<Theme>(); $body; }
        { let $t = w.kbd.global::<Theme>(); $body; }
        { let $t = w.pill.global::<Theme>(); $body; }
        { let $t = w.hud.global::<Theme>(); $body; }
        { let $t = w.dialog.global::<Theme>(); $body; }
        { let $t = w.lock.global::<Theme>(); $body; }
        { let $t = w.privacy.global::<Theme>(); $body; }
        { let $t = w.ring.global::<Theme>(); $body; }
        { let $t = w.aod.global::<Theme>(); $body; }
        { let $t = w.launch.global::<Theme>(); $body; }
        { let $t = w.auth.global::<Theme>(); $body; }
    }};
}
