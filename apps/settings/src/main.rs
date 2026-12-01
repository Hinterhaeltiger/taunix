//! taunix-settings: the Settings app, and (started as `taunix-setup`, or with --setup) the first-boot Setup.
//! One window (Slint, winit backend); the `.slint` files in `ui/` only describe the look and talk to the
//! system through the `Backend` global, which `pages/*.rs` implement.
//!
//!   taunix-settings [page]          open Settings (on a page: wifi bt display sound keyboard security power about developer accounts casting)
//!   taunix-setup --if-needed        only the Setup steps this user has not seen yet; exits at once if there are none
//!   taunix-setup --all              every step again (Settings > About > Set up again)
taunix_i18n::load!();
use slint::ComponentHandle;
use taunix_core::{settings::Settings, SETTINGS_APP_ID, SETUP_APP_ID};
use taunix_theme::Look;

mod instance;
mod pages;
mod setup;
mod worker;

slint::include_modules!();

#[cfg(feature = "shot")]
fn shot_setup(dir: &str) -> Result<(), Box<dyn std::error::Error>> {
    use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
    use std::rc::Rc;
    struct P(Rc<MinimalSoftwareWindow>);
    impl slint::platform::Platform for P {
        fn create_window_adapter(&self) -> Result<Rc<dyn slint::platform::WindowAdapter>, slint::PlatformError> {
            Ok(self.0.clone())
        }
    }
    let (w, h) = (1280u32, 800u32);
    let win = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(P(win.clone()))).map_err(|e| format!("{e:?}"))?;
    win.set_size(slint::PhysicalSize::new(w, h));
    let ui = SettingsWindow::new()?;
    taunix_theme::follow_language();
    let b = ui.global::<Backend>();
    b.set_setup(true);
    b.set_setup_count(3);
    b.set_setup_pos(-1);
    b.set_setup_page(-1);
    b.set_wifi_on(true);
    b.set_wifi_status("Not connected".into());
    b.set_setup_title("Welcome to Taunix".into());
    b.set_setup_sub("Let’s get your device ready: Wi-Fi, the screen and a passcode. It only takes a minute. All of it can be changed later in Settings.".into());
    b.set_setup_next_label("Set Up".into());
    b.set_text_step(1);
    b.set_brightness(0.6);
    b.set_pc_length(0);
    ui.show()?;
    let snap = |name: &str, ui: &SettingsWindow| -> Result<(), Box<dyn std::error::Error>> {
        for _ in 0..8 {
            slint::platform::update_timers_and_animations();
        }
        win.request_redraw();
        let mut buf = vec![slint::Rgb8Pixel::default(); (w * h) as usize];
        win.draw_if_needed(|r| {
            r.render(&mut buf, w as usize);
        });
        let rgb: Vec<u8> = buf.iter().flat_map(|p| [p.r, p.g, p.b]).collect();
        let _ = ui;
        std::fs::create_dir_all(dir)?;
        taunix_wallpaper::write_png(&taunix_wallpaper::Image { w: w as usize, h: h as usize, rgb }, &std::path::Path::new(dir).join(format!("{name}.png")))?;
        Ok(())
    };
    snap("1-welcome", &ui)?;
    b.set_setup_a11y(true);
    snap("1b-accessibility", &ui)?;
    b.set_setup_a11y(false);
    b.set_setup_pos(0);
    b.set_setup_page(0);
    b.set_wifi_rows(std::rc::Rc::new(slint::VecModel::from(vec![
        NetRow { id: "a".into(), title: "Home".into(), subtitle: "Secured".into(), level: 3, secured: true, connected: false, busy: false, expanded: false, error: false },
        NetRow { id: "b".into(), title: "Neighbour".into(), subtitle: "Wrong password".into(), level: 2, secured: true, connected: false, busy: false, expanded: true, error: true },
        NetRow { id: "c".into(), title: "Cafe".into(), subtitle: "Open".into(), level: 1, secured: false, connected: false, busy: false, expanded: false, error: false },
    ])).into());
    snap("2-wifi", &ui)?;
    b.set_ask_password("Home".into());
    snap("2b-wifi-password", &ui)?;
    b.set_ask_password("".into());
    b.set_setup_pos(1);
    b.set_setup_page(2);
    snap("3-display", &ui)?;
    b.set_setup_pos(2);
    b.set_setup_page(5);
    snap("4-security", &ui)?;
    b.set_pc_step("new".into());
    b.set_pc_title("New passcode".into());
    b.set_pc_prompt("Choose a passcode of 4 to 32 digits".into());
    b.set_pc_filled(5);
    snap("4b-passcode", &ui)?;
    b.set_pc_step("".into());
    b.set_pc_enabled(true);
    snap("4c-passcode-set", &ui)?;
    b.set_setup_pos(3);
    b.set_setup_page(-1);
    b.set_setup_title("You’re all set".into());
    b.set_setup_sub("Swipe up from the bottom edge to go home. Settings are behind the gear on the home screen.".into());
    b.set_setup_next_label("Let’s go".into());
    snap("5-done", &ui)?;
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    #[cfg(feature = "shot")]
    if args.get(1).map(String::as_str) == Some("--shot-setup") {
        return shot_setup(args.get(2).map(String::as_str).unwrap_or("/tmp/setup-shots"));
    }
    let as_setup = args[0].rsplit('/').next() == Some("taunix-setup") || args.iter().any(|a| a == "--setup");
    // non-dumpable: other programs cannot read this process's memory or trace it. The auth service takes passcode
    // changes only from a Settings that is (see taunix-authd)
    unsafe { libc::prctl(libc::PR_SET_DUMPABLE, 0, 0, 0, 0) };
    eprintln!("taunix-settings: {} build", taunix_core::build_type());
    if as_setup { run_setup(&args) } else { run_settings(args.get(1).map(String::as_str).unwrap_or("")) }
}

thread_local! {
    static SAVE: std::cell::RefCell<Option<Box<dyn Fn()>>> = const { std::cell::RefCell::new(None) };
}

fn run_settings(page: &str) -> Result<(), Box<dyn std::error::Error>> {
    // before any thread: SIGTERM waits for the handler below (saves the page)
    taunix_core::lifecycle::block_terminate();
    let rx = match instance::claim(page) {
        instance::Claim::Handed => return Ok(()),
        instance::Claim::Mine(rx) => rx,
    };
    // ended in the background by the shell: back on the page it was on
    let saved = taunix_core::lifecycle::load_state("settings");
    let restored = saved.as_ref().and_then(|v| v["page"].as_str()).unwrap_or("").to_string();
    let page = if page.is_empty() && taunix_core::lifecycle::restoring() { restored.as_str() } else { page };
    let ui = SettingsWindow::new()?;
    taunix_theme::follow_language();
    // needs the platform context, which the first window creates; must come before the window is shown
    slint::set_xdg_app_id(SETTINGS_APP_ID)?;
    taunix_theme::attach!(ui);
    pages::connect(&ui);
    open_page(&ui, page);
    // the page is all the state Settings has (everything else is saved as soon as it changes)
    taunix_core::lifecycle::on_terminate(|| {
        let _ = slint::invoke_from_event_loop(|| {
            SAVE.with(|f| f.borrow().as_ref().map(|f| f()));
            taunix_core::lifecycle::exit();
        });
    });
    let weak = ui.as_weak();
    let last = std::cell::Cell::new(restored);
    let save = move || {
        if let Some(ui) = weak.upgrade() {
            let name = instance::page_name(ui.global::<Backend>().get_page());
            if name != last.take() {
                let _ = taunix_core::lifecycle::save_state("settings", &serde_json::json!({ "page": name }));
            }
            last.set(name.to_string());
        }
    };
    let saver = slint::Timer::default();
    SAVE.with(|f| *f.borrow_mut() = Some(Box::new(save)));
    saver.start(slint::TimerMode::Repeated, std::time::Duration::from_secs(2), || {
        SAVE.with(|f| f.borrow().as_ref().map(|f| f()));
    });
    load_look(&ui);
    taunix_devtools::register("main", &ui);
    taunix_devtools::serve("taunix-settings");

    // a second `taunix-settings <page>` lands here
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        for msg in rx {
            match msg {
                instance::Msg::Page(page) => {
                    let _ = weak.upgrade_in_event_loop(move |ui| open_page(&ui, &page));
                }
                instance::Msg::Volume(v, reply) => {
                    let _ = weak.upgrade_in_event_loop(move |ui| {
                        let b = ui.global::<Backend>();
                        let shown = b.get_page() == instance::page_number("sound").unwrap_or(-1);
                        if shown {
                            b.set_volume(v);
                        }
                        let _ = reply.send(shown);
                    });
                }
            }
        }
    });
    ui.run()?;
    Ok(())
}

fn run_setup(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let everything = args.iter().any(|a| a == "--all");
    let seen = Settings::load().get("setup_seen").cloned();
    let steps = setup::pending(seen.as_ref(), everything);
    if steps.is_empty() {
        return Ok(());
    }
    // started with the session: let the shell come up first (it draws the backdrop and runs the keyboard)
    for _ in 0..100 {
        if taunix_core::paths::control_socket().exists() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    let ui = SettingsWindow::new()?;
    taunix_theme::follow_language();
    slint::set_xdg_app_id(SETUP_APP_ID)?;
    taunix_theme::attach!(ui, back = || {}); // Setup has to be finished
    pages::connect(&ui);
    setup::start(&ui, steps, setup::first_run(seen.as_ref(), everything));
    load_look(&ui);
    taunix_devtools::register("main", &ui);
    taunix_devtools::serve("taunix-setup");
    ui.run()?;
    Ok(())
}

/// Select a page by name (empty or unknown = leave as it is).
fn open_page(ui: &SettingsWindow, name: &str) {
    if let Some(p) = instance::page_number(name.trim()) {
        let b = ui.global::<Backend>();
        b.set_page(p);
        b.invoke_page_opened(p);
    }
    let _ = ui.show(); // raise (the shell activates the window)
}

/// Colours, wallpaper and text size of the system into this window's Theme (rendering happens off-thread).
/// Blend the colours to those of wallpaper `seed` (no rendering needed).
pub fn fade_colours(ui: &SettingsWindow, seed: u64) {
    let weak = ui.as_weak();
    taunix_theme::fade::fade_scheme(taunix_wallpaper::scheme_of(seed), move |s| {
        if let Some(ui) = weak.upgrade() {
            taunix_theme::apply_colours!(ui.global::<Theme>(), s);
        }
    });
}

pub fn load_look(ui: &SettingsWindow) {
    let weak = ui.as_weak();
    worker::spawn(move || {
        let look = Look::current((1280, 800)).ok();
        let _ = weak.upgrade_in_event_loop(move |ui| {
            if let Some(look) = look {
                taunix_theme::apply!(ui.global::<Theme>(), &look);
                // later changes blend from here
                let scheme = look.scheme.clone();
                taunix_theme::fade::fade_scheme(scheme, |_| {});
            }
        });
    });
}

/// Drives the real windows with the software renderer and synthetic input (no display needed):
/// `cargo test -p taunix-settings --features shot`.
#[cfg(all(test, feature = "shot"))]
mod uitest {
    use super::*;
    use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
    use slint::platform::{PointerEventButton, WindowEvent};
    use std::cell::RefCell;
    use std::rc::Rc;

    struct P(Rc<MinimalSoftwareWindow>);
    impl slint::platform::Platform for P {
        fn create_window_adapter(&self) -> Result<Rc<dyn slint::platform::WindowAdapter>, slint::PlatformError> {
            Ok(self.0.clone())
        }
    }

    pub struct Rig {
        pub win: Rc<MinimalSoftwareWindow>,
        pub ui: SettingsWindow,
    }

    thread_local! {
        /// the platform can be set once per thread: every window of a test thread is this one
        static WIN: Rc<MinimalSoftwareWindow> = {
            let win = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
            slint::platform::set_platform(Box::new(P(win.clone()))).map_err(|e| format!("{e:?}")).unwrap();
            win.set_size(slint::PhysicalSize::new(1280, 800));
            win
        };
    }

    pub fn rig() -> Rig {
        let win = WIN.with(|w| w.clone());
        let ui = SettingsWindow::new().unwrap();
        taunix_theme::follow_language();
        ui.show().unwrap();
        Rig { win, ui }
    }

    impl Rig {
        pub fn settle(&self) {
            for _ in 0..6 {
                slint::platform::update_timers_and_animations();
                self.win.request_redraw();
                self.win.draw_if_needed(|r| {
                    let mut buf = vec![slint::Rgb8Pixel::default(); 1280 * 800];
                    r.render(&mut buf, 1280);
                });
            }
        }
        pub fn type_text(&self, s: &str) {
            for c in s.chars() {
                let t: slint::SharedString = c.to_string().into();
                self.win.dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
                self.win.dispatch_event(WindowEvent::KeyReleased { text: t });
            }
            self.settle();
        }
        pub fn key(&self, k: slint::platform::Key) {
            let t: slint::SharedString = k.into();
            self.win.dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
            self.win.dispatch_event(WindowEvent::KeyReleased { text: t });
            self.settle();
        }
        pub fn tap(&self, x: f32, y: f32) {
            let position = slint::LogicalPosition::new(x, y);
            self.win.dispatch_event(WindowEvent::PointerMoved { position });
            self.win.dispatch_event(WindowEvent::PointerPressed { position, button: PointerEventButton::Left });
            self.win.dispatch_event(WindowEvent::PointerReleased { position, button: PointerEventButton::Left });
            self.settle();
        }
    }

    #[test]
    fn setup_wifi_password_popup_takes_typing() {
        let r = rig();
        let b = r.ui.global::<Backend>();
        b.set_setup(true);
        b.set_setup_count(3);
        b.set_setup_pos(0);
        b.set_setup_page(0);
        let got: Rc<RefCell<Vec<(String, bool)>>> = Rc::default();
        let g = got.clone();
        b.on_answer_password(move |pw, ok| g.borrow_mut().push((pw.to_string(), ok)));
        b.set_ask_password("Home".into());
        r.settle();
        // the popup is up: typing goes into its field without tapping it first
        r.type_text("hunter22x");
        r.key(slint::platform::Key::Return);
        assert_eq!(got.borrow().as_slice(), &[("hunter22x".to_string(), true)], "the password typed into the popup must arrive");
    }

    #[test]
    fn tapping_the_popup_field_then_typing() {
        let r = rig();
        let b = r.ui.global::<Backend>();
        b.set_setup(true);
        b.set_setup_count(3);
        b.set_setup_pos(0);
        b.set_setup_page(0);
        let got: Rc<RefCell<Vec<(String, bool)>>> = Rc::default();
        let g = got.clone();
        b.on_answer_password(move |pw, ok| g.borrow_mut().push((pw.to_string(), ok)));
        b.set_ask_password("Home".into());
        r.settle();
        r.tap(640.0, 226.0);
        r.type_text("hunter22x");
        r.key(slint::platform::Key::Return);
        assert_eq!(got.borrow().as_slice(), &[("hunter22x".to_string(), true)]);
    }

    impl Rig {
        /// The window as a PNG (for looking at).
        pub fn png(&self, path: &str) {
            self.settle();
            let mut buf = vec![slint::Rgb8Pixel::default(); 1280 * 800];
            self.win.request_redraw();
            self.win.draw_if_needed(|r| {
                r.render(&mut buf, 1280);
            });
            let rgb: Vec<u8> = buf.iter().flat_map(|p| [p.r, p.g, p.b]).collect();
            taunix_wallpaper::write_png(&taunix_wallpaper::Image { w: 1280, h: 800, rgb }, std::path::Path::new(path)).unwrap();
        }
    }

    type Sent = Rc<RefCell<Vec<(String, String, String, String)>>>;

    fn accounts_rig(kind: &str) -> (Rig, Sent) {
        let r = rig();
        let b = r.ui.global::<Backend>();
        b.set_page(9);
        b.set_acc_online(true);
        b.set_acc_ms_ready(true);
        b.set_acc_kind(kind.into());
        b.set_acc_view("form".into());
        let sent: Sent = Rc::default();
        let s = sent.clone();
        b.on_acc_submit(move |n, u, us, se| s.borrow_mut().push((n.to_string(), u.to_string(), us.to_string(), se.to_string())));
        r.settle();
        (r, sent)
    }

    fn shots() -> Option<String> {
        std::env::var("TAUNIX_UITEST_SHOTS").ok()
    }

    #[test]
    fn passcode_entry_covers_the_window() {
        let r = rig();
        let b = r.ui.global::<Backend>();
        b.set_page(5);
        b.set_pc_enabled(true);
        b.set_pc_step("current".into());
        b.set_pc_title("Change passcode".into());
        b.set_pc_prompt("Enter your current passcode".into());
        b.set_pc_length(6);
        b.set_pc_filled(2);
        r.settle();
        if let Some(d) = shots() {
            r.png(&format!("{d}/passcode-change.png"));
        }
        b.set_pc_step("new".into());
        b.set_pc_prompt("Choose a passcode of 4 to 32 digits".into());
        b.set_pc_length(0);
        b.set_pc_filled(5);
        r.settle();
        if let Some(d) = shots() {
            r.png(&format!("{d}/passcode-new.png"));
        }
    }

    #[test]
    fn account_popups_take_typing_at_once_and_enter_moves_on() {
        // (kind, what is typed with Enter after each, what is sent)
        let cases: &[(&str, &[&str], (&str, &str, &str, &str))] = &[
            ("claude", &["sk-ant-x1"], ("", "", "", "sk-ant-x1")),
            ("icloud", &["me@icloud.com", "abcd-efgh"], ("", "", "me@icloud.com", "abcd-efgh")),
            ("caldav", &["cal.example.org", "me", "pw"], ("", "cal.example.org", "me", "pw")),
            ("ics", &["https://x.org/a.ics", "Fixtures"], ("Fixtures", "https://x.org/a.ics", "", "")),
            ("homeassistant", &["http://ha.local:8123", "tok"], ("", "http://ha.local:8123", "", "tok")),
        ];
        for (kind, typed, want) in cases {
            let (r, sent) = accounts_rig(kind);
            if let Some(d) = shots() {
                r.png(&format!("{d}/popup-{kind}.png"));
            }
            if *kind == "claude" {
                // Enter with nothing typed adds nothing
                r.key(slint::platform::Key::Return);
                assert!(sent.borrow().is_empty(), "{kind}: nothing to add yet");
            }
            for t in typed.iter() {
                r.type_text(t);
                r.key(slint::platform::Key::Return);
            }
            let want = (want.0.to_string(), want.1.to_string(), want.2.to_string(), want.3.to_string());
            assert_eq!(sent.borrow().as_slice(), &[want], "{kind}");
        }
    }

    #[test]
    fn pictures_of_the_accounts_screens() {
        let Some(d) = shots() else { return };
        let r = rig();
        let b = r.ui.global::<Backend>();
        b.set_page(9);
        b.set_acc_online(true);
        b.set_acc_ms_ready(true);
        b.set_acc_rows(Rc::new(slint::VecModel::from(vec![
            AccountRow { id: 1, title: "me@gmail.com".into(), subtitle: "Google · 3 calendars".into(), kind: "google".into(), error: false },
            AccountRow { id: 2, title: "Home".into(), subtitle: "Home Assistant".into(), kind: "homeassistant".into(), error: false },
        ])).into());
        r.png(&format!("{d}/accounts-list.png"));
        b.set_acc_view("add".into());
        r.png(&format!("{d}/accounts-add.png"));
        b.set_acc_kind("microsoft".into());
        b.set_acc_view("microsoft".into());
        b.set_acc_login_stage("code".into());
        b.set_acc_ms_code("ABCD1234".into());
        b.set_acc_ms_url("microsoft.com/devicelogin".into());
        r.png(&format!("{d}/popup-microsoft.png"));
        b.set_acc_kind("google".into());
        b.set_acc_view("google".into());
        b.set_acc_login_stage("starting".into());
        r.png(&format!("{d}/google-starting.png"));
        b.set_acc_login_stage("error".into());
        b.set_acc_error("Sign-in was declined.".into());
        r.png(&format!("{d}/google-error.png"));
    }

    #[test]
    fn google_is_greyed_out_in_a_build_without_it() {
        let r = rig();
        let b = r.ui.global::<Backend>();
        b.set_page(9);
        b.set_acc_online(true);
        b.set_acc_view("add".into());
        let chosen: Rc<RefCell<Vec<String>>> = Rc::default();
        let c = chosen.clone();
        b.on_acc_choose(move |k| c.borrow_mut().push(k.to_string()));
        b.set_acc_google(false);
        if let Some(d) = shots() {
            r.png(&format!("{d}/accounts-add-no-google.png"));
        }
        r.tap(840.0, 213.0);
        assert!(chosen.borrow().is_empty(), "a greyed row does nothing");
        b.set_acc_google(true);
        r.settle();
        r.tap(840.0, 213.0);
        assert_eq!(chosen.borrow().as_slice(), &["google".to_string()]);
    }
}
