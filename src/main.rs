#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod storage;
mod tracker;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("앱 사용 시간 추적기")
            .with_inner_size([800.0, 560.0])
            .with_min_inner_size([600.0, 400.0]),
        ..Default::default()
    };

    eframe::run_native(
        "앱 사용 시간 추적기",
        options,
        Box::new(|cc| Ok(Box::new(app::TrackerApp::new(cc)))),
    )
}
