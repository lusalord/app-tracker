use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use chrono::Local;
use eframe::egui;
use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{TrayIconBuilder, TrayIconEvent};

use crate::storage::StorageData;
use crate::tracker;

struct SharedState {
    storage: StorageData,
    current_process: Option<String>,
    tracking: bool,
    last_save: Instant,
    unsaved: bool,
}

pub struct TrackerApp {
    state: Arc<Mutex<SharedState>>,
    save_path: Arc<PathBuf>,
    search: String,
    running_procs: Vec<String>,
    procs_refreshed: Instant,
    // 트레이 아이콘 (Drop되면 아이콘이 사라지므로 유지)
    _tray: tray_icon::TrayIcon,
    open_id: tray_icon::menu::MenuId,
    quit_id: tray_icon::menu::MenuId,
    should_quit: bool,
}

impl TrackerApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // 맑은 고딕 폰트 등록
        let mut fonts = egui::FontDefinitions::default();
        if let Ok(font_data) = std::fs::read(r"C:\Windows\Fonts\malgun.ttf") {
            fonts.font_data.insert(
                "malgun_gothic".to_owned(),
                egui::FontData::from_owned(font_data),
            );
            for family in [&egui::FontFamily::Proportional, &egui::FontFamily::Monospace] {
                fonts
                    .families
                    .entry(family.clone())
                    .or_default()
                    .insert(0, "malgun_gothic".to_owned());
            }
        }
        cc.egui_ctx.set_fonts(fonts);

        let save_path = Arc::new(data_save_path());
        let storage = StorageData::load(&save_path);

        let state = Arc::new(Mutex::new(SharedState {
            storage,
            current_process: None,
            tracking: true,
            last_save: Instant::now(),
            unsaved: false,
        }));

        // 백그라운드 추적 스레드 (창이 숨겨져도 계속 실행)
        {
            let state = Arc::clone(&state);
            let save_path = Arc::clone(&save_path);
            let ctx = cc.egui_ctx.clone();
            std::thread::spawn(move || loop {
                std::thread::sleep(Duration::from_secs(1));
                let proc = tracker::get_foreground_process();
                let today = Local::now().format("%Y-%m-%d").to_string();
                {
                    let mut s = state.lock().unwrap();
                    s.current_process = proc.clone();
                    if s.tracking {
                        if let Some(ref p) = proc {
                            if s.storage.tracked_apps.contains(p) {
                                s.storage.add_time(&today, p, 1);
                                s.unsaved = true;
                            }
                        }
                    }
                    if s.unsaved && s.last_save.elapsed() >= Duration::from_secs(30) {
                        s.storage.save(&save_path);
                        s.unsaved = false;
                        s.last_save = Instant::now();
                    }
                }
                // 창이 숨겨진 상태에서도 update()가 호출되도록 repaint 요청
                ctx.request_repaint();
            });
        }

        // 트레이 아이콘 + 메뉴 생성
        let tray_menu = Menu::new();
        let open_item = MenuItem::new("열기", true, None);
        let quit_item = MenuItem::new("종료", true, None);
        tray_menu.append(&open_item).unwrap();
        tray_menu.append(&quit_item).unwrap();
        let open_id = open_item.id().clone();
        let quit_id = quit_item.id().clone();

        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(tray_menu))
            .with_tooltip("앱 사용 시간 추적기")
            .with_icon(make_tray_icon())
            .build()
            .expect("트레이 아이콘 생성 실패");

        let running_procs = tracker::get_running_processes();

        Self {
            state,
            save_path: Arc::new(data_save_path()),
            search: String::new(),
            running_procs,
            procs_refreshed: Instant::now(),
            _tray: tray,
            open_id,
            quit_id,
            should_quit: false,
        }
    }
}

fn data_save_path() -> PathBuf {
    std::env::var("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("AppTracker")
        .join("data.json")
}

fn fmt_secs(secs: u64) -> String {
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    if h > 0 {
        format!("{h:02}시간 {m:02}분 {s:02}초")
    } else {
        format!("{m:02}분 {s:02}초")
    }
}

/// 트레이 아이콘용 32×32 RGBA 이미지 생성 (파란 원)
fn make_tray_icon() -> tray_icon::Icon {
    const SIZE: u32 = 32;
    let mut rgba = vec![0u8; (SIZE * SIZE * 4) as usize];
    let cx = (SIZE as f32 - 1.0) / 2.0;
    let cy = (SIZE as f32 - 1.0) / 2.0;
    let r = SIZE as f32 / 2.0 - 1.5;

    for y in 0..SIZE {
        for x in 0..SIZE {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let d = (dx * dx + dy * dy).sqrt();
            let i = ((y * SIZE + x) * 4) as usize;
            if d <= r {
                rgba[i] = 66;
                rgba[i + 1] = 133;
                rgba[i + 2] = 244;
                rgba[i + 3] = 255;
            }
        }
    }
    tray_icon::Icon::from_rgba(rgba, SIZE, SIZE).expect("아이콘 생성 실패")
}

impl eframe::App for TrackerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // ── 트레이 아이콘 클릭 → 창 열기 ──────────────────────────
        while let Ok(event) = TrayIconEvent::receiver().try_recv() {
            if let TrayIconEvent::Click { .. } = event {
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
        }

        // ── 트레이 메뉴 이벤트 ────────────────────────────────────
        while let Ok(event) = MenuEvent::receiver().try_recv() {
            if event.id == self.open_id {
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            } else if event.id == self.quit_id {
                self.should_quit = true;
                // 종료 전 즉시 저장
                if let Ok(s) = self.state.lock() {
                    s.storage.save(&self.save_path);
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }

        // ── X 버튼 → 트레이로 숨기기 (실제 종료 X) ───────────────
        if ctx.input(|i| i.viewport().close_requested()) {
            if !self.should_quit {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
                return; // UI 렌더링 건너뜀
            }
        }

        // ── 프로세스 목록 5초마다 갱신 ────────────────────────────
        if self.procs_refreshed.elapsed() > Duration::from_secs(5) {
            self.running_procs = tracker::get_running_processes();
            self.procs_refreshed = Instant::now();
        }

        let (current_proc, tracking, today_data, tracked_apps) = {
            let s = self.state.lock().unwrap();
            let today = Local::now().format("%Y-%m-%d").to_string();
            let today_data: Vec<(String, u64, u64)> = s
                .storage
                .tracked_apps
                .iter()
                .map(|app| {
                    (
                        app.clone(),
                        s.storage.get_today(&today, app),
                        s.storage.get_total(app),
                    )
                })
                .collect();
            (
                s.current_process.clone(),
                s.tracking,
                today_data,
                s.storage.tracked_apps.clone(),
            )
        };

        // ── 상단 패널 ──────────────────────────────────────────────
        egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.heading("앱 사용 시간 추적기");
                ui.separator();
                ui.label("현재 활성:");
                match &current_proc {
                    Some(proc) if tracked_apps.contains(proc) => {
                        ui.colored_label(egui::Color32::from_rgb(80, 220, 80), "●");
                        ui.strong(proc);
                    }
                    Some(proc) => {
                        ui.label("○");
                        ui.label(proc);
                    }
                    None => {
                        ui.label("—");
                    }
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("💾 저장").clicked() {
                        let mut s = self.state.lock().unwrap();
                        s.storage.save(&self.save_path);
                        s.unsaved = false;
                        s.last_save = Instant::now();
                    }
                    let (label, color) = if tracking {
                        ("⏸ 일시정지", egui::Color32::from_rgb(255, 180, 50))
                    } else {
                        ("▶ 추적 시작", egui::Color32::from_rgb(80, 220, 80))
                    };
                    if ui.add(egui::Button::new(label).fill(color)).clicked() {
                        self.state.lock().unwrap().tracking = !tracking;
                    }
                });
            });
            ui.add_space(2.0);
            // 트레이 안내 문구
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("✕ 버튼을 누르면 트레이로 최소화됩니다. 종료하려면 트레이 아이콘 우클릭 → 종료")
                        .small()
                        .color(egui::Color32::GRAY),
                );
            });
            ui.add_space(4.0);
        });

        // ── 왼쪽 패널 — 추적 앱 목록 ──────────────────────────────
        egui::SidePanel::left("tracked_panel")
            .resizable(true)
            .min_width(260.0)
            .default_width(300.0)
            .show(ctx, |ui| {
                ui.add_space(6.0);
                ui.heading("추적 중인 앱");
                ui.separator();

                if today_data.is_empty() {
                    ui.add_space(20.0);
                    ui.vertical_centered(|ui| {
                        ui.label("추적 중인 앱이 없습니다.");
                        ui.label("오른쪽에서 앱을 추가하세요.");
                    });
                    return;
                }

                egui::ScrollArea::vertical().show(ui, |ui| {
                    let mut to_remove: Option<String> = None;

                    for (app, today_secs, total_secs) in &today_data {
                        let is_active = current_proc.as_deref() == Some(app.as_str());

                        ui.group(|ui| {
                            ui.horizontal(|ui| {
                                if is_active {
                                    ui.colored_label(egui::Color32::from_rgb(80, 220, 80), "●");
                                } else {
                                    ui.label("○");
                                }
                                ui.strong(app);
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui.small_button("🗑").clicked() {
                                            to_remove = Some(app.clone());
                                        }
                                    },
                                );
                            });

                            egui::Grid::new(format!("grid_{app}"))
                                .num_columns(2)
                                .spacing([8.0, 2.0])
                                .show(ui, |ui| {
                                    ui.label("오늘:");
                                    ui.monospace(fmt_secs(*today_secs));
                                    ui.end_row();
                                    ui.label("누적:");
                                    ui.monospace(fmt_secs(*total_secs));
                                    ui.end_row();
                                });
                        });
                        ui.add_space(4.0);
                    }

                    if let Some(app) = to_remove {
                        let mut s = self.state.lock().unwrap();
                        s.storage.tracked_apps.retain(|a| a != &app);
                        s.unsaved = true;
                    }
                });
            });

        // ── 중앙 패널 — 프로세스 추가 ─────────────────────────────
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(6.0);
            ui.heading("앱 추가");
            ui.separator();

            ui.horizontal(|ui| {
                ui.label("🔍 검색:");
                ui.text_edit_singleline(&mut self.search);
                if ui.button("🔄 새로고침").clicked() {
                    self.running_procs = tracker::get_running_processes();
                    self.procs_refreshed = Instant::now();
                }
            });

            ui.add_space(8.0);
            ui.label("현재 실행 중인 프로세스 (미추적 항목만 표시):");
            ui.separator();

            let search_lower = self.search.to_lowercase();
            let filtered: Vec<&String> = self
                .running_procs
                .iter()
                .filter(|p| {
                    !tracked_apps.contains(*p)
                        && (search_lower.is_empty() || p.contains(&search_lower))
                })
                .collect();

            if filtered.is_empty() {
                ui.add_space(12.0);
                ui.vertical_centered(|ui| {
                    ui.label("표시할 프로세스가 없습니다.");
                });
            } else {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for proc in filtered {
                        ui.horizontal(|ui| {
                            ui.label(proc);
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.button("+ 추적 추가").clicked() {
                                        let mut s = self.state.lock().unwrap();
                                        if !s.storage.tracked_apps.contains(proc) {
                                            s.storage.tracked_apps.push(proc.clone());
                                            s.unsaved = true;
                                        }
                                    }
                                },
                            );
                        });
                        ui.separator();
                    }
                });
            }
        });
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if let Ok(s) = self.state.lock() {
            s.storage.save(&self.save_path);
        }
    }
}
