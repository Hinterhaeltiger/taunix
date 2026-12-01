//! taunix-gallery [--seed N] [--shot DIR [--form-factor tv]]: every widget, arranged like the real screens, with the colours of a
//! freshly rendered wallpaper. The toolbar switches pages, renders a new wallpaper and cycles the
//! text size. Does not touch settings.json. On the device it is an app of debug builds only (xtask).
taunix_i18n::load!();
use slint::ComponentHandle;
use taunix_theme::Look;
use taunix_core::settings::TEXT_STEPS;
use taunix_wallpaper as wp;

slint::include_modules!();

#[cfg(test)]
mod focus_tests;

fn random_seed() -> u64 {
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64);
    (t ^ (t >> 17) ^ std::process::id() as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) % 1_000_000
}

type Loaded = std::io::Result<(Look, u128)>;

fn render(seed: u64) -> Loaded {
    let t = std::time::Instant::now();
    let look = Look::for_seed(seed, (1280, 800))?;
    Ok((look, t.elapsed().as_millis()))
}

fn apply(ui: &Gallery, seed: u64, res: Loaded) {
    ui.set_busy(false);
    match res {
        Ok((look, ms)) => {
            let scale = ui.global::<Theme>().get_text_scale(); // the toolbar's text size, not settings.json
            taunix_theme::apply!(ui.global::<Theme>(), &look);
            ui.global::<Theme>().set_text_scale(scale);
            ui.set_info(taunix_i18n::t!("gallery.info", seed, ms, wp::hex(look.scheme.accent)).into());
        }
        Err(e) => ui.set_info(taunix_i18n::t!("gallery.wallpaper-error", e).into()),
    }
}

/// Render (or reuse) a wallpaper off the UI thread, then apply image + colours.
fn load(ui: &Gallery, seed: u64) {
    ui.set_busy(true);
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let res = render(seed);
        let _ = weak.upgrade_in_event_loop(move |ui| apply(&ui, seed, res));
    });
}

/// --shot DIR: draw every page with the software renderer into DIR/<page>.png (no window). With `tv`: the
/// TV look on its 1280×720 canvas, every element drawn focused.
fn shots(dir: &std::path::Path, seed: u64, step: usize, tv: bool) -> Result<(), Box<dyn std::error::Error>> {
    use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
    use std::rc::Rc;
    struct P(Rc<MinimalSoftwareWindow>);
    impl slint::platform::Platform for P {
        fn create_window_adapter(&self) -> Result<Rc<dyn slint::platform::WindowAdapter>, slint::PlatformError> {
            Ok(self.0.clone())
        }
    }
    let (w, h) = (1280u32, if tv { 720u32 } else { 800 });
    let win = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(P(win.clone()))).map_err(|e| format!("{e:?}"))?;
    win.set_size(slint::PhysicalSize::new(w, h));
    let ui = Gallery::new()?;
    taunix_theme::follow_language();
    ui.global::<Theme>().set_text_scale(TEXT_STEPS[step.min(4)].1);
    ui.set_text_step(step.min(4) as i32);
    apply(&ui, seed, render(seed));
    if tv {
        ui.set_form(1);
        ui.global::<Focus>().set_preview_all(true);
    }
    ui.show()?;
    std::fs::create_dir_all(dir)?;
    ui.set_camera_state(CameraState::Missing);
    for (i, name) in ["home", "settings", "lock", "controls", "overlays", "camera"].iter().enumerate() {
        ui.set_page(i as i32);
        for _ in 0..12 {
            slint::platform::update_timers_and_animations();
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        win.request_redraw();
        let mut buf = vec![slint::Rgb8Pixel::default(); (w * h) as usize];
        win.draw_if_needed(|r| {
            r.render(&mut buf, w as usize);
        });
        let rgb: Vec<u8> = buf.iter().flat_map(|p| [p.r, p.g, p.b]).collect();
        wp::write_png(&wp::Image { w: w as usize, h: h as usize, rgb }, &dir.join(format!("{name}.png")))?;
    }
    Ok(())
}

fn main() -> Result<(), slint::PlatformError> {
    let mut args = std::env::args().skip(1);
    let (mut seed, mut shot, mut step, mut fb, mut tv) = (None, None, 1usize, false, false);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--seed" => seed = args.next().and_then(|v| v.parse().ok()),
            "--shot" => shot = args.next().map(std::path::PathBuf::from),
            "--text-step" => step = args.next().and_then(|v| v.parse().ok()).unwrap_or(1),
            "--fb" => fb = true,
            "--form-factor" => tv = args.next().as_deref() == Some("tv"),
            _ => {}
        }
    }
    if let Some(dir) = shot {
        if let Err(e) = shots(&dir, seed.unwrap_or_else(random_seed), step, tv) {
            eprintln!("taunix-gallery: {e}");
            std::process::exit(1);
        }
        return Ok(());
    }
    let no_display = std::env::var_os("WAYLAND_DISPLAY").is_none() && std::env::var_os("DISPLAY").is_none();
    let use_fb = fb || (no_display && taunix_fb::available());
    if use_fb {
        taunix_fb::init()?;
    }
    let ui = Gallery::new()?;
    taunix_theme::follow_language();
    if !use_fb {
        slint::set_xdg_app_id("org.taunix.Gallery")?;
    }
    taunix_theme::attach!(ui);
    taunix_devtools::register("main", &ui);
    taunix_devtools::serve("taunix-gallery");
    let set_step = {
        let weak = ui.as_weak();
        move |s: i32| {
            if let Some(ui) = weak.upgrade() {
                let s = (s.max(0) as usize).min(TEXT_STEPS.len() - 1);
                ui.global::<Theme>().set_text_scale(TEXT_STEPS[s].1);
            }
        }
    };
    set_step(ui.get_text_step());
    ui.on_text_step_changed(set_step);
    {
        let weak = ui.as_weak();
        ui.on_new_wallpaper(move || {
            if let Some(ui) = weak.upgrade() {
                load(&ui, random_seed());
            }
        });
    }
    // the camera runs only while its page is shown
    let camera = std::cell::RefCell::new(None::<taunix_camera::Viewfinder>);
    {
        let weak = ui.as_weak();
        ui.on_page_changed(move |page| {
            let on = page == 5;
            if on == camera.borrow().is_some() {
                return;
            }
            *camera.borrow_mut() = None; // stops the old one first
            if on {
                let weak = weak.clone();
                *camera.borrow_mut() = Some(taunix_camera::Viewfinder::start(move |state, frame| {
                    let Some(ui) = weak.upgrade() else { return };
                    if let taunix_camera::State::Error(e) = &state {
                        ui.set_camera_message(e.into());
                    }
                    ui.set_camera_state(taunix_camera::view_state!(CameraState, state));
                    if let Some(f) = frame {
                        ui.set_camera_frame(f);
                    }
                }));
            }
        });
    }
    load(&ui, seed.unwrap_or_else(random_seed));
    let weak = ui.as_weak();
    let _fps = taunix_perf::attach(ui.window(), "gallery", move |t| {
        if let Some(ui) = weak.upgrade() {
            ui.set_fps(t);
        }
    });
    eprintln!("taunix-gallery: fps log {}", taunix_perf::log_path("gallery").display());
    ui.run()
}
