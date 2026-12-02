//! Developer options that live inside every Taunus Slint app.
//!
//! - **Layout bounds** (Settings > Developer, like Android's "Show layout bounds"): every element's
//!   rectangle is outlined on top of the frame; touch areas in blue, everything else in red.
//! - **Layout dump**: the element tree of each visible window as Slint-like markup, with the values
//!   that are on screen right now (texts, colours, sizes) instead of the bindings. `tdt layout`
//!   collects it from every app over a socket in `$XDG_RUNTIME_DIR/taunus-devtools/`.
//! - **Rendering hooks**: a window has one rendering notifier; [`on_render`] shares it (fps counter,
//!   bounds overlay).
//!
//! An app calls [`register`] for each window once, and [`serve`] once. The element tree needs debug
//! info in the generated code (`taunus_theme::build::compile` turns it on).
mod bounds;
mod hooks;
mod server;
mod tree;

pub use hooks::on_render;
pub use server::{serve, socket_dir};
pub use tree::dump;

use slint::ComponentHandle;
use std::cell::RefCell;

/// A registered window: its name in dumps and how to reach it (weak: windows may go away).
struct Entry {
    name: String,
    get: Box<dyn Fn(&mut dyn FnMut(&slint::Window))>,
}

thread_local! {
    static WINDOWS: RefCell<Vec<Entry>> = const { RefCell::new(Vec::new()) };
}

/// Make a window known to the dump and draw the layout bounds on it when they are on.
pub fn register<C: ComponentHandle + 'static>(name: &str, component: &C) {
    let weak = component.as_weak();
    let w2 = weak.clone();
    bounds::attach(
        component.window(),
        Box::new(move || {
            let c = w2.upgrade()?;
            let win = c.window();
            let s = win.size();
            Some((tree::bounds(win), (s.width, s.height), win.scale_factor()))
        }),
    );
    WINDOWS.with(|w| {
        w.borrow_mut().push(Entry {
            name: name.into(),
            get: Box::new(move |f| {
                if let Some(c) = weak.upgrade() {
                    f(c.window());
                }
            }),
        })
    });
}

/// Every registered window that is shown, as markup (one block per window).
pub fn dump_all(app: &str) -> String {
    let mut out = String::new();
    WINDOWS.with(|w| {
        for e in w.borrow().iter() {
            (e.get)(&mut |win| {
                if win.is_visible() {
                    out += &tree::dump(win, app, &e.name);
                    out.push('\n');
                }
            });
        }
    });
    out
}

/// Ask every registered window to draw again (the bounds overlay was switched).
fn redraw_all() {
    WINDOWS.with(|w| {
        for e in w.borrow().iter() {
            (e.get)(&mut |win| win.request_redraw());
        }
    });
}
