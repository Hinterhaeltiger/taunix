//! For an app's build.rs (feature `build`): compile a `.slint` file that imports `@taunix/...`.
use std::collections::HashMap;

pub fn config() -> slint_build::CompilerConfiguration {
    config_with(&[])
}

/// Like [`config`], with more `@name` libraries (e.g. `("browser", taunix-browser's ui dir)` for its WebView).
pub fn config_with(libs: &[(&str, &str)]) -> slint_build::CompilerConfiguration {
    let mut paths = HashMap::from([("taunix".to_string(), std::path::PathBuf::from(crate::SLINT_DIR))]);
    for (name, dir) in libs {
        paths.insert(name.to_string(), dir.into());
    }
    slint_build::CompilerConfiguration::new()
        .with_library_paths(paths)
        // element names and ids for taunix-devtools (layout bounds, `tdt layout`)
        .with_debug_info(true)
}

pub fn compile(ui: &str) -> Result<(), slint_build::CompileError> {
    slint_build::compile_with_config(ui, config())
}

pub fn compile_with(ui: &str, libs: &[(&str, &str)]) -> Result<(), slint_build::CompileError> {
    slint_build::compile_with_config(ui, config_with(libs))
}
