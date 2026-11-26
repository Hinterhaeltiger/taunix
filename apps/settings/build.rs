fn main() {
    // the browser widget (WebView) for Google's sign-in page
    taunix_theme::build::compile_with("ui/app.slint", &[("browser", "../browser/ui")]).unwrap();
}
