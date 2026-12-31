#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]
extern crate gpui_kit as gpui;

mod app;
mod assets;
mod editor;
mod foundation;
mod state;
mod telemetry;
mod ui;
pub mod updates;
#[cfg(feature = "test-support")]
mod visual;

#[cfg(test)]
#[path = "../tests/mod.rs"]
mod tests;

fn main() -> anyhow::Result<()> {
    #[cfg(feature = "test-support")]
    if let Some(path) = std::env::var_os("RUSTPAD_CAPTURE_DIR") {
        return visual::capture(path.into());
    }
    let mut args = std::env::args_os().skip(1).peekable();
    if args.peek().is_some_and(|value| value == "--write-config-schema") {
        args.next();
        let path = args.next().ok_or_else(|| anyhow::anyhow!("Missing schema output path"))?;
        return Ok(std::fs::write(
            path,
            serde_json::to_string_pretty(&schemars::schema_for!(foundation::Settings))?,
        )?);
    }
    if let Err(error) = app::run(args) {
        rfd::MessageDialog::new()
            .set_title("Rustpad++")
            .set_level(rfd::MessageLevel::Error)
            .set_description(format!("Could not start the editor. {error:#}"))
            .show();
        return Err(error);
    }
    Ok(())
}
