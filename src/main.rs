use clap::Parser;
use eframe::egui;
use std::path::PathBuf;

#[derive(clap::Parser)]
struct Args {
    file: Option<PathBuf>,
}

fn main() {
    let args = Args::parse();
    let native_options = eframe::NativeOptions::default();
    eframe::run_native(
        "pdfpr",
        native_options,
        Box::new(|cc| Ok(Box::new(App::new(cc, args)))),
    )
    .unwrap();
}

struct App {
    args: Args,
}

impl App {
    fn new(_cc: &eframe::CreationContext<'_>, args: Args) -> Self {
        // Customize egui here with cc.egui_ctx.set_fonts and cc.egui_ctx.set_visuals.
        // Restore app state using cc.storage (requires the "persistence" feature).
        // Use the cc.gl (a glow::Context) to create graphics shaders and buffers that you can use
        // for e.g. egui::PaintCallback.
        Self { args }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label("current slide");
                    ui.separator();
                    ui.label("tools");
                });
                ui.separator();
                ui.vertical(|ui| {
                    ui.label("next slide");
                    ui.separator();
                    ui.label("notes");
                });
            });
        });
    }
}
