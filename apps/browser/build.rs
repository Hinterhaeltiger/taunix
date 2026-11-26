fn main() {
    taunix_theme::build::compile_with("ui/app.slint", &[("browser", "ui")]).unwrap();
}
