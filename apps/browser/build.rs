fn main() {
    taunus_theme::build::compile_with("ui/app.slint", &[("browser", "ui")]).unwrap();
}
