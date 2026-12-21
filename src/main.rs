#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(feature = "gui")]
mod ui;

pub use uma_gm_coach::{core, data, platform, state, vision};

#[cfg(feature = "gui")]
fn main() -> eframe::Result<()> {
    platform::init_dpi_awareness();
    let opts = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Uma GM Coach — Read-Only Rust Overlay")
            .with_inner_size([1120.0, 760.0])
            .with_min_inner_size([340.0, 480.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Uma GM Coach",
        opts,
        Box::new(|cc| Ok(Box::new(ui::CoachApp::new(cc)))),
    )
}

#[cfg(not(feature = "gui"))]
fn main() {
    println!("uma_gm_coach built without `gui` feature. Run `cargo test --no-default-features` or build with default features for the native GUI.");
}
