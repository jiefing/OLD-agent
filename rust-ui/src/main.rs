#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod core_client;
mod dialogs;
mod icon;
mod native_menu;
mod types;
mod win98;

use app::Agent98App;
use core_client::{check_data_writable, resolve_core_paths, CoreClient};
use serde_json::json;

fn show_fatal_error(title: &str, message: &str, is_smoke: bool) {
    eprintln!("[OLD agent] {title}: {message}");
    if !is_smoke {
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title(title)
            .set_description(message)
            .set_buttons(rfd::MessageButtons::Ok)
            .show();
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let is_smoke = args.iter().any(|a| a == "--smoke-test")
        || std::env::var("AGENT98_SMOKE_EXIT").ok().as_deref() == Some("1");
    let screenshot_dir = args
        .iter()
        .position(|a| a == "--screenshot-dir")
        .and_then(|i| args.get(i + 1))
        .map(std::path::PathBuf::from);

    let paths = match resolve_core_paths() {
        Ok(p) => p,
        Err(msg) => {
            show_fatal_error("OLD agent 启动失败", &msg, is_smoke);
            std::process::exit(1);
        }
    };

    if let Err(msg) = check_data_writable(&paths.app_root) {
        show_fatal_error("OLD agent - 程序目录不可写", &msg, is_smoke);
        std::process::exit(1);
    }

    let core = match CoreClient::spawn(&paths) {
        Ok(c) => c,
        Err(msg) => {
            show_fatal_error("OLD agent - 无法启动核心服务", &msg, is_smoke);
            std::process::exit(1);
        }
    };

    if is_smoke {
        let info = core.request_blocking("app.info", json!({}));
        let presets = core.request_blocking("providers.presets", json!({}));
        core.shutdown();
        match (info, presets) {
            (Ok(info_val), Ok(presets_val)) => {
                let count = presets_val.as_array().map(|a| a.len()).unwrap_or(0);
                println!(
                    "{}",
                    json!({
                        "smokeOk": true,
                        "nativeRust": true,
                        "appRoot": paths.app_root.to_string_lossy(),
                        "presetsCount": count,
                        "info": info_val
                    })
                );
                std::process::exit(0);
            }
            (Err(e), _) | (_, Err(e)) => {
                eprintln!("[OLD agent] smoke test failed: {e}");
                std::process::exit(1);
            }
        }
    }

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("")
            .with_icon(icon::build_window_icon())
            .with_decorations(false)
            .with_inner_size([980.0, 700.0])
            .with_min_inner_size([720.0, 500.0]),
        ..Default::default()
    };

    let run_result = eframe::run_native(
        "OLD agent",
        native_options,
        Box::new(move |cc| {
            win98::configure_win98_style(&cc.egui_ctx);
            core.set_repaint_ctx(cc.egui_ctx.clone());
            let mut app = Agent98App::new(core);
            if let Some(dir) = screenshot_dir {
                app.enable_screenshot_tour(dir);
            }
            Ok(Box::new(app))
        }),
    );

    if let Err(err) = run_result {
        show_fatal_error("OLD agent 窗口启动失败", &err.to_string(), false);
        std::process::exit(1);
    }
}
