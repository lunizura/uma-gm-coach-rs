use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

use eframe::egui::{self, Color32, ColorImage, CornerRadius, FontId, Pos2, Rect, RichText, Stroke, StrokeKind, TextureHandle, TextureOptions, Vec2};

use crate::core::{
    all_cards, analyze_tree, appearance_probs, apply_turn_choice, auto_build_deck,
    calc_parent_odds, course_preset_for_target, deck_telemetry, discounted_sp, eff_stat,
    effective_card_lb, eval_card_single_lb, evaluate_card_gm, evaluate_race_physics,
    evaluate_turn, find_card, get_phase, get_target, get_uma, grade_run_checkpoint,
    is_debuffer_target, lb_label, race_reward, simulate_deck_gm, simulate_training_gain,
    sort_slots_hint_pruning, white_spark_loop_odds, white_spark_proc_2_aprils, DistProf,
    GroundCond, PresentCard, RaceSimInput, RiskTag, TrainingSimInput, TreeStatus,
};
use crate::data::{
    card_lb_stats, CardType, CustomCard, FragColor, FragType, Rarity, Shard, EN_RED_BY_LVL,
    EVENTS, EVT_GAIN_BY_LVL, GM_BASE_TRAINING, HINT_DISCOUNTS, HINT_FREQ_BY_LVL, PHASES,
    STAMINA_MATRIX, STAT_NAMES, STAT_SHORT, TARGETS, TE_BY_LVL, UG_TRAPS, UMAS, UNIQUE_INHERITS,
};
use crate::platform::{self, WindowInfo};
use crate::state::{ActiveWisdom, AppProfile, RectNorm, RoiSet, SavedParent, SkillPlanItem, WhiteSparkEntry};
use crate::vision::{
    classify_shard_bar, crop_bgra_upscaled, detect_energy_pct, load_image_file, match_card,
    match_event, match_skills, match_uma, parse_fail_pct, parse_lv_to_lb_for_rarity, parse_mood,
    parse_phase_date, parse_sparks, parse_stats_row, parse_train_gain, RgbaFrame, ScanMode,
    ScanSummary,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    Coach,
    Cards,
    Uma,
    Parents,
    Events,
    Pvp,
    Calib,
}

enum WorkerCmd {
    ListWindows,
    ScanWindow { hwnd: isize, mode: ScanMode, rois: RoiSet, cards: Vec<crate::data::CardInfo>, keep_frame: bool },
    ScanFile { path: PathBuf, mode: ScanMode, rois: RoiSet, cards: Vec<crate::data::CardInfo> },
}

enum WorkerMsg {
    Windows(Vec<WindowInfo>),
    OcrStatus(String),
    ScanResult { summary: ScanSummary, preview: Option<RgbaFrame> },
    Error(String),
    Hotkey(platform::HotkeyEvents),
}

fn spawn_worker(ctx: egui::Context) -> (Sender<WorkerCmd>, Receiver<WorkerMsg>) {
    let (tx_cmd, rx_cmd) = mpsc::channel::<WorkerCmd>();
    let (tx_msg, rx_msg) = mpsc::channel::<WorkerMsg>();

    thread::spawn(move || {
        platform::init_worker_com();
        let ocr = platform::PlatformOcr::new();
        let _ = tx_msg.send(WorkerMsg::OcrStatus(ocr.status().to_string()));
        let _ = tx_msg.send(WorkerMsg::Windows(platform::list_windows()));
        ctx.request_repaint();

        loop {
            let hk = platform::poll_hotkeys();
            if hk.scan_turn || hk.scan_card || hk.scan_uma || hk.toggle_hud {
                let _ = tx_msg.send(WorkerMsg::Hotkey(hk));
                ctx.request_repaint();
            }

            match rx_cmd.recv_timeout(Duration::from_millis(40)) {
                Ok(WorkerCmd::ListWindows) => {
                    let _ = tx_msg.send(WorkerMsg::Windows(platform::list_windows()));
                    ctx.request_repaint();
                }
                Ok(WorkerCmd::ScanWindow { hwnd, mode, rois, cards, keep_frame }) => {
                    let t0 = Instant::now();
                    match platform::capture_window(hwnd) {
                        Ok(frame) => {
                            let summary = run_scan_pipeline(&frame, mode, &rois, &ocr, &cards, t0);
                            let preview = if keep_frame { Some(frame) } else { None };
                            let _ = tx_msg.send(WorkerMsg::ScanResult { summary, preview });
                        }
                        Err(e) => {
                            let _ = tx_msg.send(WorkerMsg::Error(e));
                        }
                    }
                    ctx.request_repaint();
                }
                Ok(WorkerCmd::ScanFile { path, mode, rois, cards }) => {
                    let t0 = Instant::now();
                    match load_image_file(&path) {
                        Ok(frame) => {
                            let summary = run_scan_pipeline(&frame, mode, &rois, &ocr, &cards, t0);
                            let _ = tx_msg.send(WorkerMsg::ScanResult { summary, preview: Some(frame) });
                        }
                        Err(e) => {
                            let _ = tx_msg.send(WorkerMsg::Error(e));
                        }
                    }
                    ctx.request_repaint();
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
        }
    });

    (tx_cmd, rx_msg)
}

fn ocr_rect(frame: &RgbaFrame, rect: &RectNorm, ocr: &platform::PlatformOcr, scale: u32) -> String {
    let (w, h, bgra) = crop_bgra_upscaled(frame, rect, scale);
    ocr.recognize_bgra(w, h, &bgra).unwrap_or_default()
}

fn run_scan_pipeline(
    frame: &RgbaFrame,
    mode: ScanMode,
    rois: &RoiSet,
    ocr: &platform::PlatformOcr,
    cards: &[crate::data::CardInfo],
    t0: Instant,
) -> ScanSummary {
    let mut sum = ScanSummary {
        mode: Some(mode),
        ..Default::default()
    };

    match mode {
        ScanMode::TrainingOrEvent => {
            sum.shards = classify_shard_bar(frame, &rois.shard_bar);
            sum.energy_pct = detect_energy_pct(frame, &rois.energy_bar);
            let date_txt = ocr_rect(frame, &rois.date_phase, ocr, 2);
            let mood_txt = ocr_rect(frame, &rois.mood_badge, ocr, 2);
            let stats_txt = ocr_rect(frame, &rois.stats_row, ocr, 2);
            let fail_txt = ocr_rect(frame, &rois.fail_pct, ocr, 2);
            let gain_txt = ocr_rect(frame, &rois.train_gains, ocr, 2);
            let evt_txt = ocr_rect(frame, &rois.event_title, ocr, 2);

            sum.phase_id = parse_phase_date(&date_txt).map(|s| s.to_string());
            sum.mood = parse_mood(&mood_txt).map(|s| s.to_string());
            sum.stats = parse_stats_row(&stats_txt);
            sum.fail_pct = parse_fail_pct(&fail_txt);
            sum.gain_est = parse_train_gain(&gain_txt);
            if let Some((ev, conf)) = match_event(&evt_txt) {
                sum.event_id = Some(ev.id.to_string());
                sum.event_conf = conf;
            }
            sum.raw_debug = vec![
                ("Date".into(), date_txt),
                ("Mood".into(), mood_txt),
                ("Stats".into(), stats_txt),
                ("Fail%".into(), fail_txt),
                ("Gains".into(), gain_txt),
                ("Event".into(), evt_txt),
            ];
            sum.status_msg = format!("Scanned Training/Event ({}×{})", frame.width, frame.height);
        }
        ScanMode::Card => {
            let txt = ocr_rect(frame, &rois.card_title, ocr, 2);
            if let Some((card, conf)) = match_card(&txt, cards) {
                let lb = parse_lv_to_lb_for_rarity(&txt, card.rarity);
                sum.card_match = Some((card, conf, lb));
            }
            sum.raw_debug = vec![("Card".into(), txt)];
            sum.status_msg = "Scanned Support Card".into();
        }
        ScanMode::Uma => {
            let txt = ocr_rect(frame, &rois.uma_title, ocr, 2);
            if let Some((uma, conf)) = match_uma(&txt) {
                sum.uma_id = Some(uma.id.to_string());
                sum.uma_conf = conf;
            }
            sum.raw_debug = vec![("Uma".into(), txt)];
            sum.status_msg = "Scanned Trainee Uma".into();
        }
        ScanMode::Sparks => {
            let txt = ocr_rect(frame, &rois.spark_area, ocr, 2);
            sum.sparks_found = Some(parse_sparks(&txt));
            sum.raw_debug = vec![("Sparks".into(), txt)];
            sum.status_msg = "Scanned Veteran Sparks".into();
        }
        ScanMode::Skills => {
            let txt = ocr_rect(frame, &rois.skill_area, ocr, 2);
            sum.skills_found = match_skills(&txt).into_iter().map(|s| s.name.to_string()).collect();
            sum.raw_debug = vec![("Skills".into(), txt)];
            sum.status_msg = "Scanned Skill Shop".into();
        }
    }

    sum.latency_ms = t0.elapsed().as_secs_f32() * 1000.0;
    sum
}

// ---------------- Colors ----------------
fn color_red(dark: bool) -> Color32 { if dark { Color32::from_rgb(248, 113, 113) } else { Color32::from_rgb(200, 55, 45) } }
fn color_blue(dark: bool) -> Color32 { if dark { Color32::from_rgb(96, 165, 250) } else { Color32::from_rgb(29, 99, 184) } }
fn color_yellow(dark: bool) -> Color32 { if dark { Color32::from_rgb(245, 185, 66) } else { Color32::from_rgb(180, 110, 10) } }
fn color_green(dark: bool) -> Color32 { if dark { Color32::from_rgb(52, 211, 153) } else { Color32::from_rgb(21, 128, 61) } }
fn frag_col(c: FragColor, dark: bool) -> Color32 {
    match c { FragColor::R => color_red(dark), FragColor::B => color_blue(dark), FragColor::Y => color_yellow(dark) }
}

pub struct CoachApp {
    profile: AppProfile,
    tab: Tab,
    tx_cmd: Sender<WorkerCmd>,
    rx_msg: Receiver<WorkerMsg>,
    windows: Vec<WindowInfo>,
    selected_hwnd: Option<isize>,
    ocr_status: String,
    last_scan: Option<ScanSummary>,
    last_error: String,
    last_toast: Option<(String, Instant)>,
    last_auto_scan: Instant,
    preview_tex: Option<TextureHandle>,
    preview_size: (u32, u32),
    last_preview_frame: Option<RgbaFrame>,

    // Filters / inputs
    card_filter: Option<CardType>,
    card_search: String,
    show_custom_card: bool,
    cc_name: String,
    cc_type: CardType,
    cc_rarity: Rarity,
    cc_lb: u8,
    cc_hl: u8,
    cc_rb: u8,
    cc_sp: u8,
    cc_fb: u8,
    cc_te: u8,
    cc_me: u8,
    cc_sprio: u8,
    cc_ib: u8,

    // Exact training simulator & comparator
    sim_fac: usize,
    sim_present: [bool; 6],
    sim_bonded: [bool; 6],
    cmp_owned_only: bool,
    cmp_at_mlb: bool,
    cmp_type: Option<CardType>,

    uma_search: String,
    event_cat: String,
    event_search: String,
    new_white_name: String,
    new_skill_name: String,
    new_skill_cost: u32,
    new_parent_label: String,
    shared_g1_est: u32,
    quick_stat: u32,
    quick_fail: u8,
    add_frag_type: FragType,
    prev_compact: bool,

    // Exact Race Physics & Stamina / Debuff Survival Calculator
    rp_dist: u32,
    rp_dirt: bool,
    rp_ground: GroundCond,
    rp_downhill: u32,
    rp_dist_prof: DistProf,
    rp_gold_recs: u8,
    rp_white_recs: u8,
    rp_divine: bool,
    rp_restraint: bool,
    rp_murmurs: u8,
    rp_eyes: u8,
    rp_w_hp: u8,
    rp_doms: u8,
    rp_keens: u8,
    rp_hesit: u8,
}

impl CoachApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let profile = AppProfile::load();
        let prev_compact = profile.settings.compact_hud;
        let (d_m, d_dirt, d_g, d_dh) = course_preset_for_target(&profile.target_id);
        let (tx_cmd, rx_msg) = spawn_worker(cc.egui_ctx.clone());
        let app = Self {
            profile,
            tab: Tab::Coach,
            tx_cmd,
            rx_msg,
            windows: Vec::new(),
            selected_hwnd: None,
            ocr_status: "Initializing OCR...".into(),
            last_scan: None,
            last_error: String::new(),
            last_toast: None,
            last_auto_scan: Instant::now(),
            preview_tex: None,
            preview_size: (0, 0),
            last_preview_frame: None,
            card_filter: None,
            card_search: String::new(),
            show_custom_card: false,
            cc_name: String::new(),
            cc_type: CardType::Speed,
            cc_rarity: Rarity::SSR,
            cc_lb: 4,
            cc_hl: 2,
            cc_rb: 5,
            cc_sp: 0,
            cc_fb: 25,
            cc_te: 5,
            cc_me: 20,
            cc_sprio: 35,
            cc_ib: 20,
            sim_fac: 0,
            sim_present: [true, true, false, false, false, false],
            sim_bonded: [true; 6],
            cmp_owned_only: false,
            cmp_at_mlb: false,
            cmp_type: None,
            uma_search: String::new(),
            event_cat: "All".into(),
            event_search: String::new(),
            new_white_name: String::new(),
            new_skill_name: String::new(),
            new_skill_cost: 180,
            new_parent_label: String::new(),
            shared_g1_est: 16,
            quick_stat: 45,
            quick_fail: 15,
            add_frag_type: FragType::Stat,
            prev_compact,
            rp_dist: d_m,
            rp_dirt: d_dirt,
            rp_ground: d_g,
            rp_downhill: d_dh,
            rp_dist_prof: DistProf::S,
            rp_gold_recs: 0,
            rp_white_recs: 0,
            rp_divine: true,
            rp_restraint: false,
            rp_murmurs: 0,
            rp_eyes: 0,
            rp_w_hp: 0,
            rp_doms: 1,
            rp_keens: 0,
            rp_hesit: 1,
        };
        app.apply_theme(&cc.egui_ctx);
        app
    }

    fn apply_theme(&self, ctx: &egui::Context) {
        if self.profile.settings.dark_mode {
            ctx.set_visuals(egui::Visuals::dark());
        } else {
            ctx.set_visuals(egui::Visuals::light());
        }
    }

    fn toast(&mut self, msg: impl Into<String>) {
        self.last_toast = Some((msg.into(), Instant::now()));
    }

    fn save(&mut self) {
        let _ = self.profile.save();
    }

    fn trigger_scan(&mut self, mode: ScanMode, keep_frame: bool) {
        let Some(hwnd) = self.selected_hwnd else {
            self.last_error = "No game window selected. Click Refresh Windows or drop a screenshot!".into();
            return;
        };
        let _ = self.tx_cmd.send(WorkerCmd::ScanWindow {
            hwnd,
            mode,
            rois: self.profile.rois.clone(),
            cards: all_cards(&self.profile),
            keep_frame,
        });
    }

    fn drain_worker(&mut self, ctx: &egui::Context) {
        while let Ok(msg) = self.rx_msg.try_recv() {
            match msg {
                WorkerMsg::Windows(ws) => {
                    if self.selected_hwnd.is_none() {
                        if let Some(u) = ws.iter().find(|w| w.is_uma_hint) {
                            self.selected_hwnd = Some(u.hwnd);
                            self.profile.settings.target_window_title = u.title.clone();
                        } else if !self.profile.settings.target_window_title.is_empty() {
                            if let Some(m) = ws.iter().find(|w| w.title == self.profile.settings.target_window_title) {
                                self.selected_hwnd = Some(m.hwnd);
                            }
                        } else if let Some(first) = ws.first() {
                            self.selected_hwnd = Some(first.hwnd);
                        }
                    }
                    self.windows = ws;
                }
                WorkerMsg::OcrStatus(s) => self.ocr_status = s,
                WorkerMsg::Error(e) => self.last_error = e,
                WorkerMsg::Hotkey(hk) => {
                    if hk.toggle_hud {
                        self.profile.settings.compact_hud = !self.profile.settings.compact_hud;
                        self.save();
                    }
                    if hk.scan_turn {
                        self.trigger_scan(ScanMode::TrainingOrEvent, self.tab == Tab::Calib);
                    }
                    if hk.scan_card {
                        self.tab = Tab::Cards;
                        self.trigger_scan(ScanMode::Card, false);
                    }
                    if hk.scan_uma {
                        self.tab = Tab::Uma;
                        self.trigger_scan(ScanMode::Uma, false);
                    }
                }
                WorkerMsg::ScanResult { summary, preview } => {
                    self.last_error.clear();
                    // Auto-sync live run state from training scan
                    if summary.mode == Some(ScanMode::TrainingOrEvent) {
                        let any_shard = summary.shards.iter().any(|s| s.is_some());
                        if any_shard {
                            let new_frags: Vec<Shard> = summary
                                .shards
                                .iter()
                                .filter_map(|o| o.map(|c| Shard { color: c, frag_type: FragType::Stat }))
                                .collect();
                            self.profile.run.frags = new_frags;
                        }
                        if let Some(en) = summary.energy_pct {
                            self.profile.run.energy = en;
                        }
                        if let Some(ref ph) = summary.phase_id {
                            self.profile.run.phase_id = ph.clone();
                        }
                        if let Some(ref m) = summary.mood {
                            self.profile.run.mood = m.clone();
                        }
                        if let Some(st) = summary.stats {
                            self.profile.run.stats = st;
                        }
                        if let Some(fp) = summary.fail_pct {
                            self.quick_fail = fp;
                        }
                        if let Some((g, _)) = summary.gain_est {
                            self.quick_stat = g;
                        }
                    }
                    if let Some(frame) = preview {
                        self.preview_size = (frame.width, frame.height);
                        let ci = ColorImage::from_rgba_unmultiplied(
                            [frame.width as usize, frame.height as usize],
                            &frame.data,
                        );
                        self.preview_tex = Some(ctx.load_texture("uma_preview", ci, TextureOptions::LINEAR));
                        self.last_preview_frame = Some(frame);
                    }
                    self.toast(format!("{} in {:.1}ms", summary.status_msg, summary.latency_ms));
                    self.last_scan = Some(summary);
                }
            }
        }
    }

    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        for f in dropped {
            if let Some(path) = f.path {
                let mode = match self.tab {
                    Tab::Cards => ScanMode::Card,
                    Tab::Uma => ScanMode::Uma,
                    Tab::Parents => ScanMode::Sparks,
                    Tab::Events => ScanMode::Skills,
                    _ => ScanMode::TrainingOrEvent,
                };
                let _ = self.tx_cmd.send(WorkerCmd::ScanFile {
                    path,
                    mode,
                    rois: self.profile.rois.clone(),
                    cards: all_cards(&self.profile),
                });
                self.toast("Scanning dropped screenshot...");
            }
        }
    }

    fn sync_window_mode(&mut self, ctx: &egui::Context) {
        ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(
            if self.profile.settings.always_on_top { egui::WindowLevel::AlwaysOnTop } else { egui::WindowLevel::Normal },
        ));
        if self.prev_compact != self.profile.settings.compact_hud {
            self.prev_compact = self.profile.settings.compact_hud;
            let size = if self.profile.settings.compact_hud { Vec2::new(370.0, 620.0) } else { Vec2::new(1120.0, 760.0) };
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
        }
    }
}

impl eframe::App for CoachApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.drain_worker(ctx);
        self.handle_dropped_files(ctx);
        self.sync_window_mode(ctx);

        // Auto-scan timer
        if self.profile.settings.auto_scan && self.selected_hwnd.is_some() {
            let interval = Duration::from_millis(self.profile.settings.interval_ms.clamp(350, 3000));
            if self.last_auto_scan.elapsed() >= interval {
                self.last_auto_scan = Instant::now();
                self.trigger_scan(ScanMode::TrainingOrEvent, self.tab == Tab::Calib);
            }
            ctx.request_repaint_after(Duration::from_millis(120));
        }

        if let Some((_, t)) = &self.last_toast {
            if t.elapsed() > Duration::from_secs(3) {
                self.last_toast = None;
            }
        }

        let dark = self.profile.settings.dark_mode;

        if self.profile.settings.compact_hud {
            self.render_compact_hud(ctx, dark);
            return;
        }

        // Top Header Bar
        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Uma GM Coach").strong().size(17.0));
                ui.label(RichText::new("Read-Only Rust Overlay").weak().size(12.0));
                ui.separator();

                // Window Selector
                let cur_win = self.windows.iter().find(|w| Some(w.hwnd) == self.selected_hwnd).map(|w| w.title.as_str()).unwrap_or("No Window");
                egui::ComboBox::from_id_salt("win_sel")
                    .width(200.0)
                    .selected_text(cur_win)
                    .show_ui(ui, |ui| {
                        for w in &self.windows {
                            let lbl = if w.is_uma_hint { format!("★ {}", w.title) } else { w.title.clone() };
                            if ui.selectable_value(&mut self.selected_hwnd, Some(w.hwnd), lbl).clicked() {
                                self.profile.settings.target_window_title = w.title.clone();
                            }
                        }
                    });
                if ui.button("↻").on_hover_text("Refresh window list").clicked() {
                    let _ = self.tx_cmd.send(WorkerCmd::ListWindows);
                }
                if ui.button("Scan F8").on_hover_text("Scan Training / Event").clicked() {
                    self.trigger_scan(ScanMode::TrainingOrEvent, self.tab == Tab::Calib);
                }
                ui.checkbox(&mut self.profile.settings.auto_scan, "Auto");
                ui.checkbox(&mut self.profile.settings.always_on_top, "Pin");
                if ui.button("Compact (F11)").clicked() {
                    self.profile.settings.compact_hud = true;
                    self.save();
                }
                if ui.button(if dark { "Light" } else { "Dark" }).clicked() {
                    self.profile.settings.dark_mode = !self.profile.settings.dark_mode;
                    self.apply_theme(ctx);
                    self.save();
                }
                if ui.button("Save").clicked() {
                    self.save();
                    self.toast("Saved profile JSON");
                }
            });

            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                for (t, label) in [
                    (Tab::Coach, "1. Live Coach"),
                    (Tab::Cards, "2. Cards & Deck"),
                    (Tab::Uma, "3. Uma & Evos"),
                    (Tab::Parents, "4. Parents & Sparks"),
                    (Tab::Events, "5. Events & Skills"),
                    (Tab::Pvp, "6. PvP & Glue Check"),
                    (Tab::Calib, "7. Calibration"),
                ] {
                    if ui.selectable_label(self.tab == t, RichText::new(label).strong()).clicked() {
                        self.tab = t;
                    }
                }
            });
            ui.add_space(3.0);
        });

        // Bottom Status Bar
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(&self.ocr_status).size(11.5).weak());
                ui.separator();
                if let Some(s) = &self.last_scan {
                    ui.label(RichText::new(format!("Last scan: {:.1}ms ({})", s.latency_ms, s.status_msg)).size(11.5).color(color_green(dark)));
                } else {
                    ui.label(RichText::new("Hotkeys: F8 Turn/Event • F9 Card • F10 Uma • F11 Compact HUD (or drop PNG/JPG)").size(11.5).weak());
                }
                if !self.last_error.is_empty() {
                    ui.separator();
                    ui.label(RichText::new(&self.last_error).size(11.5).color(color_red(dark)));
                }
                if let Some((ref msg, _)) = self.last_toast {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(msg).strong().color(color_blue(dark)));
                    });
                }
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                match self.tab {
                    Tab::Coach => self.render_tab_coach(ui, dark),
                    Tab::Cards => self.render_tab_cards(ui, dark),
                    Tab::Uma => self.render_tab_uma(ui, dark),
                    Tab::Parents => self.render_tab_parents(ui, dark),
                    Tab::Events => self.render_tab_events(ui, dark),
                    Tab::Pvp => self.render_tab_pvp(ui, dark),
                    Tab::Calib => self.render_tab_calib(ui, dark),
                }
            });
        });
    }
}

impl CoachApp {
    fn render_compact_hud(&mut self, ctx: &egui::Context, dark: bool) {
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("GM HUD").strong().size(15.0));
                    if let Some(s) = &self.last_scan {
                        ui.label(RichText::new(format!("{:.0}ms", s.latency_ms)).color(color_green(dark)).small());
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Expand").clicked() {
                            self.profile.settings.compact_hud = false;
                            self.save();
                        }
                        if ui.button(if dark { "L" } else { "D" }).clicked() {
                            self.profile.settings.dark_mode = !self.profile.settings.dark_mode;
                            self.apply_theme(ctx);
                        }
                    });
                });
                ui.horizontal(|ui| {
                    if ui.button("F8 Turn").clicked() { self.trigger_scan(ScanMode::TrainingOrEvent, false); }
                    if ui.button("F9 Card").clicked() { self.trigger_scan(ScanMode::Card, false); }
                    if ui.button("F10 Uma").clicked() { self.trigger_scan(ScanMode::Uma, false); }
                    ui.checkbox(&mut self.profile.settings.auto_scan, "Auto");
                });
                ui.separator();

                // 8-Slot Shard Bar
                self.render_shard_bar_widget(ui, dark, true);
                ui.add_space(4.0);

                // Compact Status
                let run = &self.profile.run;
                let te = TE_BY_LVL[run.lvl_red.min(5) as usize] + TE_BY_LVL[run.lvl_blue.min(5) as usize] + TE_BY_LVL[run.lvl_yellow.min(5) as usize];
                ui.horizontal_wrapped(|ui| {
                    ui.label(format!("En: {}%", run.energy));
                    ui.label(format!("Mood: {}", run.mood));
                    ui.label(format!("R/B/Y: {}/{}/{} (+{}% TE)", run.lvl_red, run.lvl_blue, run.lvl_yellow, te));
                });
                if run.active_wisdom != ActiveWisdom::None {
                    let (wtxt, wcol) = match run.active_wisdom {
                        ActiveWisdom::Red => ("ACTIVE: RED Lv6", color_red(dark)),
                        ActiveWisdom::Blue => ("ACTIVE: BLUE 2×", color_blue(dark)),
                        ActiveWisdom::Yellow => ("ACTIVE: YELLOW ALL-RB", color_yellow(dark)),
                        ActiveWisdom::None => ("", color_blue(dark)),
                    };
                    egui::Frame::NONE
                        .fill(wcol.gamma_multiply(0.18))
                        .stroke(Stroke::new(1.0_f32, wcol))
                        .corner_radius(CornerRadius::same(4))
                        .inner_margin(4.0)
                        .show(ui, |ui| {
                            ui.label(RichText::new(wtxt).strong().size(11.5).color(wcol));
                        });
                }
                ui.separator();

                // Quick Gamble Box
                ui.label(RichText::new("1-Second Gamble Check").strong());
                ui.horizontal(|ui| {
                    ui.label("Gain:");
                    ui.add(egui::DragValue::new(&mut self.quick_stat).range(0..=250));
                    ui.label("Fail%:");
                    ui.add(egui::DragValue::new(&mut self.quick_fail).range(0..=99));
                });
                let fp = self.quick_fail as f32 / 100.0;
                let succ = self.quick_stat as f32 * 1.15;
                let cost = 88.0;
                let ev = (1.0 - fp) * succ - fp * cost;
                let be = ((succ / (succ + cost)) * 100.0).clamp(0.0, 99.0);
                let col = if ev >= 20.0 { color_green(dark) } else if ev >= 0.0 { color_yellow(dark) } else { color_red(dark) };
                ui.label(RichText::new(format!("{} (EV {:.1} • BE {:.0}%)", if ev >= 0.0 { "GAMBLE OK" } else { "SKIP → WIT/OUTING" }, ev, be)).strong().color(col));

                // Live Scanned Spotlight (Event / Card / Uma)
                if let Some(s) = self.last_scan.clone() {
                    if let Some(eid) = s.event_id {
                        if let Some(ev) = EVENTS.iter().find(|e| e.id == eid) {
                            ui.separator();
                            ui.label(RichText::new(format!("EVENT: {}", ev.name)).strong().color(color_blue(dark)));
                            for ch in ev.choices {
                                ui.label(RichText::new(format!("• {} → {}", ch.label, ch.advice)).size(12.0));
                                ui.label(RichText::new(format!("  {}", ch.effects)).weak().size(11.0));
                            }
                        }
                    }
                    if let Some((card, conf, lb)) = s.card_match {
                        ui.separator();
                        ui.label(RichText::new(format!("CARD: {} ({:.0}%)", card.name, conf * 100.0)).strong().color(color_yellow(dark)));
                        ui.label(format!("Tier: {} • {}", card.tier, card.pull_verdict));
                        if ui.button(format!("Save Owned ({})", lb.map(lb_label).unwrap_or("MLB".into()))).clicked() {
                            self.profile.owned.insert(card.id.clone(), lb.unwrap_or(4));
                            self.save();
                            self.toast(format!("Saved {}", card.name));
                        }
                    }
                    if let Some(uid) = s.uma_id {
                        let u = get_uma(&uid);
                        ui.separator();
                        ui.label(RichText::new(format!("UMA: {} [Evo {}]", u.name, u.evo_tier)).strong().color(color_green(dark)));
                        ui.label(u.evo_skills);
                        if !u.schedule_alert.is_empty() {
                            ui.label(RichText::new(u.schedule_alert).color(color_yellow(dark)).size(11.5));
                        }
                    }
                }
            });
        });
    }

    fn render_shard_bar_widget(&mut self, ui: &mut egui::Ui, dark: bool, compact: bool) {
        let tree = analyze_tree(&self.profile.run.frags);
        ui.horizontal(|ui| {
            let w = if compact { 36.0 } else { 52.0 };
            for i in 0..8 {
                let star = if i == 0 || i == 4 { "★" } else { "" };
                if let Some(s) = self.profile.run.frags.get(i).copied() {
                    let fill = frag_col(s.color, dark);
                    let txt = if s.color == FragColor::Y { Color32::from_rgb(20, 14, 0) } else { Color32::WHITE };
                    let btn = egui::Button::new(RichText::new(format!("#{}{}\n{}", i + 1, star, s.color.short())).color(txt).strong().size(11.0))
                        .fill(fill)
                        .min_size(Vec2::new(w, 36.0));
                    if ui.add(btn).on_hover_text("Click to remove").clicked() {
                        self.profile.run.frags.remove(i);
                    }
                } else {
                    ui.add_enabled(false, egui::Button::new(RichText::new(format!("#{}{}\n—", i + 1, star)).size(11.0)).min_size(Vec2::new(w, 36.0)));
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            egui::ComboBox::from_id_salt(if compact { "c_ftype" } else { "ftype" })
                .width(62.0)
                .selected_text(if self.add_frag_type == FragType::Sp { "SP" } else { "Stat" })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.add_frag_type, FragType::Stat, "Stat");
                    ui.selectable_value(&mut self.add_frag_type, FragType::Sp, "SP");
                });
            for (c, n) in [(FragColor::R, 1), (FragColor::R, 2), (FragColor::B, 1), (FragColor::B, 2), (FragColor::Y, 1), (FragColor::Y, 2)] {
                if ui.add(egui::Button::new(RichText::new(format!("+{n}{}", c.short())).color(frag_col(c, dark)).strong())).clicked() {
                    let cur = self.profile.run.frags.len();
                    if cur < 8 {
                        let add = if cur == 7 { 1 } else { n.min(8 - cur) };
                        for _ in 0..add {
                            self.profile.run.frags.push(Shard { color: c, frag_type: self.add_frag_type });
                        }
                    }
                }
            }
            if ui.button("Undo").clicked() { self.profile.run.frags.pop(); }
            if ui.button("Clear").clicked() { self.profile.run.frags.clear(); }
        });
        let box_col = match tree.winner {
            Some(w) => frag_col(w, dark),
            None => color_blue(dark),
        };
        egui::Frame::NONE
            .fill(box_col.gamma_multiply(0.14))
            .stroke(Stroke::new(1.0_f32, box_col.gamma_multiply(0.55)))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(6.0)
            .show(ui, |ui| {
                ui.label(RichText::new(&tree.summary).strong().size(12.0));
                ui.label(RichText::new(format!(
                    "R:{} B:{} Y:{} • Passive: +{} Stat / +{} SP{}",
                    tree.counts_r, tree.counts_b, tree.counts_y, tree.passive_stat, tree.passive_sp,
                    if tree.len == 7 { " • 7/8 NO DOUBLES!" } else if tree.len == 8 { " • ABSORB NOW!" } else { "" }
                )).size(11.5).weak());
            });

        ui.horizontal(|ui| {
            if tree.status == TreeStatus::Tie {
                if let (Some(a), Some(b)) = (tree.c1, tree.c5) {
                    egui::ComboBox::from_id_salt(if compact { "c_tie" } else { "tie" })
                        .selected_text(format!("Tie: {}", self.profile.run.tie_winner.label()))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.profile.run.tie_winner, a, a.label());
                            ui.selectable_value(&mut self.profile.run.tie_winner, b, b.label());
                        });
                }
            }
            let can_abs = self.profile.run.frags.len() >= 8;
            if ui.add_enabled(can_abs, egui::Button::new(RichText::new("Absorb Wisdom").strong())).clicked() {
                let w = if tree.status == TreeStatus::Tie { self.profile.run.tie_winner } else { tree.winner.unwrap_or(FragColor::R) };
                match w {
                    FragColor::R => {
                        self.profile.run.lvl_red = (self.profile.run.lvl_red + 1).min(5);
                        self.profile.run.energy = (self.profile.run.energy + 50).min(100);
                        self.profile.run.mood = "Great".into();
                        self.profile.run.active_wisdom = ActiveWisdom::Red;
                    }
                    FragColor::B => {
                        self.profile.run.lvl_blue = (self.profile.run.lvl_blue + 1).min(5);
                        self.profile.run.active_wisdom = ActiveWisdom::Blue;
                    }
                    FragColor::Y => {
                        self.profile.run.lvl_yellow = (self.profile.run.lvl_yellow + 1).min(5);
                        self.profile.run.active_wisdom = ActiveWisdom::Yellow;
                    }
                }
                self.profile.run.bursts += 1;
                self.profile.run.frags.clear();
                self.toast(format!("Absorbed {} Wisdom!", w.upper()));
            }
        });
    }

    fn render_tab_coach(&mut self, ui: &mut egui::Ui, dark: bool) {
        let ev = evaluate_turn(&self.profile);
        let tel = deck_telemetry(&self.profile);
        let tgt = get_target(&self.profile.target_id);

        // Priority alerts
        for a in &ev.alerts {
            egui::Frame::NONE
                .fill(color_red(dark).gamma_multiply(0.14))
                .stroke(Stroke::new(1.0_f32, color_red(dark).gamma_multiply(0.5)))
                .corner_radius(CornerRadius::same(6))
                .inner_margin(8.0)
                .show(ui, |ui| { ui.label(RichText::new(a).strong().color(color_red(dark))); });
        }

        // Top 2 Columns
        ui.columns(2, |cols| {
            // Left: Live Run State
            cols[0].group(|ui| {
                ui.label(RichText::new("Live Run State").strong().size(14.5));
                ui.horizontal(|ui| {
                    let ph_lbl = get_phase(&self.profile.run.phase_id).label;
                    egui::ComboBox::from_id_salt("phase_cb").width(210.0).selected_text(ph_lbl).show_ui(ui, |ui| {
                        for p in PHASES {
                            ui.selectable_value(&mut self.profile.run.phase_id, p.id.to_string(), p.label);
                        }
                    });
                    egui::ComboBox::from_id_salt("mood_cb").width(90.0).selected_text(&self.profile.run.mood).show_ui(ui, |ui| {
                        for m in ["Great", "Good", "Normal", "Bad", "Awful"] {
                            ui.selectable_value(&mut self.profile.run.mood, m.to_string(), m);
                        }
                    });
                });
                ui.horizontal(|ui| {
                    ui.label("Energy:");
                    ui.add(egui::Slider::new(&mut self.profile.run.energy, 0..=100));
                    for v in [25u8, 50, 75] {
                        if ui.small_button(format!("{v}")).clicked() { self.profile.run.energy = v; }
                    }
                });
                ui.separator();
                ui.label(RichText::new("Stats vs Target (effective >1200 shown):").size(12.0).weak());
                egui::Grid::new("stats_grid").num_columns(3).spacing([8.0, 4.0]).show(ui, |ui| {
                    for i in 0..5 {
                        ui.label(RichText::new(STAT_SHORT[i]).strong());
                        ui.add(egui::DragValue::new(&mut self.profile.run.stats[i]).range(0..=1650).speed(5));
                        let cur = self.profile.run.stats[i];
                        let t = tgt.stats[i];
                        let eff = eff_stat(cur);
                        let delta = cur as i32 - t as i32;
                        let extra = if cur > 1200 { format!(" · eff {eff}") } else { String::new() };
                        ui.label(RichText::new(format!("/{t}{extra} ({delta:+})")).size(11.5).weak());
                        ui.end_row();
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label("SP:"); ui.add(egui::DragValue::new(&mut self.profile.run.raw_sp).range(0..=9999).speed(10));
                    ui.label("Fans:"); ui.add(egui::DragValue::new(&mut self.profile.run.fans).range(0..=999999).speed(1000));
                    ui.label(format!("Ramonu({}):", tel.ramonu_target));
                    ui.add(egui::DragValue::new(&mut self.profile.run.ramonu_skills).range(0..=5));
                });
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut self.profile.run.outings_unlocked, "Outings Unlocked");
                    ui.checkbox(&mut self.profile.run.pure_passion, "Pure Passion");
                    ui.checkbox(&mut self.profile.run.godolphin_cleanse, "Cleanse Ready");
                    ui.checkbox(&mut self.profile.run.neg_status, "Neg Status");
                    ui.checkbox(&mut self.profile.run.obj_next, "Forced Obj Next");
                    ui.checkbox(&mut self.profile.run.practice_perfect, "Practice Perfect");
                    ui.checkbox(&mut self.profile.run.practice_poor, "Practice Poor");
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("Facility Lvs:").strong().size(11.5));
                    for i in 0..5 {
                        ui.label(RichText::new(STAT_SHORT[i]).size(11.5));
                        ui.add(egui::DragValue::new(&mut self.profile.run.facility_lvls[i]).range(1..=5).prefix("Lv"));
                    }
                });
            });

            // Right: Three Goddesses & Insight Tree
            cols[1].group(|ui| {
                let g_sum = self.profile.run.lvl_red + self.profile.run.lvl_blue + self.profile.run.lvl_yellow;
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("Three Goddesses & Insight Tree").strong().size(14.5));
                    ui.label(RichText::new(format!("Sum {g_sum}/15{}", if g_sum >= 12 { " ★" } else { "" })).strong().color(if g_sum >= 12 { color_green(dark) } else { color_blue(dark) }));
                    ui.separator();
                    ui.label(RichText::new("Active:").size(11.5));
                    egui::ComboBox::from_id_salt("active_wis_cb")
                        .width(105.0)
                        .selected_text(self.profile.run.active_wisdom.label())
                        .show_ui(ui, |ui| {
                            for aw in [ActiveWisdom::None, ActiveWisdom::Red, ActiveWisdom::Blue, ActiveWisdom::Yellow] {
                                ui.selectable_value(&mut self.profile.run.active_wisdom, aw, aw.label());
                            }
                        });
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Red:").color(color_red(dark)).strong());
                    ui.add(egui::DragValue::new(&mut self.profile.run.lvl_red).range(0..=5).prefix("Lv"));
                    ui.label(RichText::new("Blue:").color(color_blue(dark)).strong());
                    ui.add(egui::DragValue::new(&mut self.profile.run.lvl_blue).range(0..=5).prefix("Lv"));
                    ui.label(RichText::new("Yel:").color(color_yellow(dark)).strong());
                    ui.add(egui::DragValue::new(&mut self.profile.run.lvl_yellow).range(0..=5).prefix("Lv"));
                    ui.label(format!("Bursts: {}", self.profile.run.bursts));
                });
                let te = TE_BY_LVL[self.profile.run.lvl_red.min(5) as usize]
                    + TE_BY_LVL[self.profile.run.lvl_blue.min(5) as usize]
                    + TE_BY_LVL[self.profile.run.lvl_yellow.min(5) as usize];
                ui.label(RichText::new(format!(
                    "+{te}% TE • En −{}% • Hint +{}% • Evt +{}% • SWBC Red SP: +{}",
                    EN_RED_BY_LVL[self.profile.run.lvl_red.min(5) as usize],
                    HINT_FREQ_BY_LVL[self.profile.run.lvl_blue.min(5) as usize],
                    EVT_GAIN_BY_LVL[self.profile.run.lvl_yellow.min(5) as usize],
                    tel.swbc_red_sp
                )).size(11.5).weak());
                ui.separator();
                self.render_shard_bar_widget(ui, dark, false);
            });
        });

        ui.add_space(6.0);
        // Ranked EV Comparison
        ui.group(|ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Ranked Turn Decision & EV").strong().size(14.5));
                if ui.button(RichText::new("Apply #1 Pick").strong().color(color_green(dark))).clicked() {
                    if let Some(best) = ev.rows.first() {
                        apply_turn_choice(&mut self.profile, &best.id);
                        self.save();
                        self.toast(format!("Applied {}", best.label));
                    }
                }
                if ui.button("Clear Turn Gains").clicked() {
                    for f in &mut self.profile.run.facilities {
                        f.gain = 0; f.sp = 0; f.fail_pct = 0; f.rainbow = false; f.prog = false; f.hint = false;
                    }
                }
                if ui.button("Reset Run").clicked() {
                    self.profile.run = crate::state::RunState::default();
                    self.save();
                }
            });
            if let Some(best) = ev.rows.first() {
                let col = match best.tag { RiskTag::Safe => color_green(dark), RiskTag::PositiveGamble => color_yellow(dark), RiskTag::NegativeTrap => color_red(dark) };
                egui::Frame::NONE
                    .fill(col.gamma_multiply(0.14))
                    .stroke(Stroke::new(1.0_f32, col.gamma_multiply(0.55)))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(8.0)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(format!("#1: {}  [{:.1} EV — {}]", best.label, best.net_ev, best.tag.as_str())).strong().color(col).size(14.0));
                            if let Some(be) = best.break_even_fail {
                                ui.label(RichText::new(format!("Break-Even Fail: {be}%")).strong());
                            }
                        });
                        ui.label(format!("{} — {}", best.tree_note, best.reason));
                    });
            }
            ui.add_space(4.0);
            let mut to_apply: Option<String> = None;
            egui::Grid::new("ev_tbl").striped(true).num_columns(7).spacing([10.0, 4.0]).show(ui, |ui| {
                for h in ["#", "Option", "Net EV", "Risk", "BE Fail%", "Tree Effect", ""] {
                    ui.label(RichText::new(h).strong().size(12.0));
                }
                ui.end_row();
                for (i, r) in ev.rows.iter().enumerate() {
                    let col = match r.tag { RiskTag::Safe => color_green(dark), RiskTag::PositiveGamble => color_yellow(dark), RiskTag::NegativeTrap => color_red(dark) };
                    ui.label(format!("#{}", i + 1));
                    ui.label(RichText::new(&r.label).strong());
                    ui.label(format!("{:.1}", r.net_ev));
                    ui.label(RichText::new(r.tag.as_str()).color(col));
                    ui.label(r.break_even_fail.map(|b| format!("{b}% (cur {}%)", r.fail_pct)).unwrap_or_else(|| "—".into()));
                    ui.label(RichText::new(&r.tree_note).size(11.5));
                    if ui.small_button("Apply").clicked() { to_apply = Some(r.id.clone()); }
                    ui.end_row();
                }
            });
            if let Some(id) = to_apply {
                apply_turn_choice(&mut self.profile, &id);
                self.save();
                self.toast(format!("Applied {id}"));
            }
        });

        ui.add_space(6.0);
        // Turn Option Inputs
        ui.group(|ui| {
            ui.label(RichText::new("Turn Option Inputs (Check options to compare)").strong().size(14.0));
            egui::Grid::new("turn_inputs").striped(true).num_columns(10).spacing([8.0, 5.0]).show(ui, |ui| {
                for h in ["Use", "Facility", "Stats", "SP", "Fail%", "Shard", "×", "Cards", "Flags", ""] {
                    ui.label(RichText::new(h).strong().size(11.5));
                }
                ui.end_row();
                for i in 0..5 {
                    let f = &mut self.profile.run.facilities[i];
                    ui.checkbox(&mut f.on, "");
                    ui.label(RichText::new(STAT_NAMES[i]).strong());
                    ui.add(egui::DragValue::new(&mut f.gain).range(0..=300));
                    ui.add(egui::DragValue::new(&mut f.sp).range(0..=150));
                    ui.add(egui::DragValue::new(&mut f.fail_pct).range(0..=99).suffix("%"));
                    egui::ComboBox::from_id_salt(("fc", i)).width(44.0).selected_text(f.color.short()).show_ui(ui, |ui| {
                        ui.selectable_value(&mut f.color, FragColor::R, "Red");
                        ui.selectable_value(&mut f.color, FragColor::B, "Blue");
                        ui.selectable_value(&mut f.color, FragColor::Y, "Yellow");
                    });
                    egui::ComboBox::from_id_salt(("fn", i)).width(38.0).selected_text(format!("{}×", f.cnt)).show_ui(ui, |ui| {
                        ui.selectable_value(&mut f.cnt, 1, "1×");
                        ui.selectable_value(&mut f.cnt, 2, "2×");
                    });
                    ui.add(egui::DragValue::new(&mut f.cards).range(0..=5));
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut f.rainbow, "Rb");
                        ui.checkbox(&mut f.prog, "Prg");
                        ui.checkbox(&mut f.hint, "Hnt");
                        ui.checkbox(&mut f.is_sp_frag, "SP");
                    });
                    ui.label("");
                    ui.end_row();
                }
            });
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                ui.checkbox(&mut self.profile.run.rest_on, "Rest");
                egui::ComboBox::from_id_salt("rest_c").width(44.0).selected_text(self.profile.run.rest_color.short()).show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.profile.run.rest_color, FragColor::R, "R");
                    ui.selectable_value(&mut self.profile.run.rest_color, FragColor::B, "B");
                    ui.selectable_value(&mut self.profile.run.rest_color, FragColor::Y, "Y");
                });
                ui.add(egui::DragValue::new(&mut self.profile.run.rest_cnt).range(1..=2).suffix("×"));
                ui.separator();
                ui.checkbox(&mut self.profile.run.outing_on, "Outing");
                egui::ComboBox::from_id_salt("out_k").width(90.0).selected_text(&self.profile.run.outing_kind).show_ui(ui, |ui| {
                    for k in ["darley", "byerley", "godolphin", "outing4", "final5"] {
                        ui.selectable_value(&mut self.profile.run.outing_kind, k.to_string(), k);
                    }
                });
                egui::ComboBox::from_id_salt("out_c").width(44.0).selected_text(self.profile.run.outing_color.short()).show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.profile.run.outing_color, FragColor::R, "R");
                    ui.selectable_value(&mut self.profile.run.outing_color, FragColor::B, "B");
                    ui.selectable_value(&mut self.profile.run.outing_color, FragColor::Y, "Y");
                });
                ui.separator();
                ui.checkbox(&mut self.profile.run.race_on, "Opt G1");
                egui::ComboBox::from_id_salt("race_c").width(44.0).selected_text(self.profile.run.race_color.short()).show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.profile.run.race_color, FragColor::R, "R");
                    ui.selectable_value(&mut self.profile.run.race_color, FragColor::B, "B");
                    ui.selectable_value(&mut self.profile.run.race_color, FragColor::Y, "Y");
                });
                ui.separator();
                ui.checkbox(&mut self.profile.run.infirmary_on, "Infirmary");
            });
        });

        ui.add_space(6.0);
        // Exact Datamined Training Gain Calculator
        ui.collapsing(RichText::new("Exact Training Gain Calculator (Datamined Formula)").strong(), |ui| {
            let phase = get_phase(&self.profile.run.phase_id);
            let tree = analyze_tree(&self.profile.run.frags);
            ui.horizontal_wrapped(|ui| {
                ui.label("Facility:");
                for i in 0..5 {
                    if ui.selectable_label(self.sim_fac == i, STAT_NAMES[i]).clicked() {
                        self.sim_fac = i;
                    }
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Deck Cards on Facility:").strong().size(12.0));
                for slot in 0..6 {
                    let id = &self.profile.deck[slot];
                    let cname = find_card(&self.profile, id).map(|c| c.name).unwrap_or_else(|| id.clone());
                    let lb = effective_card_lb(&self.profile, id, slot == 5);
                    let role = if slot == 5 { "B6" } else { "S" };
                    ui.group(|ui| {
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut self.sim_present[slot], format!("{role}{}: {} ({})", slot + 1, cname, lb_label(lb)));
                            if self.sim_present[slot] {
                                ui.checkbox(&mut self.sim_bonded[slot], "≥80");
                            }
                        });
                    });
                }
            });

            // Build PresentCard list & passive Fragment/Crystal bonuses for selected facility
            let mut present = Vec::new();
            for slot in 0..6 {
                if !self.sim_present[slot] {
                    continue;
                }
                if let Some(c) = find_card(&self.profile, &self.profile.deck[slot]) {
                    let lb = effective_card_lb(&self.profile, &c.id, slot == 5);
                    let (stats, _, unique) = card_lb_stats(&c, lb);
                    present.push(PresentCard {
                        card_type: c.card_type,
                        stats,
                        unique,
                        is_bonded: self.sim_bonded[slot],
                        pure_passion: self.profile.run.pure_passion,
                    });
                }
            }
            let base_row = &GM_BASE_TRAINING[self.sim_fac][0];
            let mut passive_bonus = [0u32; 6];
            for s in 0..5 {
                if base_row[s] > 0 {
                    passive_bonus[s] = tree.passive_stat;
                }
            }
            passive_bonus[5] = tree.passive_sp;

            let sim_res = simulate_training_gain(&TrainingSimInput {
                facility_idx: self.sim_fac,
                facility_lvl: self.profile.run.facility_lvls[self.sim_fac],
                is_summer: phase.is_summer,
                active_wisdom: self.profile.run.active_wisdom,
                mood: self.profile.run.mood.clone(),
                growth: self.profile.growth,
                current_stats: self.profile.run.stats,
                pre_energy: self.profile.run.energy,
                lvl_red: self.profile.run.lvl_red,
                lvl_blue: self.profile.run.lvl_blue,
                lvl_yellow: self.profile.run.lvl_yellow,
                passive_bonus,
                ramonu_spd_skills: self.profile.run.ramonu_skills,
                practice_perfect: self.profile.run.practice_perfect,
                practice_poor: self.profile.run.practice_poor,
                present,
            });

            let fmt_vec = |arr: &[u32; 6]| -> String {
                let mut parts = Vec::new();
                for s in 0..5 {
                    if arr[s] > 0 {
                        parts.push(format!("+{} {}", arr[s], STAT_SHORT[s]));
                    }
                }
                if arr[5] > 0 {
                    parts.push(format!("+{} SP", arr[5]));
                }
                if parts.is_empty() { "0".into() } else { parts.join(" / ") }
            };

            let cap_flags: Vec<&str> = (0..5).filter(|&s| sim_res.hit_100_cap[s]).map(|s| STAT_SHORT[s]).collect();
            let total_stat_sum: u32 = (0..5).map(|s| sim_res.total_gains[s]).sum();
            ui.separator();
            ui.label(RichText::new(format!(
                "Lv{} • Mults: FB ×{:.3} • TE +{:.0}% • Mood ×{:.3} • GM Insight TE +{}% • Rainbows: {}",
                sim_res.eff_lvl, sim_res.fb_mult, sim_res.te_pct, sim_res.mood_mult, sim_res.goddess_te_pct, sim_res.rainbow_count
            )).size(11.5).weak());
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(format!("Pure Gain: {}", fmt_vec(&sim_res.pure_gains))).strong());
                if !cap_flags.is_empty() {
                    ui.label(RichText::new(format!("⚠ 100 CAP HIT ({})!", cap_flags.join(", "))).strong().color(color_red(dark)));
                }
            });
            ui.label(RichText::new(format!("GM Red Bonus (+N): {}", fmt_vec(&sim_res.red_bonus_gains))).color(color_red(dark)));
            if self.profile.run.active_wisdom == ActiveWisdom::Blue && sim_res.blue_extra_sp > 0 {
                ui.label(RichText::new(format!("Blue Wisdom Extra (2× Frag): +{} SP & ~+{} hint stats", sim_res.blue_extra_sp, sim_res.blue_extra_stat_est)).color(color_blue(dark)));
            }
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(format!(
                    "Total Effective (post-1200 halved): {} (Σ {} stats) • Energy: {:+} • Est. Fail: {}%",
                    fmt_vec(&sim_res.total_gains), total_stat_sum, sim_res.energy_delta, sim_res.est_fail_pct
                )).strong().color(color_green(dark)));
                if ui.button(RichText::new("Apply to Turn Row").strong().color(color_blue(dark))).clicked() {
                    let row = &mut self.profile.run.facilities[self.sim_fac];
                    row.on = true;
                    row.gain = total_stat_sum;
                    row.sp = sim_res.total_gains[5] + sim_res.blue_extra_sp;
                    row.fail_pct = sim_res.est_fail_pct;
                    row.cards = self.sim_present.iter().filter(|&&b| b).count() as u8;
                    row.rainbow = sim_res.rainbow_count > 0;
                    row.prog = sim_res.has_group;
                    self.toast(format!("Applied exact {} sim to turn row!", STAT_NAMES[self.sim_fac]));
                }
            });
        });
    }

    fn render_tab_cards(&mut self, ui: &mut egui::Ui, dark: bool) {
        // Scanned card spotlight
        if let Some(s) = self.last_scan.clone() {
            if let Some((card, conf, lb)) = s.card_match {
                let d_lb = lb.unwrap_or(4);
                egui::Frame::NONE
                    .fill(color_yellow(dark).gamma_multiply(0.14))
                    .stroke(Stroke::new(1.0_f32, color_yellow(dark).gamma_multiply(0.55)))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(8.0)
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(format!("SCANNED CARD ({:.0}%): {} [{}]", conf * 100.0, card.name, card.tier)).strong());
                            ui.label(format!("Verdict: {}", card.pull_verdict));
                            if ui.button(format!("Save as Owned ({})", lb_label(d_lb))).clicked() {
                                self.profile.owned.insert(card.id.clone(), d_lb);
                                self.save();
                                self.toast(format!("Saved {} ({})", card.name, lb_label(d_lb)));
                            }
                        });
                        ui.label(RichText::new(&card.note).weak());
                    });
                ui.add_space(4.0);
            }
        }

        ui.horizontal_wrapped(|ui| {
            if ui.button("Scan Support Card (F9)").clicked() {
                self.trigger_scan(ScanMode::Card, false);
            }
            if ui.button("Load F2P Preset").clicked() { self.profile.load_f2p_preset(); self.save(); }
            if ui.button("Load Whale CM23").clicked() { self.profile.load_whale_preset(); self.save(); }
            if ui.button("Load Debuffer Preset").clicked() {
                self.profile.load_debuffer_preset();
                let (d_m, d_dirt, d_g, d_dh) = course_preset_for_target(&self.profile.target_id);
                self.rp_dist = d_m;
                self.rp_dirt = d_dirt;
                self.rp_ground = d_g;
                self.rp_downhill = d_dh;
                self.save();
                self.toast("Loaded CM Debuffer preset (Grass Wonder + 564 Escapades)!");
            }
            if ui.button(RichText::new("Auto-Build Best Deck").strong().color(color_blue(dark))).clicked() {
                let (deck, borrow) = auto_build_deck(&self.profile);
                self.profile.deck = deck;
                self.save();
                self.toast(format!("Auto-built! Borrow: {}", find_card(&self.profile, &borrow).map(|c| c.name).unwrap_or(borrow)));
            }
            if ui.button("Re-Sort HL4→0").clicked() {
                let s5 = sort_slots_hint_pruning(&self.profile, &self.profile.deck[..5]);
                self.profile.deck = [s5[0].clone(), s5[1].clone(), s5[2].clone(), s5[3].clone(), s5[4].clone(), self.profile.deck[5].clone()];
                self.save();
                self.toast("Sorted Slots #1–#5 by HL!");
            }
        });

        ui.add_space(4.0);
        let tel = deck_telemetry(&self.profile);
        let catalog = all_cards(&self.profile);

        ui.columns(2, |cols| {
            cols[0].group(|ui| {
                ui.label(RichText::new("Target Event & Active 6-Slot Deck").strong().size(14.0));
                let cur_t = get_target(&self.profile.target_id).label;
                egui::ComboBox::from_id_salt("tgt_sel").width(320.0).selected_text(cur_t).show_ui(ui, |ui| {
                    for t in TARGETS {
                        if ui.selectable_value(&mut self.profile.target_id, t.id.to_string(), t.label).clicked() {
                            self.profile.parents.target_pink = t.pink.to_string();
                        }
                    }
                });
                ui.label(RichText::new(format!("RB: {}%  •  SWBC Red SP: +{}  •  SP Bonus: +{}  •  Ramonu: {} spd skills", tel.total_rb, tel.swbc_red_sp, tel.total_sp_bonus, tel.ramonu_target)).strong());
                ui.separator();
                for i in 0..6 {
                    let cur_name = find_card(&self.profile, &self.profile.deck[i])
                        .map(|c| {
                            let lb = effective_card_lb(&self.profile, &c.id, i == 5);
                            let (st, _, _) = card_lb_stats(&c, lb);
                            format!("{} ({} • HL{} {}%)", c.name, lb_label(lb), st.hint_lv, st.race_bonus)
                        })
                        .unwrap_or_else(|| self.profile.deck[i].clone());
                    let role = if i == 5 { "BORROW #6".to_string() } else { format!("SLOT #{}", i + 1) };
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(role).strong().color(if i == 5 { color_green(dark) } else if i == 0 { color_blue(dark) } else { ui.visuals().text_color() }));
                        egui::ComboBox::from_id_salt(("slot_cb", i)).width(275.0).selected_text(cur_name).show_ui(ui, |ui| {
                            for c in &catalog {
                                let lb = effective_card_lb(&self.profile, &c.id, i == 5);
                                let (st, _, _) = card_lb_stats(c, lb);
                                ui.selectable_value(&mut self.profile.deck[i], c.id.clone(), format!("{} ({} • HL{})", c.name, c.card_type.as_str(), st.hint_lv));
                            }
                        });
                    });
                }
                for w in &tel.warnings {
                    ui.label(RichText::new(format!("⚠ {w}")).color(color_yellow(dark)).size(11.5));
                }
            });

            cols[1].group(|ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Add Custom Card").strong().size(14.0));
                    if ui.button(if self.show_custom_card { "Hide" } else { "+ New" }).clicked() {
                        self.show_custom_card = !self.show_custom_card;
                    }
                });
                if self.show_custom_card {
                    ui.horizontal(|ui| { ui.label("Name:"); ui.text_edit_singleline(&mut self.cc_name); });
                    ui.horizontal_wrapped(|ui| {
                        egui::ComboBox::from_id_salt("cc_t").width(78.0).selected_text(self.cc_type.as_str()).show_ui(ui, |ui| {
                            for ct in CardType::ALL { ui.selectable_value(&mut self.cc_type, ct, ct.as_str()); }
                        });
                        egui::ComboBox::from_id_salt("cc_r").width(58.0).selected_text(self.cc_rarity.as_str()).show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.cc_rarity, Rarity::SSR, "SSR");
                            ui.selectable_value(&mut self.cc_rarity, Rarity::SR, "SR");
                        });
                        ui.add(egui::DragValue::new(&mut self.cc_lb).range(0..=4).prefix("LB"));
                        ui.add(egui::DragValue::new(&mut self.cc_hl).range(0..=4).prefix("HL"));
                        ui.add(egui::DragValue::new(&mut self.cc_rb).range(0..=20).suffix("% RB"));
                        ui.add(egui::DragValue::new(&mut self.cc_sp).range(0..=4).prefix("SP+"));
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.add(egui::DragValue::new(&mut self.cc_fb).range(0..=60).prefix("FB ").suffix("%"));
                        ui.add(egui::DragValue::new(&mut self.cc_te).range(0..=30).prefix("TE ").suffix("%"));
                        ui.add(egui::DragValue::new(&mut self.cc_me).range(0..=80).prefix("Mood ").suffix("%"));
                        ui.add(egui::DragValue::new(&mut self.cc_sprio).range(0..=150).prefix("SPrio "));
                        ui.add(egui::DragValue::new(&mut self.cc_ib).range(0..=60).prefix("Bond "));
                    });
                    if ui.button("Save Custom Card").clicked() && !self.cc_name.trim().is_empty() {
                        let id = format!("cust_{}", self.profile.custom_cards.len() + 1);
                        self.profile.custom_cards.push(CustomCard {
                            id: id.clone(), name: self.cc_name.trim().into(), card_type: self.cc_type,
                            rarity: self.cc_rarity, hl: self.cc_hl, rb: self.cc_rb, sp_bonus: self.cc_sp,
                            power: 78.0, fb: self.cc_fb, te: self.cc_te, mood_eff: self.cc_me,
                            sprio: self.cc_sprio, init_bond: self.cc_ib, note: "Custom card".into(),
                        });
                        self.profile.owned.insert(id, self.cc_lb);
                        self.cc_name.clear();
                        self.save();
                    }
                }
                ui.separator();
                ui.label(RichText::new("Carat Pull Reminder (Dec 2026 – Apr 2027)").strong());
                ui.label("• Dec 1–25: Ramonu + Progenitors merged banner — MUST PULL (up to 120 free pulls).");
                ui.label("• Dec 27: McQueen Stam (#1 Long borrow) & Nature Pow (Parent god).");
                ui.label("• Jan 2027: Bourbon Wit (Front Must-Pull); Jungle Pocket Speed (Backliner).");
                ui.label("• Feb 2027: Gold City Guts (Mile High Voltage!).");
                ui.label(RichText::new("• Apr 2027: SAVE 300+ PULLS for El Condor Pasa Speed (Project L'Arc)!").strong().color(color_yellow(dark)));
            });
        });

        ui.add_space(6.0);
        // Projected Career Stats & Rainbow Odds (Exact Math)
        let proj = simulate_deck_gm(&self.profile);
        let tgt = get_target(&self.profile.target_id);
        ui.group(|ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Projected Career Stats & Rainbow Odds (Exact Math)").strong().size(14.0));
                ui.label(RichText::new(format!("Deck GM Score: {:.0}", proj.total_deck_score)).strong().color(color_green(dark)));
                ui.separator();
                ui.label(format!("Est. Rests: {:.1} (Net En: {:+.0})", proj.est_rests, proj.net_energy));
            });
            ui.horizontal_wrapped(|ui| {
                for i in 0..5 {
                    let raw = proj.projected_raw[i];
                    let eff = proj.projected_eff[i];
                    let d = raw as i32 - tgt.stats[i] as i32;
                    let col = if d >= 0 { color_green(dark) } else if d >= -150 { color_yellow(dark) } else { color_red(dark) };
                    let eff_str = if raw > 1200 { format!(" (eff {eff})") } else { String::new() };
                    ui.label(RichText::new(format!("{}: {raw}{eff_str}", STAT_SHORT[i])).strong().color(col));
                    ui.label(RichText::new(format!("/{}{}", tgt.stats[i], if i < 4 { "  |" } else { "" })).size(11.0).weak());
                }
                ui.label(RichText::new(format!("  •  SP: ~{}", proj.projected_raw[5])).strong().color(color_blue(dark)));
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Rainbow Odds (Bonded):").strong().size(11.5));
                for i in 0..5 {
                    if proj.rainbow_1plus_pct[i] > 0.1 {
                        ui.label(format!("{}: 1+ {:.1}% / 2+ {:.1}%", STAT_SHORT[i], proj.rainbow_1plus_pct[i], proj.rainbow_2plus_pct[i]));
                    }
                }
            });
        });

        ui.add_space(6.0);
        // Support Card Efficiency Comparator (Exact Per-LB EV)
        let active_deck_pairs: Vec<(crate::data::CardInfo, u8)> = self.profile.deck
            .iter()
            .enumerate()
            .filter_map(|(i, id)| find_card(&self.profile, id).map(|c| (c, effective_card_lb(&self.profile, id, i == 5))))
            .collect();

        ui.group(|ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Support Card Efficiency Comparator (Exact Per-LB EV)").strong().size(14.0));
                ui.checkbox(&mut self.cmp_owned_only, "Owned Only");
                ui.checkbox(&mut self.cmp_at_mlb, "Force MLB");
                if ui.selectable_label(self.cmp_type.is_none(), "All").clicked() { self.cmp_type = None; }
                for ct in CardType::ALL {
                    if ui.selectable_label(self.cmp_type == Some(ct), ct.as_str()).clicked() { self.cmp_type = Some(ct); }
                }
            });

            let mut evals: Vec<_> = catalog
                .iter()
                .filter(|c| {
                    if let Some(ft) = self.cmp_type {
                        if c.card_type != ft { return false; }
                    }
                    if self.cmp_owned_only && !self.profile.owned.contains_key(&c.id) {
                        return false;
                    }
                    true
                })
                .map(|c| {
                    let lb = if self.cmp_at_mlb {
                        4
                    } else if let Some(&own_lb) = self.profile.owned.get(&c.id) {
                        own_lb.min(4)
                    } else {
                        4
                    };
                    evaluate_card_gm(&self.profile, c, lb, &active_deck_pairs)
                })
                .collect();
            evals.sort_by(|a, b| b.total_score.partial_cmp(&a.total_score).unwrap_or(std::cmp::Ordering::Equal));

            egui::ScrollArea::horizontal().id_salt("cmp_scroll").show(ui, |ui| {
                egui::Grid::new("cmp_grid").striped(true).num_columns(10).spacing([9.0, 4.0]).show(ui, |ui| {
                    for h in ["#", "Card", "LB", "GM Score", "Spec%", "Eff FB", "Eff TE", "Bond T", "Δ Stats / SP", "0LB → MLB"] {
                        ui.label(RichText::new(h).strong().size(11.5));
                    }
                    ui.end_row();
                    for (idx, r) in evals.iter().take(25).enumerate() {
                        ui.label(format!("#{}", idx + 1));
                        ui.label(RichText::new(format!("{} ({})", r.card_name, r.card_type.as_str())).strong());
                        ui.label(lb_label(r.lb));
                        ui.label(RichText::new(format!("{:.0}", r.total_score)).strong().color(if idx < 6 { color_green(dark) } else { ui.visuals().text_color() }));
                        ui.label(format!("{:.1}%", r.spec_pct));
                        ui.label(format!("{:.1}%", r.eff_fb_pct));
                        ui.label(format!("{:.0}%", r.eff_te_pct));
                        ui.label(format!("{:.1}", r.turns_to_bond));
                        ui.label(RichText::new(format!(
                            "{:.0}/{:.0}/{:.0}/{:.0}/{:.0} +{:.0}SP",
                            r.marginal_stats[0], r.marginal_stats[1], r.marginal_stats[2], r.marginal_stats[3], r.marginal_stats[4], r.marginal_stats[5]
                        )).size(11.0).weak());
                        ui.label(RichText::new(format!("{:.0} → {:.0}", r.lb_scores[0], r.lb_scores[4])).size(11.0).color(color_blue(dark)));
                        ui.end_row();
                    }
                });
            });
        });

        ui.add_space(6.0);
        ui.group(|ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(format!("My Support Card Inventory ({} owned)", self.profile.owned.len())).strong().size(14.0));
                ui.text_edit_singleline(&mut self.card_search);
                if ui.selectable_label(self.card_filter.is_none(), "All").clicked() { self.card_filter = None; }
                for ct in CardType::ALL {
                    if ui.selectable_label(self.card_filter == Some(ct), ct.as_str()).clicked() { self.card_filter = Some(ct); }
                }
            });
            let q = self.card_search.to_lowercase();
            egui::Grid::new("card_cat_grid").striped(true).num_columns(10).spacing([8.0, 4.0]).show(ui, |ui| {
                for h in ["Own", "Card", "Type", "LB", "HL", "RB", "SP+", "Spec%", "Score", "Note / Pull"] {
                    ui.label(RichText::new(h).strong().size(11.5));
                }
                ui.end_row();
                for c in &catalog {
                    if let Some(ft) = self.card_filter { if c.card_type != ft { continue; } }
                    if !q.is_empty() && !format!("{} {} {}", c.name, c.note, c.tier).to_lowercase().contains(&q) { continue; }
                    let mut owned = self.profile.owned.contains_key(&c.id);
                    if ui.checkbox(&mut owned, "").changed() {
                        if owned { self.profile.owned.insert(c.id.clone(), if c.rarity == Rarity::SR { 4 } else { 0 }); }
                        else { self.profile.owned.remove(&c.id); }
                    }
                    let disp_lb = self.profile.owned.get(&c.id).copied().unwrap_or(4).min(4);
                    let (st, _, _) = card_lb_stats(c, disp_lb);
                    let (p_spec, _, _) = appearance_probs(c.card_type, &st, false);
                    let ev_score = eval_card_single_lb(&self.profile, c, disp_lb, &active_deck_pairs).total_score;
                    ui.label(RichText::new(&c.name).strong());
                    ui.label(format!("{} {}", c.card_type.as_str(), c.rarity.as_str()));
                    if let Some(lb) = self.profile.owned.get_mut(&c.id) {
                        egui::ComboBox::from_id_salt(("lb", &c.id)).width(52.0).selected_text(lb_label(*lb)).show_ui(ui, |ui| {
                            for v in 0..=4u8 { ui.selectable_value(lb, v, lb_label(v)); }
                        });
                    } else {
                        ui.label(RichText::new("—").weak());
                    }
                    ui.label(format!("HL{}", st.hint_lv));
                    ui.label(format!("{}%", st.race_bonus));
                    ui.label(format!("+{}", st.stat_bonus[5] + st.bonded_stat_bonus[5]));
                    ui.label(format!("{:.1}%", p_spec * 100.0));
                    ui.label(RichText::new(format!("{:.0}", ev_score)).strong().color(color_blue(dark)));
                    ui.label(RichText::new(format!("[{}] {}", c.tier, c.note)).size(11.5).weak());
                    ui.end_row();
                }
            });
        });
    }

    fn render_tab_uma(&mut self, ui: &mut egui::Ui, dark: bool) {
        if let Some(s) = self.last_scan.clone() {
            if let Some(uid) = s.uma_id {
                let u = get_uma(&uid);
                egui::Frame::NONE
                    .fill(color_green(dark).gamma_multiply(0.14))
                    .stroke(Stroke::new(1.0_f32, color_green(dark).gamma_multiply(0.55)))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(8.0)
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(format!("SCANNED UMA ({:.0}%): {} [Evo {}]", s.uma_conf * 100.0, u.name, u.evo_tier)).strong());
                            if ui.button("Set Active Trainee").clicked() {
                                self.set_trainee(u.id);
                            }
                        });
                        ui.label(format!("Evos: {} • Inherits: {}", u.evo_skills, u.recommended_inherits));
                        if !u.schedule_alert.is_empty() {
                            ui.label(RichText::new(u.schedule_alert).color(color_yellow(dark)));
                        }
                    });
                ui.add_space(4.0);
            }
        }

        let cur = get_uma(&self.profile.trainee_id);
        ui.group(|ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(format!("Active Trainee: {} ({:?})", cur.name, self.profile.style)).strong().size(14.5));
                if ui.button("Scan Uma (F10)").clicked() { self.trigger_scan(ScanMode::Uma, false); }
                ui.checkbox(&mut self.profile.unique_is_speed, "Unique is Speed skill");
            });
            ui.label(format!("Growth: Spd {}% / Stam {}% / Pow {}% / Guts {}% / Wit {}%  •  Evos: {}  •  Recommended Inherits: {}",
                self.profile.growth[0], self.profile.growth[1], self.profile.growth[2], self.profile.growth[3], self.profile.growth[4],
                cur.evo_skills, cur.recommended_inherits));
            if !cur.schedule_alert.is_empty() {
                ui.label(RichText::new(format!("⚠ {}", cur.schedule_alert)).color(color_yellow(dark)));
            }
        });

        ui.add_space(6.0);
        ui.group(|ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Global Meta Umas & 2nd Anni Evolved Skills").strong().size(14.0));
                ui.label("Search:");
                ui.text_edit_singleline(&mut self.uma_search);
            });
            let q = self.uma_search.to_lowercase();
            let mut pick_id: Option<&'static str> = None;
            egui::Grid::new("uma_grid").striped(true).num_columns(6).spacing([8.0, 5.0]).show(ui, |ui| {
                for h in ["", "Uma", "Style / Dist", "Evo", "Key Evos", "Schedule / Alert"] {
                    ui.label(RichText::new(h).strong().size(11.5));
                }
                ui.end_row();
                for u in UMAS {
                    if !q.is_empty() && !format!("{} {} {} {}", u.name, u.best_dists, u.evo_skills, u.schedule_alert).to_lowercase().contains(&q) { continue; }
                    if ui.small_button(if self.profile.trainee_id == u.id { "✓" } else { "Use" }).clicked() {
                        pick_id = Some(u.id);
                    }
                    ui.label(RichText::new(u.name).strong());
                    ui.label(format!("{} • {}", u.style.as_str(), u.best_dists));
                    let ec = if u.evo_tier.starts_with("SS") || u.evo_tier == "S" { color_red(dark) } else { color_blue(dark) };
                    ui.label(RichText::new(u.evo_tier).strong().color(ec));
                    ui.label(RichText::new(u.evo_skills).size(11.5));
                    ui.label(RichText::new(if u.schedule_alert.is_empty() { "Clean schedule" } else { u.schedule_alert }).size(11.5).weak());
                    ui.end_row();
                }
            });
            if let Some(id) = pick_id {
                self.set_trainee(id);
            }
        });
    }

    fn set_trainee(&mut self, id: &str) {
        let u = get_uma(id);
        self.profile.trainee_id = u.id.to_string();
        self.profile.style = u.style;
        self.profile.growth = u.growth;
        self.profile.unique_is_speed = u.unique_is_speed;
        self.save();
        self.toast(format!("Active trainee: {}", u.name));
    }

    fn render_tab_parents(&mut self, ui: &mut egui::Ui, dark: bool) {
        if let Some(s) = self.last_scan.clone() {
            if let Some(sp) = s.sparks_found {
                egui::Frame::NONE
                    .fill(color_blue(dark).gamma_multiply(0.14))
                    .stroke(Stroke::new(1.0_f32, color_blue(dark).gamma_multiply(0.55)))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(8.0)
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(format!("SCANNED SPARKS: Blue {:?} • Pink {:?} ({}★) • Whites: {}", sp.blue_stars, sp.pink_apt, sp.pink_stars, sp.whites.join(", "))).strong());
                            if ui.button("Save to Parent Library").clicked() {
                                let label = format!("Scanned Parent #{}", self.profile.parents.saved_parents.len() + 1);
                                self.profile.parents.saved_parents.push(SavedParent {
                                    id: format!("par_{}", self.profile.parents.saved_parents.len() + 1),
                                    label,
                                    unique_id: self.profile.parents.p1_unique.clone(),
                                    green_stars: 2,
                                    blue_stars: sp.blue_stars,
                                    pink_apt: sp.pink_apt.clone().unwrap_or_else(|| "Medium".into()),
                                    pink_stars: sp.pink_stars.max(1),
                                    whites: sp.whites.clone(),
                                });
                                self.save();
                                self.toast("Saved veteran parent!");
                            }
                        });
                    });
                ui.add_space(4.0);
            }
        }

        let odds = calc_parent_odds(&self.profile);
        ui.horizontal(|ui| {
            if ui.button("Scan Veteran Sparks Screen").clicked() {
                self.trigger_scan(ScanMode::Sparks, false);
            }
            ui.label(RichText::new(format!("Affinity Multiplier: ×{:.2}", odds.affinity_mult)).strong().color(color_blue(dark)));
        });

        ui.columns(2, |cols| {
            cols[0].group(|ui| {
                ui.label(RichText::new("Parent 1 (Owned) & Parent 2 (Borrow)").strong().size(14.0));
                for (lbl, uid, gst, sid) in [
                    ("Parent 1:", &mut self.profile.parents.p1_unique, &mut self.profile.parents.p1_green_stars, "p1u"),
                    ("Parent 2:", &mut self.profile.parents.p2_unique, &mut self.profile.parents.p2_green_stars, "p2u"),
                ] {
                    ui.horizontal(|ui| {
                        ui.label(lbl);
                        let cur_n = UNIQUE_INHERITS.iter().find(|u| u.id == uid.as_str()).map(|u| u.name).unwrap_or("—");
                        egui::ComboBox::from_id_salt(sid).width(220.0).selected_text(cur_n).show_ui(ui, |ui| {
                            for u in UNIQUE_INHERITS { ui.selectable_value(uid, u.id.to_string(), u.name); }
                        });
                        ui.add(egui::DragValue::new(gst).range(1..=3).suffix("★"));
                    });
                }
                ui.separator();
                ui.label(RichText::new("Combined Blue Stars (0–18★):").strong());
                ui.horizontal(|ui| {
                    for i in 0..5 {
                        ui.label(STAT_SHORT[i]);
                        ui.add(egui::DragValue::new(&mut self.profile.parents.blue_stars[i]).range(0..=18));
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("Affinity:");
                    ui.add(egui::Slider::new(&mut self.profile.parents.affinity, 0..=280));
                    ui.add(egui::DragValue::new(&mut self.shared_g1_est).range(0..=40).prefix("G1: "));
                    if ui.small_button("Est.").clicked() {
                        self.profile.parents.affinity = 62 + self.shared_g1_est * 3;
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("Target Pink:");
                    egui::ComboBox::from_id_salt("tpink").width(90.0).selected_text(&self.profile.parents.target_pink).show_ui(ui, |ui| {
                        for apt in ["Medium", "Long", "Mile", "Sprint", "Dirt", "Turf"] {
                            ui.selectable_value(&mut self.profile.parents.target_pink, apt.to_string(), apt);
                        }
                    });
                });
                let sl = ["P1", "GP1A", "GP1B", "P2", "GP2A", "GP2B"];
                ui.horizontal_wrapped(|ui| {
                    for i in 0..6 {
                        ui.label(sl[i]);
                        ui.add(egui::DragValue::new(&mut self.profile.parents.pink_slots[i]).range(0..=3).suffix("★"));
                    }
                });
            });

            cols[1].group(|ui| {
                ui.label(RichText::new("Exact 2-April Inspiration Odds").strong().size(14.0));
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("Target Pink S: {:.1}%", odds.pink_s_pct)).strong().size(18.0).color(color_blue(dark)));
                    ui.label(format!("({}★ {})", odds.pink_stars_total, self.profile.parents.target_pink));
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("P1 Green: {:.1}%", odds.p1_green_pct)).strong().color(color_green(dark)));
                    ui.separator();
                    ui.label(RichText::new(format!("P2 Green: {:.1}%", odds.p2_green_pct)).strong().color(color_green(dark)));
                });
                ui.separator();
                ui.label(RichText::new("Synergy Audit:").strong());
                for a in &odds.audits {
                    let col = if a.starts_with("TRAP") || a.starts_with("WARN") { color_red(dark) } else if a.starts_with("TIP") { color_yellow(dark) } else { color_green(dark) };
                    ui.label(RichText::new(a).color(col).size(12.0));
                }
                ui.separator();
                ui.label(RichText::new("SS+ Rank shifts White/Green stars to 20/70/10% (vs <SS 45/50/5%). 1★→2★ doubles proc odds!").weak().size(11.5));
            });
        });

        ui.add_space(6.0);
        ui.group(|ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("White Spark Looping Table (Base × 1.1ⁿ)").strong().size(14.0));
                ui.text_edit_singleline(&mut self.new_white_name);
                if ui.button("+ Add").clicked() && !self.new_white_name.trim().is_empty() {
                    self.profile.parents.white_sparks.push(WhiteSparkEntry { name: self.new_white_name.trim().into(), n: 1, stars: 2 });
                    self.new_white_name.clear();
                }
            });
            let mut del: Option<usize> = None;
            egui::Grid::new("ws_grid").striped(true).num_columns(7).spacing([10.0, 4.0]).show(ui, |ui| {
                for h in ["Skill", "n (0–6)", "Star", "2-Apr Proc", "White ○", "White ◎", "Gold"] {
                    ui.label(RichText::new(h).strong().size(11.5));
                }
                ui.end_row();
                for (i, ws) in self.profile.parents.white_sparks.iter_mut().enumerate() {
                    let p2 = white_spark_proc_2_aprils(ws.n, ws.stars, self.profile.parents.affinity);
                    let (lw, ld, lg) = white_spark_loop_odds(ws.n);
                    ui.label(RichText::new(&ws.name).strong());
                    ui.add(egui::DragValue::new(&mut ws.n).range(0..=6));
                    ui.add(egui::DragValue::new(&mut ws.stars).range(1..=3).suffix("★"));
                    ui.label(format!("{p2:.1}%"));
                    ui.label(format!("{lw:.2}%"));
                    ui.label(format!("{ld:.2}%"));
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("{lg:.2}%")).strong().color(color_yellow(dark)));
                        if ui.small_button("×").clicked() { del = Some(i); }
                    });
                    ui.end_row();
                }
            });
            if let Some(i) = del { self.profile.parents.white_sparks.remove(i); }
        });

        ui.add_space(6.0);
        ui.group(|ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("Saved Parents Library ({})", self.profile.parents.saved_parents.len())).strong().size(13.5));
                ui.text_edit_singleline(&mut self.new_parent_label);
                if ui.button("Save Current P1").clicked() {
                    let label = if self.new_parent_label.trim().is_empty() { format!("Parent {}", self.profile.parents.saved_parents.len() + 1) } else { self.new_parent_label.trim().into() };
                    self.profile.parents.saved_parents.push(SavedParent {
                        id: format!("par_{}", self.profile.parents.saved_parents.len() + 1),
                        label, unique_id: self.profile.parents.p1_unique.clone(),
                        green_stars: self.profile.parents.p1_green_stars,
                        blue_stars: self.profile.parents.blue_stars,
                        pink_apt: self.profile.parents.target_pink.clone(),
                        pink_stars: self.profile.parents.pink_slots[0],
                        whites: self.profile.parents.white_sparks.iter().filter(|w| w.n > 0).map(|w| w.name.clone()).collect(),
                    });
                    self.new_parent_label.clear();
                    self.save();
                }
            });
            for sp in &self.profile.parents.saved_parents {
                ui.label(format!("• {} — Blue {:?} • {} {}★ • Whites: {}", sp.label, sp.blue_stars, sp.pink_apt, sp.pink_stars, sp.whites.len()));
            }
        });
    }

    fn render_tab_events(&mut self, ui: &mut egui::Ui, dark: bool) {
        if let Some(s) = self.last_scan.clone() {
            if let Some(eid) = s.event_id {
                if let Some(ev) = EVENTS.iter().find(|e| e.id == eid) {
                    egui::Frame::NONE
                        .fill(color_blue(dark).gamma_multiply(0.14))
                        .stroke(Stroke::new(1.0_f32, color_blue(dark).gamma_multiply(0.55)))
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(8.0)
                        .show(ui, |ui| {
                            ui.label(RichText::new(format!("SCANNED EVENT ({:.0}%): {}", s.event_conf * 100.0, ev.name)).strong());
                            for ch in ev.choices {
                                ui.label(format!("• {} — {} ({})", ch.label, ch.effects, ch.advice));
                            }
                        });
                    ui.add_space(4.0);
                }
            }
            if !s.skills_found.is_empty() {
                ui.label(RichText::new(format!("Scanned Skills: {}", s.skills_found.join(", "))).strong().color(color_green(dark)));
            }
        }

        let g_sum = self.profile.run.lvl_red + self.profile.run.lvl_blue + self.profile.run.lvl_yellow;
        let rec = if self.profile.run.lvl_red >= 4 { "Darley (Red — Wisdom of the Sun)" } else if self.profile.run.lvl_yellow >= 4 { "Byerley (Yellow — Wisdom of the Earth)" } else { "Wait for Red/Yellow ≥Lv4 (skip Blue Sea!)" };
        ui.group(|ui| {
            ui.label(RichText::new(format!("Live Context: Those Who Ran Before → {rec} • Goddess Sum = {g_sum} {}", if g_sum >= 12 { "(★ Lv3 Gold Hint!)" } else { "(need ≥12 for Lv3)" })).strong().color(color_blue(dark)));
        });

        ui.add_space(4.0);
        ui.group(|ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Event Choice Encyclopedia (Lv50)").strong().size(14.0));
                if ui.button("Scan Skill Shop").clicked() { self.trigger_scan(ScanMode::Skills, false); }
                ui.text_edit_singleline(&mut self.event_search);
            });
            ui.horizontal_wrapped(|ui| {
                for cat in ["All", "Progenitors", "Ramonu", "Finale & Universal", "Acupuncturist", "Uma Secrets", "Staple Cards"] {
                    if ui.selectable_label(self.event_cat == cat, cat).clicked() { self.event_cat = cat.to_string(); }
                }
            });
            let q = self.event_search.to_lowercase();
            for ev in EVENTS {
                if self.event_cat != "All" && ev.category != self.event_cat { continue; }
                if !q.is_empty() && !format!("{} {} {} {}", ev.category, ev.name, ev.trigger, ev.choices.iter().map(|c| format!("{} {}", c.effects, c.advice)).collect::<Vec<_>>().join(" ")).to_lowercase().contains(&q) { continue; }
                ui.separator();
                ui.label(RichText::new(format!("{}  [{} • {}]", ev.name, ev.category, ev.trigger)).strong());
                for ch in ev.choices {
                    ui.label(format!("  • {}: {} — {}", ch.label, ch.effects, ch.advice));
                }
            }
        });

        ui.add_space(6.0);
        let tel = deck_telemetry(&self.profile);
        ui.group(|ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("SP Budget & Skill Buy-Timing").strong().size(14.0));
                ui.label("Raw SP:"); ui.add(egui::DragValue::new(&mut self.profile.run.raw_sp).range(0..=9999).speed(10));
                ui.checkbox(&mut self.profile.fast_learner, "Fast Learner (−10%)");
                ui.label(format!("GR +Red: +{} | WBC +Red: +{} | SWBC +Red: +{}", race_reward(50, tel.total_rb, true), race_reward(60, tel.total_rb, true), tel.swbc_red_sp));
            });
            let (mut total_disc, mut total_eff) = (0u32, 0u32);
            for s in &self.profile.skills {
                if s.buy {
                    total_disc += discounted_sp(s.base_sp, s.hint, self.profile.fast_learner);
                    total_eff += s.base_sp;
                }
            }
            let rem = self.profile.run.raw_sp as i32 - total_disc as i32;
            ui.label(RichText::new(format!("Discounted Cost: {total_disc} SP  •  Remaining: {rem} SP  •  Effective SP: {total_eff} SP")).strong().color(if rem < 0 { color_red(dark) } else { color_green(dark) }));
            ui.horizontal(|ui| {
                ui.text_edit_singleline(&mut self.new_skill_name);
                ui.add(egui::DragValue::new(&mut self.new_skill_cost).range(30..=600));
                if ui.button("+ Add Skill").clicked() && !self.new_skill_name.trim().is_empty() {
                    self.profile.skills.push(SkillPlanItem {
                        id: format!("sk_{}", self.profile.skills.len() + 1),
                        name: self.new_skill_name.trim().into(), base_sp: self.new_skill_cost,
                        hint: 0, buy: true, tier: "Custom".into(), timing: "Buy after Finals".into(),
                        is_trap: false, note: "Custom".into(),
                    });
                    self.new_skill_name.clear();
                }
            });
            let mut del: Option<usize> = None;
            egui::Grid::new("sp_grid").striped(true).num_columns(7).spacing([8.0, 4.0]).show(ui, |ui| {
                for h in ["Buy", "Skill", "Base", "Hint", "Cost", "Timing", ""] {
                    ui.label(RichText::new(h).strong().size(11.5));
                }
                ui.end_row();
                for (i, s) in self.profile.skills.iter_mut().enumerate() {
                    let cost = discounted_sp(s.base_sp, s.hint, self.profile.fast_learner);
                    ui.checkbox(&mut s.buy, "");
                    ui.label(RichText::new(format!("{} [{}]", s.name, s.tier)).strong());
                    ui.label(format!("{}", s.base_sp));
                    egui::ComboBox::from_id_salt(("sh", i)).width(84.0).selected_text(format!("Lv{} (−{}%)", s.hint, (HINT_DISCOUNTS[s.hint.min(5) as usize] * 100.0) as u32)).show_ui(ui, |ui| {
                        for v in 0..=5u8 { ui.selectable_value(&mut s.hint, v, format!("Lv{v} (−{}%)", (HINT_DISCOUNTS[v as usize] * 100.0) as u32)); }
                    });
                    ui.label(RichText::new(format!("{cost}")).strong());
                    ui.label(RichText::new(&s.timing).color(if s.is_trap { color_red(dark) } else { ui.visuals().text_color() }));
                    if ui.small_button("×").clicked() { del = Some(i); }
                    ui.end_row();
                }
            });
            if let Some(i) = del { self.profile.skills.remove(i); }
        });
    }

    fn render_tab_pvp(&mut self, ui: &mut egui::Ui, dark: bool) {
        let grade = grade_run_checkpoint(&self.profile);
        let gcol = match grade.level { "good" => color_green(dark), "warn" => color_yellow(dark), _ => color_red(dark) };
        ui.group(|ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Live Glue vs Salvage Checkpoint Grader").strong().size(14.5));
                ui.label(RichText::new(grade.verdict).strong().color(gcol));
            });
            for c in &grade.checks {
                let cc = match c.status { "PASS" => color_green(dark), "WARN" => color_yellow(dark), _ => color_red(dark) };
                ui.label(RichText::new(format!("[{}] {} — {}", c.status, c.label, c.detail)).color(cc));
            }
        });

        ui.add_space(6.0);
        let tgt = get_target(&self.profile.target_id);
        ui.group(|ui| {
            ui.label(RichText::new("Grandmasters PvP Calendar (Dec 2026 – Apr 2027)").strong().size(14.0));
            let deltas: Vec<String> = (0..5).map(|i| {
                let cur = self.profile.run.stats[i];
                let d = cur as i32 - tgt.stats[i] as i32;
                format!("{}: {} (eff {}, {:+})", STAT_SHORT[i], cur, eff_stat(cur), d)
            }).collect();
            ui.label(RichText::new(format!("Active {} Deltas → {}", tgt.short, deltas.join(" • "))).color(color_blue(dark)).size(12.0));
            egui::Grid::new("pvp_grid").striped(true).num_columns(4).spacing([8.0, 5.0]).show(ui, |ui| {
                for h in ["Event", "Track", "Target Stats", "Key Mechanics"] {
                    ui.label(RichText::new(h).strong().size(11.5));
                }
                ui.end_row();
                for t in TARGETS.iter().take(8) {
                    let mark = if t.id == self.profile.target_id { "★ " } else { "" };
                    ui.label(RichText::new(format!("{mark}{} ({})", t.short, t.window)).strong());
                    ui.label(RichText::new(t.track).size(11.5));
                    ui.label(format!("{}/{}/{}/{}/{}", t.stats[0], t.stats[1], t.stats[2], t.stats[3], t.stats[4]));
                    ui.label(RichText::new(t.mech).size(11.5).weak());
                    ui.end_row();
                }
            });
        });

        ui.add_space(6.0);
        let rp = evaluate_race_physics(&RaceSimInput {
            dist_m: self.rp_dist,
            is_dirt: self.rp_dirt,
            ground: self.rp_ground,
            style: self.profile.style,
            dist_prof: self.rp_dist_prof,
            mood: self.profile.run.mood.clone(),
            raw_stats: self.profile.run.stats,
            gold_recs: self.rp_gold_recs,
            white_recs: self.rp_white_recs,
            has_divine_speed: self.rp_divine,
            has_restraint: self.rp_restraint,
            downhill_m: self.rp_downhill,
            enemy_murmurs: self.rp_murmurs,
            enemy_eyes: self.rp_eyes,
            enemy_white_hp_debuffs: self.rp_w_hp,
            enemy_dominators: self.rp_doms,
            enemy_keen_eyes: self.rp_keens,
            enemy_hesitants: self.rp_hesit,
        });
        ui.group(|ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Exact Race Physics & Stamina / Debuff Survival Calculator").strong().size(14.0));
                if is_debuffer_target(&self.profile.target_id) {
                    ui.label(RichText::new("DEBUFFER MODE").strong().color(color_red(dark)));
                }
                if ui.button("Sync Target Track").clicked() {
                    let (d_m, d_dirt, d_g, d_dh) = course_preset_for_target(&self.profile.target_id);
                    self.rp_dist = d_m;
                    self.rp_dirt = d_dirt;
                    self.rp_ground = d_g;
                    self.rp_downhill = d_dh;
                }
            });
            ui.label(
                RichText::new(format!(
                    "Live input: {}/{}/{}/{}/{} • {} • Mood: {} (umamusu.wiki/Game:Mechanics)",
                    self.profile.run.stats[0],
                    self.profile.run.stats[1],
                    self.profile.run.stats[2],
                    self.profile.run.stats[3],
                    self.profile.run.stats[4],
                    self.profile.style.as_str(),
                    self.profile.run.mood
                ))
                .weak()
                .size(11.5),
            );
            ui.horizontal_wrapped(|ui| {
                ui.label("Dist:");
                ui.add(egui::DragValue::new(&mut self.rp_dist).range(1000..=3600).speed(100).suffix("m"));
                ui.checkbox(&mut self.rp_dirt, "Dirt");
                ui.label("Ground:");
                egui::ComboBox::from_id_salt("rp_ground").width(74.0).selected_text(self.rp_ground.label()).show_ui(ui, |ui| {
                    for g in GroundCond::ALL {
                        ui.selectable_value(&mut self.rp_ground, g, g.label());
                    }
                });
                ui.label("Downhill:");
                ui.add(egui::DragValue::new(&mut self.rp_downhill).range(0..=1200).speed(50).suffix("m"));
                ui.label("Dist Prof:");
                egui::ComboBox::from_id_salt("rp_dprof").width(48.0).selected_text(self.rp_dist_prof.label()).show_ui(ui, |ui| {
                    for dp in DistProf::ALL {
                        ui.selectable_value(&mut self.rp_dist_prof, dp, dp.label());
                    }
                });
            });
            ui.horizontal_wrapped(|ui| {
                ui.label("Own Recs:");
                ui.add(egui::DragValue::new(&mut self.rp_gold_recs).range(0..=5).prefix("Gold:"));
                ui.add(egui::DragValue::new(&mut self.rp_white_recs).range(0..=8).prefix("White:"));
                ui.checkbox(&mut self.rp_divine, "Divine Speed");
                ui.checkbox(&mut self.rp_restraint, "Restraint (-3% Rush)");
            });
            ui.horizontal_wrapped(|ui| {
                ui.label("Enemy HP Debuffs:");
                ui.add(egui::DragValue::new(&mut self.rp_murmurs).range(0..=4).prefix("Murmur:"));
                ui.add(egui::DragValue::new(&mut self.rp_eyes).range(0..=4).prefix("Eyes:"));
                ui.add(egui::DragValue::new(&mut self.rp_w_hp).range(0..=8).prefix("White:"));
                ui.separator();
                ui.label("Speed Debuffs:");
                ui.add(egui::DragValue::new(&mut self.rp_doms).range(0..=4).prefix("Dom:"));
                ui.add(egui::DragValue::new(&mut self.rp_keens).range(0..=4).prefix("Keen:"));
                ui.add(egui::DragValue::new(&mut self.rp_hesit).range(0..=6).prefix("Hesit:"));
            });
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(format!("Skill Proc: {:.1}%", rp.skill_proc_pct)).strong().color(color_blue(dark)));
                ui.separator();
                ui.label(RichText::new(format!("Rushed: {:.1}%", rp.rushed_chance_pct)).strong().color(if rp.rushed_chance_pct > 14.0 { color_yellow(dark) } else { color_green(dark) }));
                ui.separator();
                ui.label(RichText::new(format!("Max Spurt: {:.2} m/s", rp.max_spurt_speed)).strong());
                ui.label(RichText::new(format!("(StamLB +{:.3} m/s • ConservePow +{:.3} m/s²)", rp.stam_limit_break_mps, rp.conserve_power_accel)).weak().size(11.5));
            });
            let (verdict, vcol) = if rp.survives_rushed_and_debuffs {
                ("SURVIVES (Rushed + Debuffs)", color_green(dark))
            } else if rp.survives_clean {
                ("CLEAN ONLY — Vulnerable to Rush/Debuffs", color_yellow(dark))
            } else {
                ("RUNS OUT OF HP (Clean!)", color_red(dark))
            };
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(format!("HP Verdict: {verdict}")).strong().color(vcol));
                ui.label(format!("(Margin clean {:+.0} / worst {:+.0} HP)", rp.hp_margin_clean, rp.hp_margin_rushed_debuffed));
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(format!("Req Raw Stam → Clean: {} | Rushed: {} | vs Debuffs: {}", rp.req_stam_clean, rp.req_stam_rushed, rp.req_stam_debuffed)).strong());
                ui.separator();
                ui.label(RichText::new(format!("Speed Debuff Loss: {:.2} lengths", rp.speed_debuff_lengths_lost)).strong().color(if rp.speed_debuff_lengths_lost > 0.0 { color_red(dark) } else { color_green(dark) }));
            });
            ui.label(RichText::new(format!("Max HP: {:.0} (Avail after debuffs: {:.0}) • Need Clean/Rushed: {:.0}/{:.0} • Guts Spurt Mult: ×{:.3}", rp.max_hp, rp.hp_avail_after_debuffs, rp.hp_needed_clean, rp.hp_needed_rushed, rp.guts_hp_mult)).weak().size(11.5));
        });

        ui.add_space(6.0);
        ui.group(|ui| {
            ui.label(RichText::new("Universal Stamina Reference Matrix").strong().size(14.0));
            egui::Grid::new("stam_grid").striped(true).num_columns(5).spacing([10.0, 4.0]).show(ui, |ui| {
                for h in ["Track", "0 Gold Rec", "1 Gold Rec", "1G + 2 Debuffs", "Deck Adjustment"] {
                    ui.label(RichText::new(h).strong().size(11.5));
                }
                ui.end_row();
                for r in STAMINA_MATRIX {
                    ui.label(RichText::new(r.track).strong());
                    ui.label(r.g0); ui.label(r.g1); ui.label(r.g2);
                    ui.label(RichText::new(r.adj).size(11.5).weak());
                    ui.end_row();
                }
            });
        });

        ui.add_space(6.0);
        ui.collapsing("Top 14 UG & Debuffer Traps Quick-Check", |ui| {
            for (title, desc) in UG_TRAPS {
                ui.label(RichText::new(*title).strong());
                ui.label(RichText::new(*desc).weak().size(12.0));
            }
        });
    }

    fn render_tab_calib(&mut self, ui: &mut egui::Ui, dark: bool) {
        ui.group(|ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("ROI Box Calibration & Live Capture Preview").strong().size(14.5));
                if ui.button("Capture Frame (F8)").clicked() { self.trigger_scan(ScanMode::TrainingOrEvent, true); }
                if ui.button("Portrait 9:16 Preset").clicked() { self.profile.rois = RoiSet::portrait_9x16(); self.save(); }
                if ui.button("Steam Landscape 16:9 Preset").clicked() { self.profile.rois = RoiSet::landscape_steam_16x9(); self.save(); }
                ui.label("Auto-Scan ms:");
                ui.add(egui::DragValue::new(&mut self.profile.settings.interval_ms).range(400..=3000).speed(50));
                if ui.button("Save ROIs").clicked() { self.save(); self.toast("Saved ROI calibration!"); }
            });
            ui.label(RichText::new("Tip: Drag & drop any PNG/JPG Umamusume screenshot onto this window to calibrate offline!").weak().size(12.0));
        });

        ui.add_space(4.0);
        if let Some(ref tex) = self.preview_tex {
            let max_w = ui.available_width().min(760.0);
            let aspect = if self.preview_size.0 > 0 { self.preview_size.1 as f32 / self.preview_size.0 as f32 } else { 0.5625 };
            let img_size = Vec2::new(max_w, (max_w * aspect).min(520.0));
            let (rect, _) = ui.allocate_exact_size(img_size, egui::Sense::hover());
            let painter = ui.painter();
            painter.image(tex.id(), rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);

            let rois = [
                ("Shards", self.profile.rois.shard_bar, color_red(dark)),
                ("Energy", self.profile.rois.energy_bar, color_green(dark)),
                ("Date", self.profile.rois.date_phase, color_blue(dark)),
                ("Stats", self.profile.rois.stats_row, color_yellow(dark)),
                ("Fail%", self.profile.rois.fail_pct, color_red(dark)),
                ("Event", self.profile.rois.event_title, color_blue(dark)),
            ];
            for (lbl, r, col) in rois {
                let c = r.clamped();
                let r_px = Rect::from_min_size(
                    Pos2::new(rect.min.x + c.x * rect.width(), rect.min.y + c.y * rect.height()),
                    Vec2::new(c.w * rect.width(), c.h * rect.height()),
                );
                painter.rect_stroke(r_px, CornerRadius::ZERO, Stroke::new(2.0_f32, col), StrokeKind::Outside);
                painter.text(r_px.min + Vec2::new(2.0, -13.0), egui::Align2::LEFT_TOP, lbl, FontId::proportional(11.5), col);
            }
        } else {
            ui.label(RichText::new("No preview frame captured yet. Select your Umamusume window and click Capture Frame, or drop a screenshot.").weak());
        }

        ui.add_space(4.0);
        ui.group(|ui| {
            ui.label(RichText::new("Fine-Tune Normalized ROI Boxes (0.0 – 1.0)").strong());
            for (lbl, r) in [
                ("Shard Bar (8 slots)", &mut self.profile.rois.shard_bar),
                ("Energy Bar", &mut self.profile.rois.energy_bar),
                ("Date / Phase", &mut self.profile.rois.date_phase),
                ("Mood Badge", &mut self.profile.rois.mood_badge),
                ("Stats Row", &mut self.profile.rois.stats_row),
                ("Fail %", &mut self.profile.rois.fail_pct),
                ("Train Gains", &mut self.profile.rois.train_gains),
                ("Event Title", &mut self.profile.rois.event_title),
                ("Card Title (F9)", &mut self.profile.rois.card_title),
                ("Uma Title (F10)", &mut self.profile.rois.uma_title),
                ("Sparks Area", &mut self.profile.rois.spark_area),
                ("Skills Area", &mut self.profile.rois.skill_area),
            ] {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(lbl).strong());
                    ui.add(egui::Slider::new(&mut r.x, 0.0..=0.95).prefix("x:").step_by(0.005));
                    ui.add(egui::Slider::new(&mut r.y, 0.0..=0.95).prefix("y:").step_by(0.005));
                    ui.add(egui::Slider::new(&mut r.w, 0.02..=1.0).prefix("w:").step_by(0.005));
                    ui.add(egui::Slider::new(&mut r.h, 0.02..=1.0).prefix("h:").step_by(0.005));
                });
            }
            if let Some(ref frame) = self.last_preview_frame {
                let sh = classify_shard_bar(frame, &self.profile.rois.shard_bar);
                let en = detect_energy_pct(frame, &self.profile.rois.energy_bar);
                ui.separator();
                ui.label(format!("Live HSV Check — Shards: {sh:?} • Energy: {en:?}"));
            }
            if let Some(ref s) = self.last_scan {
                for (k, v) in &s.raw_debug {
                    ui.label(RichText::new(format!("OCR [{k}]: {}", v.replace('\n', " "))).size(11.5).weak());
                }
            }
        });
    }
}
