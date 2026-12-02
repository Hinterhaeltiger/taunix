//! Hello: the smallest Taunus app. Only `taunus-app` is used.
use taunus_app::{App, Context, ComponentHandle};

taunus_app::main!(HelloApp, HelloWindow);

struct HelloApp;

impl App for HelloApp {
    type Window = HelloWindow;

    fn create(ui: &HelloWindow, _cx: &Context) -> HelloApp {
        let weak = ui.as_weak();
        ui.global::<Hello>().on_greet(move || {
            let ui = weak.unwrap();
            let h = ui.global::<Hello>();
            h.set_count(h.get_count() + 1);
        });
        HelloApp
    }
}
