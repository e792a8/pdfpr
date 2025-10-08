use clap::Parser;
use eframe::egui::{self};
use pdfium_render::prelude::*;
use std::path::{Path, PathBuf};

#[derive(clap::Parser)]
#[command(about, version)]
struct Args {
    file: Option<PathBuf>,
    #[clap(long = "password", short = 'p')]
    password: Option<String>,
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
    lr: f32,
    rud: f32,
    args: Args,
    document: Option<bool>,
}

impl App {
    fn new(_cc: &eframe::CreationContext<'_>, args: Args) -> Self {
        // Customize egui here with cc.egui_ctx.set_fonts and cc.egui_ctx.set_visuals.
        // Restore app state using cc.storage (requires the "persistence" feature).
        // Use the cc.gl (a glow::Context) to create graphics shaders and buffers that you can use
        // for e.g. egui::PaintCallback.
        Self {
            lr: 0.6,
            rud: 0.5,
            args,
            document: None,
        }
    }
}

fn load_pdf(file: &Path, password: Option<&str>) -> Result<(), PdfiumError> {
    let pdfium = Pdfium::default();
    let document = pdfium.load_pdf_from_file(file, password)?;
    for page in document.pages().iter() {
        todo!()
    }
    Ok(())
}

fn split_panel_h(ui: &mut egui::Ui, ratio: &mut f32) -> (egui::Ui, egui::Ui) {
    let total_rect = ui.max_rect();
    let handle_width = 12.0;

    let panel_width = total_rect.width();
    let center_x = total_rect.left() + panel_width * *ratio;
    let left_x = center_x - handle_width / 2.0;
    let right_x = center_x + handle_width / 2.0;

    let left_rect = total_rect.split_left_right_at_x(left_x).0;
    let right_rect = total_rect.split_left_right_at_x(right_x).1;

    let handle_rect = egui::Rect::from_min_max(
        egui::pos2(left_x, total_rect.min.y),
        egui::pos2(right_x, total_rect.max.y),
    );

    let handle_color = ui.visuals().widgets.active.bg_fill;
    ui.painter().line_segment(
        [
            egui::pos2(center_x, total_rect.min.y),
            egui::pos2(center_x, total_rect.max.y),
        ],
        egui::Stroke::new(1.0, handle_color),
    );

    if ui
        .interact(
            handle_rect,
            ui.id().with("split_handle"),
            egui::Sense::drag(),
        )
        .dragged()
    {
        ui.input(|input| {
            *ratio = ((input.pointer.hover_pos().unwrap().x - total_rect.min.x)
                / total_rect.width())
            .clamp(0.1, 0.9);
        });
    }

    (
        ui.new_child(egui::UiBuilder::new().max_rect(left_rect)),
        ui.new_child(egui::UiBuilder::new().max_rect(right_rect)),
    )
}

fn split_panel_v(ui: &mut egui::Ui, ratio: &mut f32) -> (egui::Ui, egui::Ui) {
    let total_rect = ui.max_rect();
    let handle_height = 12.0;

    let panel_height = total_rect.height();
    let center_y = total_rect.top() + panel_height * *ratio;
    let top_y = center_y - handle_height / 2.0;
    let bot_y = center_y + handle_height / 2.0;

    let top_rect = total_rect.split_top_bottom_at_y(top_y).0;
    let bot_rect = total_rect.split_top_bottom_at_y(bot_y).1;

    let handle_rect = egui::Rect::from_min_max(
        egui::pos2(total_rect.min.x, top_y),
        egui::pos2(total_rect.max.x, bot_y),
    );

    let handle_color = ui.visuals().widgets.active.bg_fill;
    ui.painter().line_segment(
        [
            egui::pos2(total_rect.min.x, center_y),
            egui::pos2(total_rect.max.x, center_y),
        ],
        egui::Stroke::new(1.0, handle_color),
    );

    if ui
        .interact(
            handle_rect,
            ui.id().with("split_handle"),
            egui::Sense::drag(),
        )
        .dragged()
    {
        ui.input(|input| {
            *ratio = ((input.pointer.hover_pos().unwrap().y - total_rect.min.y)
                / total_rect.height())
            .clamp(0.1, 0.9);
        });
    }

    (
        ui.new_child(egui::UiBuilder::new().max_rect(top_rect)),
        ui.new_child(egui::UiBuilder::new().max_rect(bot_rect)),
    )
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            let (mut left_ui, mut right_ui) = split_panel_h(ui, &mut self.lr);
            if self.document.is_none() {
                left_ui.label("No open PDF.");
                if left_ui.button("Open PDF...").clicked() {
                    if let Some(path) = rfd::FileDialog::new().pick_file() {
                        load_pdf(&path, None).unwrap();
                    }
                }
            }
            let (mut ru, mut rd) = split_panel_v(&mut right_ui, &mut self.rud);
            ru.label("next slide");
            rd.label("notes");
        });
    }
}
