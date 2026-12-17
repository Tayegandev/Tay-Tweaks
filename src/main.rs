#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::{egui, App, CreationContext, Frame};
use egui::{Align, Align2, Color32, FontId, Layout, RichText, Stroke, Vec2};
use serde::Deserialize;
use std::{
    collections::HashSet,
    path::PathBuf,
    process::Command,
    sync::mpsc::{self, Receiver, Sender},
    thread,
};

const ACCENT: Color32 = Color32::from_rgb(255, 126, 54);
const GREEN: Color32 = Color32::from_rgb(74, 214, 126);
const BG: Color32 = Color32::from_rgb(12, 13, 17);
const CARD: Color32 = Color32::from_rgb(22, 24, 30);
const MUTED: Color32 = Color32::from_rgb(157, 164, 177);

#[derive(Clone, Debug, Deserialize)]
struct Tweak {
    #[serde(rename = "Id")] id: String,
    #[serde(rename = "Name")] name: String,
    #[serde(rename = "Group")] group: String,
    #[serde(rename = "Default")] default: bool,
    #[serde(rename = "Advanced")] advanced: bool,
    #[serde(rename = "Desc")] desc: String,
}

#[derive(Debug, Deserialize)]
struct ApplyResult {
    #[serde(rename = "Success")] success: bool,
    #[serde(rename = "Applied", default)] applied: Vec<String>,
    #[serde(rename = "Failed", default)] failed: Vec<FailedTweak>,
    #[serde(rename = "Message", default)] message: String,
}
#[derive(Debug, Deserialize)]
struct FailedTweak {
    #[serde(rename = "Name", default)] name: String,
    #[serde(rename = "Reason", default)] reason: String,
}

enum WorkerMessage {
    Catalog(Result<Vec<Tweak>, String>),
    Applied(Result<ApplyResult, String>),
    Undone(Result<String, String>),
}

struct TayTweaksApp {
    tx: Sender<WorkerMessage>,
    rx: Receiver<WorkerMessage>,
    tweaks: Vec<Tweak>,
    selected: HashSet<String>,
    filter: String,
    category: String,
    include_restore_point: bool,
    confirm_apply: bool,
    confirm_undo: bool,
    busy: bool,
    status: String,
    details: String,
    show_details: bool,
    catalog_loaded: bool,
}

impl TayTweaksApp {
    fn new(_cc: &CreationContext<'_>) -> Self {
        let (tx, rx) = mpsc::channel();
        let app = Self {
            tx: tx.clone(), rx, tweaks: Vec::new(), selected: HashSet::new(),
            filter: String::new(), category: "All categories".into(),
            include_restore_point: false, confirm_apply: false, confirm_undo: false,
            busy: true, status: "Loading tweak library…".into(), details: String::new(),
            show_details: false, catalog_loaded: false,
        };
        Self::load_catalog_async(tx);
        app
    }

    fn script_path() -> Result<PathBuf, String> {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let dir = exe.parent().ok_or("Could not locate application folder")?;
        let path = dir.join("TayTweaks.ps1");
        if !path.exists() {
            return Err(format!("TayTweaks.ps1 was not found beside the application:\n{}", path.display()));
        }
        Ok(path)
    }

    fn run_backend(args: &[String]) -> Result<String, String> {
        let script = Self::script_path()?;
        let output = Command::new("powershell.exe")
            .args(["-NoLogo", "-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File"])
            .arg(script)
            .args(args)
            .output()
            .map_err(|e| format!("Could not start Windows PowerShell: {e}"))?;
        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        if !output.status.success() {
            return Err(if !stderr.is_empty() { stderr } else if !stdout.is_empty() { stdout } else { format!("PowerShell exited with {}", output.status) });
        }
        if stdout.is_empty() { return Err(if stderr.is_empty() { "The tweak engine returned no output.".into() } else { stderr }); }
        Ok(stdout)
    }

    fn load_catalog_async(tx: Sender<WorkerMessage>) {
        thread::spawn(move || {
            let result = Self::run_backend(&["-CliList".into()])
                .and_then(|json| serde_json::from_str::<Vec<Tweak>>(&json).map_err(|e| format!("Could not read tweak catalog: {e}")));
            let _ = tx.send(WorkerMessage::Catalog(result));
        });
    }

    fn apply_async(&mut self) {
        let ids: Vec<String> = self.selected.iter().cloned().collect();
        let mut args = vec!["-CliApply".to_string()];
        args.extend(ids);
        if self.include_restore_point { args.push("-CreateRestorePoint".into()); }
        let tx = self.tx.clone();
        self.busy = true;
        self.status = "Applying selected tweaks…".into();
        thread::spawn(move || {
            let result = Self::run_backend(&args)
                .and_then(|json| serde_json::from_str::<ApplyResult>(&json).map_err(|e| format!("Could not read apply report: {e}")));
            let _ = tx.send(WorkerMessage::Applied(result));
        });
    }

    fn undo_async(&mut self) {
        let tx = self.tx.clone();
        self.busy = true;
        self.status = "Restoring previous registry values…".into();
        thread::spawn(move || {
            let result = Self::run_backend(&["-CliUndo".into()]);
            let _ = tx.send(WorkerMessage::Undone(result));
        });
    }

    fn poll_worker(&mut self, ctx: &egui::Context) {
        while let Ok(message) = self.rx.try_recv() {
            self.busy = false;
            match message {
                WorkerMessage::Catalog(Ok(items)) => {
                    let defaults: HashSet<String> = items.iter().filter(|t| t.default).map(|t| t.id.clone()).collect();
                    self.selected = defaults;
                    self.tweaks = items;
                    self.catalog_loaded = true;
                    self.status = format!("Ready • {} tweaks available", self.tweaks.len());
                }
                WorkerMessage::Catalog(Err(e)) => self.status = format!("Could not load tweaks: {e}"),
                WorkerMessage::Applied(Ok(report)) => {
                    self.status = report.message.clone();
                    self.details = if report.failed.is_empty() {
                        format!("Applied {} tweak(s).\nUse Undo last session to restore saved registry values.", report.applied.len())
                    } else {
                        let mut d = format!("Applied {} tweak(s); {} failed and were rolled back individually.\n\n", report.applied.len(), report.failed.len());
                        for f in report.failed { d.push_str(&format!("• {}\n  {}\n\n", f.name, f.reason)); }
                        d
                    };
                    self.show_details = true;
                    if report.success { self.selected.clear(); }
                }
                WorkerMessage::Applied(Err(e)) => {
                    self.status = format!("Apply failed: {e}");
                    self.details = e;
                    self.show_details = true;
                }
                WorkerMessage::Undone(Ok(output)) => {
                    self.status = "Undo completed.".into();
                    self.details = output;
                    self.show_details = true;
                }
                WorkerMessage::Undone(Err(e)) => {
                    self.status = format!("Undo failed: {e}");
                    self.details = e;
                    self.show_details = true;
                }
            }
            ctx.request_repaint();
        }
    }

    fn filtered<'a>(&'a self) -> Vec<&'a Tweak> {
        self.tweaks.iter().filter(|t| {
            let category_ok = self.category == "All categories" || self.category == t.group;
            let q = self.filter.trim().to_lowercase();
            category_ok && (q.is_empty() || t.name.to_lowercase().contains(&q) || t.desc.to_lowercase().contains(&q) || t.group.to_lowercase().contains(&q))
        }).collect()
    }
}

impl App for TayTweaksApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut Frame) {
        self.poll_worker(ctx);
        let mut style = (*ctx.style()).clone();
        style.visuals.dark_mode = true;
        style.visuals.window_fill = CARD;
        style.visuals.panel_fill = BG;
        style.visuals.widgets.inactive.bg_fill = Color32::from_rgb(31, 34, 42);
        style.visuals.widgets.hovered.bg_fill = Color32::from_rgb(48, 51, 61);
        style.visuals.widgets.active.bg_fill = ACCENT;
        style.visuals.selection.bg_fill = ACCENT;
        ctx.set_style(style);

        egui::TopBottomPanel::top("header").frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin::symmetric(22, 16))).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new("TAYTWEAKS").size(26.0).strong().color(ACCENT));
                    ui.label(RichText::new("Best tweaks. Better performance. Your control.").size(12.5).color(MUTED));
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new("v9.0 • RUST UI").size(11.0).color(GREEN).strong());
                    ui.label(RichText::new(format!("{} selected", self.selected.len())).color(MUTED));
                });
            });
        });

        egui::TopBottomPanel::bottom("actions").frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin::symmetric(22, 13))).show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.add_enabled(!self.busy, egui::Button::new(RichText::new("Apply selected").strong().color(Color32::BLACK)).fill(ACCENT).min_size(Vec2::new(145.0, 38.0))).clicked() {
                    if !self.selected.is_empty() { self.confirm_apply = true; }
                }
                if ui.add_enabled(!self.busy, egui::Button::new("Undo last session").min_size(Vec2::new(145.0, 38.0))).clicked() {
                    self.confirm_undo = true;
                }
                if ui.add_enabled(!self.busy, egui::Button::new("Select all").min_size(Vec2::new(100.0, 38.0))).clicked() {
                    self.selected = self.filtered().iter().map(|t| t.id.clone()).collect();
                }
                if ui.add_enabled(!self.busy, egui::Button::new("Clear selection").min_size(Vec2::new(115.0, 38.0))).clicked() {
                    self.selected.clear();
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new(&self.status).size(11.5).color(MUTED));
                });
            });
        });

        egui::CentralPanel::default().frame(egui::Frame::new().fill(BG).inner_margin(egui::Margin::symmetric(22, 14))).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add_sized([260.0, 34.0], egui::TextEdit::singleline(&mut self.filter).hint_text("Search tweaks…"));
                let mut cats: Vec<String> = self.tweaks.iter().map(|t| t.group.clone()).collect();
                cats.sort(); cats.dedup();
                egui::ComboBox::from_id_salt("categories").selected_text(&self.category).show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.category, "All categories".into(), "All categories");
                    for c in cats { ui.selectable_value(&mut self.category, c.clone(), c); }
                });
                ui.checkbox(&mut self.include_restore_point, "Create restore point first (optional)");
                if self.busy { ui.spinner(); }
            });
            ui.add_space(10.0);
            if !self.catalog_loaded && !self.busy {
                ui.colored_label(Color32::LIGHT_RED, &self.status);
            } else if self.tweaks.is_empty() {
                ui.centered_and_justified(|ui| { ui.label(RichText::new("Loading the tweak library…").color(MUTED)); });
            } else {
                let visible = self.filtered();
                let count = visible.len();
                let card_width = ((ui.available_width() - 24.0) / 3.0).max(180.0);
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    egui::Grid::new("tweak_cards").num_columns(3).spacing(Vec2::new(12.0, 12.0)).show(ui, |ui| {
                        for (i, tweak) in visible.iter().enumerate() {
                            let selected = self.selected.contains(&tweak.id);
                            egui::Frame::group(ui.style()).fill(CARD).stroke(Stroke::new(1.0, Color32::from_rgb(48, 52, 62))).inner_margin(egui::Margin::same(12)).show(ui, |ui| {
                                ui.set_min_size(Vec2::new(card_width, 126.0));
                                ui.set_max_width(card_width);
                                ui.horizontal(|ui| {
                                    let mut checked = selected;
                                    if ui.checkbox(&mut checked, "").changed() {
                                        if checked { self.selected.insert(tweak.id.clone()); } else { self.selected.remove(&tweak.id); }
                                    }
                                    ui.label(RichText::new(&tweak.name).strong().size(13.0));
                                });
                                ui.label(RichText::new(&tweak.group).size(10.5).color(ACCENT));
                                ui.add_space(3.0);
                                ui.label(RichText::new(&tweak.desc).size(11.0).color(MUTED));
                                if tweak.advanced { ui.label(RichText::new("ADVANCED").size(9.0).color(Color32::from_rgb(230, 184, 95))); }
                            });
                            if i % 3 == 2 || i + 1 == count { ui.end_row(); }
                        }
                    });
                });
            }
        });

        if self.confirm_apply {
            egui::Window::new("Confirm changes").collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, Vec2::ZERO).show(ctx, |ui| {
                ui.set_min_width(410.0);
                ui.label(RichText::new(format!("Apply {} selected tweak(s)?", self.selected.len())).size(16.0).strong());
                ui.add_space(6.0);
                ui.label(RichText::new("A registry snapshot is saved automatically so supported changes can be undone.").color(MUTED));
                if self.include_restore_point {
                    ui.label(RichText::new("A Windows restore point will also be attempted. If Windows cannot create one, no tweaks will be applied.").color(MUTED));
                } else {
                    ui.label(RichText::new("System Restore is not required.").color(GREEN));
                }
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if ui.add_sized([125.0, 38.0], egui::Button::new(RichText::new("Yes, apply").strong().color(Color32::BLACK)).fill(ACCENT)).clicked() {
                        self.confirm_apply = false; self.apply_async();
                    }
                    if ui.add_sized([100.0, 38.0], egui::Button::new("No, cancel")).clicked() { self.confirm_apply = false; }
                });
            });
        }
        if self.confirm_undo {
            egui::Window::new("Undo last session").collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, Vec2::ZERO).show(ctx, |ui| {
                ui.set_min_width(390.0);
                ui.label("Restore the registry values saved before the last apply session?");
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if ui.add_sized([125.0, 38.0], egui::Button::new(RichText::new("Yes, undo").strong().color(Color32::BLACK)).fill(ACCENT)).clicked() {
                        self.confirm_undo = false; self.undo_async();
                    }
                    if ui.add_sized([100.0, 38.0], egui::Button::new("No, cancel")).clicked() { self.confirm_undo = false; }
                });
            });
        }
        if self.show_details {
            egui::Window::new("TayTweaks report").collapsible(false).resizable(true).anchor(Align2::CENTER_CENTER, Vec2::ZERO).show(ctx, |ui| {
                ui.set_min_width(430.0);
                ui.label(&self.details);
                if ui.button("Close").clicked() { self.show_details = false; }
            });
        }
        if self.busy { ctx.request_repaint_after(std::time::Duration::from_millis(120)); }
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1160.0, 820.0])
            .with_min_inner_size([860.0, 620.0])
            .with_title("TayTweaks v9"),
        ..Default::default()
    };
    eframe::run_native("TayTweaks v9", options, Box::new(|cc| Ok(Box::new(TayTweaksApp::new(cc)))))
}
