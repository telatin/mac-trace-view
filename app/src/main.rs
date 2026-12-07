mod app;
mod format;
mod model;
mod recent;
mod ui;

use std::path::PathBuf;

fn main() -> eframe::Result<()> {
    let mut screenshot_path = None;
    let mut args = std::env::args().skip(1);
    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--screenshot" => {
                screenshot_path = args.next().map(PathBuf::from);
                if screenshot_path.is_none() {
                    eprintln!("--screenshot requires a PNG file path");
                    std::process::exit(2);
                }
            }
            "--help" | "-h" => {
                println!("SeqFu Trace View\n\nUsage: seqfu-trace-view [--screenshot <file.png>]");
                return Ok(());
            }
            _ => {
                eprintln!("Unknown argument: {argument}");
                std::process::exit(2);
            }
        }
    }

    let screenshot_mode = screenshot_path.is_some();
    #[allow(unused_mut)]
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("SeqFu Trace View")
        .with_inner_size([1440.0, 940.0])
        .with_min_inner_size([1100.0, 740.0])
        .with_active(!screenshot_mode);
    if let Ok(icon) = eframe::icon_data::from_png_bytes(app::APP_ICON_PNG) {
        viewport = viewport.with_icon(std::sync::Arc::new(icon));
    }

    #[cfg(target_os = "windows")]
    if screenshot_mode {
        viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);
    }

    #[allow(unused_mut)]
    let mut options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    #[cfg(target_os = "macos")]
    if screenshot_mode {
        use winit::platform::macos::EventLoopBuilderExtMacOS;
        options.event_loop_builder = Some(Box::new(|builder| {
            builder.with_activate_ignoring_other_apps(false);
        }));
    }

    eframe::run_native(
        "SeqFu Trace View",
        options,
        Box::new(move |creation_context| {
            Ok(Box::new(app::StudioApp::new(
                creation_context,
                screenshot_path,
            )))
        }),
    )
}
