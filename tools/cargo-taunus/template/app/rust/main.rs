use taunus_app::{App, ComponentHandle, Context};

taunus_app::main!({pascal}App, {pascal}Window);

struct {pascal}App;

impl App for {pascal}App {
    type Window = {pascal}Window;

    fn create(ui: &{pascal}Window, _cx: &Context) -> {pascal}App {
        let weak = ui.as_weak();
        ui.global::<{pascal}>().on_greet(move || {
            let ui = weak.unwrap();
            let g = ui.global::<{pascal}>();
            g.set_count(g.get_count() + 1);
        });
        {pascal}App
    }
}
