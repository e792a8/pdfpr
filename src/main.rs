use clap::Parser;
use eframe::egui;
use pdfium_render::prelude::*;
use std::{
    fmt::Display,
    path::{Path, PathBuf},
};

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
    lud: f32,
    current_slide: usize,
    present_on: bool,
    present_full_screen: bool,
    second_screen_notes_mode: SecondScreenNotesMode,
    laser_on: bool,
    laser_pos: Option<egui::Vec2>,
    args: Args,
    pages: Option<Vec<egui::TextureHandle>>,
}

#[derive(PartialEq, Eq)]
enum SecondScreenNotesMode {
    None,
    Right,
    Bottom,
}

impl SecondScreenNotesMode {
    fn content_uv(&self) -> egui::Rect {
        match self {
            SecondScreenNotesMode::None => {
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0))
            }
            SecondScreenNotesMode::Right => {
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(0.5, 1.0))
            }
            SecondScreenNotesMode::Bottom => {
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 0.5))
            }
        }
    }
    fn notes_uv(&self) -> egui::Rect {
        match self {
            SecondScreenNotesMode::None => {
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0))
            }
            SecondScreenNotesMode::Right => {
                egui::Rect::from_min_max(egui::pos2(0.5, 0.0), egui::pos2(1.0, 1.0))
            }
            SecondScreenNotesMode::Bottom => {
                egui::Rect::from_min_max(egui::pos2(0.0, 0.5), egui::pos2(1.0, 1.0))
            }
        }
    }
}

impl Display for SecondScreenNotesMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SecondScreenNotesMode::None => write!(f, "none"),
            SecondScreenNotesMode::Right => write!(f, "right half"),
            SecondScreenNotesMode::Bottom => write!(f, "bottom half"),
        }
    }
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
            lud: 0.6,
            current_slide: 0,
            present_on: false,
            present_full_screen: false,
            second_screen_notes_mode: SecondScreenNotesMode::None,
            laser_on: false,
            laser_pos: None,
            args,
            pages: None,
        }
    }
}

fn load_pdf(
    ctx: &egui::Context,
    file: &Path,
    password: Option<&str>,
) -> Result<Vec<egui::TextureHandle>, PdfiumError> {
    let pdfium = Pdfium::default();
    let document = pdfium.load_pdf_from_file(file, password)?;
    let render_config = PdfRenderConfig::new()
        .set_maximum_height(2160)
        .set_target_width(3840);
    document
        .pages()
        .iter()
        .enumerate()
        .map(|(i, page)| {
            Ok({
                let image = page.render_with_config(&render_config)?.as_image();
                let _size = egui::vec2(image.width() as f32, image.height() as f32);

                // Convert DynamicImage to egui::ColorImage
                let color_image = {
                    let rgba = image.to_rgba8();
                    let size = [rgba.width() as usize, rgba.height() as usize];
                    let pixels = rgba
                        .pixels()
                        .map(|p| egui::Color32::from_rgba_unmultiplied(p[0], p[1], p[2], p[3]))
                        .collect();
                    egui::ColorImage::new(size, pixels)
                };

                // Upload to texture
                ctx.load_texture(
                    format!("page{i}"),
                    color_image,
                    egui::TextureOptions::default(),
                )
            })
        })
        .collect()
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
    ui.painter().vline(
        center_x,
        total_rect.min.y..=total_rect.max.y,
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
        ui.new_child(
            egui::UiBuilder::new()
                .id_salt("child_left")
                .max_rect(left_rect),
        ),
        ui.new_child(
            egui::UiBuilder::new()
                .id_salt("child_right")
                .max_rect(right_rect),
        ),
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
    ui.painter().hline(
        total_rect.min.x..=total_rect.max.x,
        center_y,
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
        ui.new_child(
            egui::UiBuilder::new()
                .id_salt("child_up")
                .max_rect(top_rect),
        ),
        ui.new_child(
            egui::UiBuilder::new()
                .id_salt("child_down")
                .max_rect(bot_rect),
        ),
    )
}

fn rect_fit(rect: egui::Rect, size: egui::Vec2) -> egui::Rect {
    let rect_size = rect.size();
    let fit_size = if size.x / size.y > rect_size.x / rect_size.y {
        size * rect_size.x / size.x
    } else {
        size * rect_size.y / size.y
    };
    egui::Rect::from_center_size(rect.center(), fit_size)
}

fn put_page(ui: &egui::Ui, page: &egui::TextureHandle, uv: egui::Rect) -> egui::Rect {
    let page_size = page.size_vec2();
    let rect = rect_fit(ui.max_rect(), page_size * uv.size());
    ui.painter()
        .image(page.id(), rect, uv, egui::Color32::WHITE);
    rect
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            let (mut left_ui, mut right_ui) = split_panel_h(ui, &mut self.lr);
            let (mut ru, mut rd) = split_panel_v(&mut right_ui, &mut self.rud);
            let (mut lu, mut ld) = split_panel_v(&mut left_ui, &mut self.lud);

            if self.pages.is_none() {
                if let Some(path) = &self.args.file {
                    self.pages = Some(load_pdf(ctx, path, self.args.password.as_deref()).unwrap());
                }
                left_ui.label("No open PDF.");
                if left_ui.button("Open PDF...").clicked()
                    && let Some(path) = rfd::FileDialog::new().pick_file()
                {
                    self.pages = Some(load_pdf(ctx, &path, None).unwrap());
                }
            } else {
                egui::Frame::new().show(&mut lu, |ui| {
                    if let Some(page) = &self.pages.as_ref().unwrap().get(self.current_slide) {
                        let page_rect =
                            put_page(ui, page, self.second_screen_notes_mode.content_uv());
                        if self.laser_on
                            && let Some(pos) = ui
                                .interact(
                                    page_rect,
                                    egui::Id::new("preview_pointer"),
                                    egui::Sense::all(),
                                )
                                .hover_pos()
                        {
                            ui.painter().circle_filled(
                                pos,
                                6.0,
                                egui::Color32::RED.linear_multiply(0.6),
                            );
                            self.laser_pos = Some((pos - page_rect.min) / page_rect.size());
                        } else {
                            self.laser_pos = None;
                        }
                    }
                });
                egui::Frame::new().show(&mut ru, |ui| {
                    if let Some(page) = &self.pages.as_ref().unwrap().get(self.current_slide + 1) {
                        put_page(ui, page, self.second_screen_notes_mode.content_uv());
                    }
                });
                if self.second_screen_notes_mode != SecondScreenNotesMode::None {
                    egui::Frame::new().show(&mut rd, |ui| {
                        if let Some(page) = &self.pages.as_ref().unwrap().get(self.current_slide) {
                            put_page(ui, page, self.second_screen_notes_mode.notes_uv());
                        }
                    });
                }
            }
            ld.horizontal(|ui| {
                ui.label("Present:");
                if ui
                    .button(if self.present_on { "close" } else { "open" })
                    .clicked()
                {
                    self.present_full_screen = false;
                    self.present_on = !self.present_on
                }
                if ui.button("full screen").clicked() {
                    self.present_full_screen = true;
                }
                if self.present_on {
                    let builder = egui::ViewportBuilder::default()
                        .with_title("Presentation Window")
                        .with_fullscreen(self.present_full_screen);
                    ctx.show_viewport_immediate(
                        egui::ViewportId::from_hash_of("presentation_window"),
                        builder,
                        |ctx, _class| {
                            let ui = egui::Ui::new(
                                ctx.clone(),
                                egui::Id::new("presentation_main"),
                                egui::UiBuilder::default(),
                            );
                            ui.painter()
                                .rect_filled(ui.clip_rect(), 0, egui::Color32::BLACK);
                            if let Some(Some(page)) =
                                &self.pages.as_ref().map(|v| v.get(self.current_slide))
                            {
                                let page_rect =
                                    put_page(&ui, page, self.second_screen_notes_mode.content_uv());
                                if let Some(laser_pos) = self.laser_pos {
                                    let pos = page_rect.min + laser_pos * page_rect.size();
                                    ui.painter().circle_filled(
                                        pos,
                                        6.0,
                                        egui::Color32::RED.linear_multiply(0.6),
                                    );
                                }
                            }
                            if ctx.input(|i| i.viewport().close_requested()) {
                                self.present_on = false;
                            }
                        },
                    );
                }
            });
            ld.horizontal(|ui| {
                ui.label("Second screen notes mode:");
                egui::ComboBox::from_id_salt("second_screen_notes_mode")
                    .selected_text(self.second_screen_notes_mode.to_string())
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut self.second_screen_notes_mode,
                            SecondScreenNotesMode::None,
                            SecondScreenNotesMode::None.to_string(),
                        );
                        ui.selectable_value(
                            &mut self.second_screen_notes_mode,
                            SecondScreenNotesMode::Right,
                            SecondScreenNotesMode::Right.to_string(),
                        );
                        ui.selectable_value(
                            &mut self.second_screen_notes_mode,
                            SecondScreenNotesMode::Bottom,
                            SecondScreenNotesMode::Bottom.to_string(),
                        );
                    });
            });
            ld.horizontal(|ui| {
                ui.label("Laser:");
                if ui
                    .button(if self.laser_on { "turn off" } else { "turn on" })
                    .clicked()
                {
                    self.laser_on = !self.laser_on;
                }
            });
            ld.horizontal(|ui| {
                if ui.button("<").clicked() && self.current_slide > 0 {
                    self.current_slide -= 1;
                }
                if ui.button(">").clicked()
                    && self
                        .pages
                        .as_ref()
                        .is_some_and(|pages| self.current_slide + 1 < pages.len())
                {
                    self.current_slide += 1;
                }
            });
        });
    }
}
