use crate::app::StudioApp;
use crate::model::{sample_trace, TraceSource};
use egui::{
    Align, Align2, Color32, FontId, Layout, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Vec2,
};

struct Margin {
    left: f32,
    right: f32,
    top: f32,
    bottom: f32,
}
impl Margin {
    fn symmetric(x: f32, y: f32) -> Self {
        Self {
            left: x,
            right: x,
            top: y,
            bottom: y,
        }
    }
}
impl From<Margin> for egui::Margin {
    fn from(margin: Margin) -> Self {
        Self {
            left: margin.left as i8,
            right: margin.right as i8,
            top: margin.top as i8,
            bottom: margin.bottom as i8,
        }
    }
}

struct Rounding;
impl Rounding {
    const ZERO: egui::CornerRadius = egui::CornerRadius::ZERO;
    fn same(radius: f32) -> egui::CornerRadius {
        egui::CornerRadius::same(radius as u8)
    }
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub background: Color32,
    pub panel: Color32,
    pub canvas_alt: Color32,
    pub border: Color32,
    pub text: Color32,
    pub secondary: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub bases: [Color32; 4],
    pub success: Color32,
    pub warning: Color32,
    pub danger: Color32,
}

impl Palette {
    pub fn new(dark: bool) -> Self {
        if dark {
            Self {
                background: Color32::from_rgb(22, 25, 29),
                panel: Color32::from_rgb(31, 35, 41),
                canvas_alt: Color32::from_rgb(29, 33, 39),
                border: Color32::from_rgb(56, 62, 70),
                text: Color32::from_rgb(237, 240, 244),
                secondary: Color32::from_rgb(175, 184, 194),
                muted: Color32::from_rgb(122, 134, 146),
                accent: Color32::from_rgb(92, 167, 255),
                accent_soft: Color32::from_rgb(38, 66, 94),
                bases: [
                    Color32::from_rgb(87, 195, 136),
                    Color32::from_rgb(80, 160, 255),
                    Color32::from_rgb(215, 222, 229),
                    Color32::from_rgb(255, 116, 116),
                ],
                success: Color32::from_rgb(96, 195, 140),
                warning: Color32::from_rgb(232, 183, 91),
                danger: Color32::from_rgb(244, 112, 112),
            }
        } else {
            Self {
                background: Color32::from_rgb(246, 248, 251),
                panel: Color32::from_rgb(255, 255, 255),
                canvas_alt: Color32::from_rgb(250, 252, 255),
                border: Color32::from_rgb(225, 230, 237),
                text: Color32::from_rgb(31, 40, 51),
                secondary: Color32::from_rgb(88, 101, 117),
                muted: Color32::from_rgb(140, 151, 164),
                accent: Color32::from_rgb(43, 106, 214),
                accent_soft: Color32::from_rgb(231, 239, 253),
                bases: [
                    Color32::from_rgb(30, 152, 98),
                    Color32::from_rgb(38, 114, 220),
                    Color32::from_rgb(48, 58, 72),
                    Color32::from_rgb(224, 77, 89),
                ],
                success: Color32::from_rgb(31, 145, 91),
                warning: Color32::from_rgb(170, 112, 24),
                danger: Color32::from_rgb(196, 65, 76),
            }
        }
    }
}

pub fn label(text: &str, size: f32, color: Color32) -> RichText {
    RichText::new(text).size(size).color(color)
}

pub fn mono(text: &str, size: f32, color: Color32) -> RichText {
    RichText::new(text).monospace().size(size).color(color)
}

fn subtle_button(
    ui: &mut egui::Ui,
    text: impl Into<RichText>,
    active: bool,
    palette: &Palette,
) -> egui::Response {
    let text = text.into().color(if active {
        palette.accent
    } else {
        palette.secondary
    });
    let button = egui::Button::new(text)
        .wrap_mode(egui::TextWrapMode::Extend)
        .fill(if active {
            palette.accent_soft
        } else {
            palette.canvas_alt
        })
        .stroke(Stroke::new(
            1.0,
            if active {
                palette.accent.gamma_multiply(0.35)
            } else {
                palette.border
            },
        ))
        .corner_radius(Rounding::same(8.0))
        .min_size(Vec2::new(0.0, 32.0));
    ui.add(button)
}

fn toolbar_button(
    ui: &mut egui::Ui,
    text: &str,
    primary: bool,
    tooltip: &str,
    palette: &Palette,
) -> egui::Response {
    let fg = if primary {
        Color32::WHITE
    } else {
        palette.text
    };
    let fill = if primary {
        palette.accent
    } else {
        palette.canvas_alt
    };
    let stroke = if primary {
        Stroke::NONE
    } else {
        Stroke::new(1.0, palette.border)
    };
    ui.add(
        egui::Button::new(label(text, 12.5, fg).strong())
            .wrap_mode(egui::TextWrapMode::Extend)
            .fill(fill)
            .stroke(stroke)
            .corner_radius(Rounding::same(8.0))
            .min_size(Vec2::new(0.0, 32.0)),
    )
    .on_hover_text(tooltip)
}

impl StudioApp {
    pub fn draw(&mut self, ctx: &egui::Context) {
        let palette = Palette::new(self.dark_mode);
        self.draw_command_palette(ctx, &palette);
        self.draw_shortcuts(ctx, &palette);

        let mut recent_anchor: Option<Pos2> = None;

        egui::TopBottomPanel::top("header_toolbar")
            .exact_height(56.0)
            .frame(
                egui::Frame::NONE
                    .fill(palette.panel)
                    .inner_margin(Margin::symmetric(24.0, 0.0)),
            )
            .show(ctx, |ui| {
                let bar_rect = ui.max_rect();
                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(bar_rect), |ui| {
                    ui.horizontal_centered(|ui| {
                        self.draw_brand(ui, &palette);
                        ui.add_space(20.0);
                        let sep_top = bar_rect.center().y - 11.0;
                        let sep_bottom = bar_rect.center().y + 11.0;
                        let sep_x = ui.cursor().left();
                        ui.painter().line_segment(
                            [Pos2::new(sep_x, sep_top), Pos2::new(sep_x, sep_bottom)],
                            Stroke::new(1.0, palette.border),
                        );
                        ui.add_space(16.0);

                        if toolbar_button(
                            ui,
                            "Open File…",
                            true,
                            "Open AB1, SCF, FASTA, FASTQ, or a plain sequence (⌘O)",
                            &palette,
                        )
                        .clicked()
                        {
                            self.show_recent_files = false;
                            self.open_dialog();
                        }
                        let recent_label = if self.recent_files.is_empty() {
                            "Recent ▾".to_owned()
                        } else {
                            format!("Recent ({}) ▾", self.recent_files.len())
                        };
                        let recent_resp = subtle_button(
                            ui,
                            label(
                                &recent_label,
                                12.5,
                                if self.show_recent_files {
                                    palette.accent
                                } else {
                                    palette.text
                                },
                            )
                            .strong(),
                            self.show_recent_files,
                            &palette,
                        )
                        .on_hover_text("Recently opened sequence files — up to 10 (⇧⌘O)");
                        recent_anchor =
                            Some(Pos2::new(recent_resp.rect.left(), bar_rect.bottom() + 4.0));
                        if recent_resp.clicked() {
                            self.show_recent_files = !self.show_recent_files;
                        }
                        if toolbar_button(
                            ui,
                            "Export…",
                            false,
                            "Export sequence, base calls, or a trace image (⌘E)",
                            &palette,
                        )
                        .clicked()
                        {
                            self.export_dialog();
                        }

                        ui.add_space(6.0);
                        if toolbar_button(
                            ui,
                            "Reverse Complement",
                            false,
                            "Reverse and complement the sequence (⌘R)",
                            &palette,
                        )
                        .clicked()
                        {
                            self.reverse_complement();
                        }
                        if toolbar_button(
                            ui,
                            "Trim Q20",
                            false,
                            "Focus high-quality region at Q20 or above",
                            &palette,
                        )
                        .clicked()
                        {
                            self.trim_to_quality();
                        }
                        ui.add_space(4.0);
                        if subtle_button(
                            ui,
                            label(
                                if self.multi_line_view {
                                    "≡ Multi-Line"
                                } else {
                                    "━ Single-Line"
                                },
                                12.5,
                                if self.multi_line_view {
                                    palette.accent
                                } else {
                                    palette.secondary
                                },
                            )
                            .strong(),
                            self.multi_line_view,
                            &palette,
                        )
                        .on_hover_text(
                            "Switch between wrapped vertical-scrolling lines and a single horizontal strip (⌘M)",
                        )
                        .clicked()
                        {
                            self.toggle_multi_line();
                        }

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if subtle_button(
                                ui,
                                label(
                                    if self.dark_mode {
                                        "Light Mode"
                                    } else {
                                        "Dark Mode"
                                    },
                                    12.5,
                                    palette.secondary,
                                ),
                                false,
                                &palette,
                            )
                            .on_hover_text("Switch workspace appearance")
                            .clicked()
                            {
                                self.dark_mode = !self.dark_mode;
                            }
                            ui.add_space(6.0);
                            if subtle_button(
                                ui,
                                label("Shortcuts", 12.5, palette.secondary),
                                self.show_shortcuts,
                                &palette,
                            )
                            .on_hover_text("Keyboard shortcuts")
                            .clicked()
                            {
                                self.show_shortcuts = !self.show_shortcuts;
                            }
                            ui.add_space(6.0);
                            let demo_active = self.document.source == TraceSource::Sample;
                            if subtle_button(
                                ui,
                                label("Demo Read", 12.5, palette.secondary),
                                demo_active,
                                &palette,
                            )
                            .on_hover_text("Load the synthetic practice chromatogram")
                            .clicked()
                            {
                                self.load_demo();
                            }
                        });
                    });
                });
                let full = ctx.screen_rect();
                let sep_y = bar_rect.bottom() - 0.5;
                ui.painter().line_segment(
                    [
                        Pos2::new(full.left(), sep_y),
                        Pos2::new(full.right(), sep_y),
                    ],
                    Stroke::new(1.0, palette.border),
                );
            });

        self.draw_recent_files_popup(
            ctx,
            recent_anchor.unwrap_or(Pos2::new(220.0, 60.0)),
            &palette,
        );

        egui::TopBottomPanel::top("project_summary")
            .exact_height(86.0)
            .frame(
                egui::Frame::NONE
                    .fill(palette.canvas_alt)
                    .inner_margin(Margin::symmetric(24.0, 11.0)),
            )
            .show(ctx, |ui| {
                let row_rect = ui.max_rect();
                let card_w = 184.0;
                let card_gap = 10.0;
                let cards_total_w = card_w * 3.0 + card_gap * 2.0;
                let right_start = (row_rect.right() - cards_total_w).max(row_rect.left() + 300.0);
                let left_rect = Rect::from_min_max(
                    row_rect.min,
                    Pos2::new(
                        (right_start - 20.0).max(row_rect.left() + 180.0),
                        row_rect.bottom(),
                    ),
                );

                // Document title, badge, and metadata on the left using explicit non-wrapping painter layout
                let title_font = FontId::proportional(20.0);
                let title_galley = ui.painter().layout_no_wrap(
                    self.document.name.clone(),
                    title_font.clone(),
                    palette.text,
                );
                let title_pos = Pos2::new(left_rect.left(), left_rect.top() + 5.0);
                ui.painter()
                    .galley(title_pos, title_galley.clone(), palette.text);

                let (badge_text, badge_color) = match self.document.source {
                    TraceSource::Sample => ("SYNTHETIC DEMO", palette.warning),
                    TraceSource::Embedded => ("TRACE FILE", palette.success),
                    TraceSource::Estimated => ("SEQUENCE ONLY", palette.secondary),
                };
                let badge_x =
                    (title_pos.x + title_galley.size().x + 12.0).min(left_rect.right() - 110.0);
                paint_badge(
                    ui.painter(),
                    Pos2::new(badge_x, title_pos.y + title_galley.size().y * 0.5),
                    badge_text,
                    badge_color,
                );

                let mut meta = format!(
                    "{}  ·  {} bases  ·  Single-end read",
                    self.document.format,
                    format_number(self.document.len())
                );
                if !self.document.edited.is_empty() {
                    meta.push_str(&format!("  ·  {} edited", self.document.edited.len()));
                }
                ui.painter().text(
                    Pos2::new(left_rect.left(), left_rect.bottom() - 7.0),
                    Align2::LEFT_BOTTOM,
                    meta,
                    FontId::proportional(12.0),
                    palette.secondary,
                );

                // Three crisp fixed-geometry metric cards on the right (never wraps vertically)
                let mean_q_val = self
                    .document
                    .mean_quality()
                    .map(|q| format!("Q{q:.1}"))
                    .unwrap_or_else(|| "—".to_owned());
                let mean_q_sub = if self.document.qualities.is_empty() {
                    "Not scored"
                } else {
                    "Mean Phred"
                };
                let hq_val = self
                    .document
                    .high_quality_fraction()
                    .map(|f| format!("{:.0}%", f * 100.0))
                    .unwrap_or_else(|| "—".to_owned());
                let signal_ok = !self.document.traces[0].is_empty();

                let metrics = [
                    (
                        "PEAK SIGNAL",
                        if signal_ok {
                            if self.auto_y_scale {
                                "Auto Y".to_owned()
                            } else {
                                format!("{:.1}× Y", self.y_scale)
                            }
                        } else {
                            "—".to_owned()
                        },
                        if self.auto_y_scale {
                            "Adaptive scale"
                        } else {
                            "Uniform scale"
                        },
                        signal_ok,
                    ),
                    (
                        "HQ BASES",
                        hq_val,
                        "Q20 or above",
                        self.document.high_quality_fraction().is_some(),
                    ),
                    (
                        "READ QUALITY",
                        mean_q_val,
                        mean_q_sub,
                        self.document.mean_quality().is_some(),
                    ),
                ];

                for (idx, (title, value, subtitle, ok)) in metrics.iter().enumerate() {
                    let x = right_start + idx as f32 * (card_w + card_gap);
                    let card_rect = Rect::from_min_size(
                        Pos2::new(x, row_rect.top()),
                        Vec2::new(card_w, row_rect.height()),
                    );
                    draw_metric_card(
                        ui.painter(),
                        card_rect,
                        title,
                        value,
                        subtitle,
                        *ok,
                        &palette,
                    );
                }

                let full = ctx.screen_rect();
                let bottom_y = row_rect.bottom() + 11.5;
                ui.painter().line_segment(
                    [
                        Pos2::new(full.left(), bottom_y),
                        Pos2::new(full.right(), bottom_y),
                    ],
                    Stroke::new(1.0, palette.border),
                );
            });

        egui::TopBottomPanel::bottom("status")
            .exact_height(34.0)
            .frame(
                egui::Frame::NONE
                    .fill(palette.panel)
                    .inner_margin(Margin::symmetric(24.0, 0.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.painter().circle_filled(
                        ui.cursor().left_center() + Vec2::new(3.0, 0.0),
                        3.0,
                        if self.document.source == TraceSource::Estimated {
                            palette.warning
                        } else {
                            palette.success
                        },
                    );
                    ui.add_space(9.0);
                    ui.label(label(&self.status, 11.5, palette.secondary));
                    if let Some(error) = &self.error_message {
                        ui.add_space(12.0);
                        ui.label(label(error, 11.5, palette.danger));
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(label(
                            "AB1  ·  SCF  ·  FASTA  ·  FASTQ",
                            10.5,
                            palette.muted,
                        ));
                    });
                });
                ui.painter().line_segment(
                    [ui.max_rect().left_top(), ui.max_rect().right_top()],
                    Stroke::new(1.0, palette.border),
                );
            });

        egui::SidePanel::right("inspector")
            .resizable(false)
            .exact_width(274.0)
            .frame(
                egui::Frame::NONE
                    .fill(palette.panel)
                    .inner_margin(Margin::symmetric(20.0, 18.0)),
            )
            .show(ctx, |ui| {
                self.draw_inspector(ui, &palette);
            });

        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(palette.background)
                    .inner_margin(Margin {
                        left: 24.0,
                        right: 24.0,
                        top: 18.0,
                        bottom: 16.0,
                    }),
            )
            .show(ctx, |ui| {
                self.draw_workspace(ui, &palette);
            });
    }

    fn draw_brand(&self, ui: &mut egui::Ui, palette: &Palette) {
        let icon_size = Vec2::new(34.0, 34.0);
        let (rect, _) = ui.allocate_exact_size(icon_size, Sense::hover());
        if let Some(texture) = &self.brand_icon {
            let mut mesh = egui::epaint::Mesh::with_texture(texture.id());
            mesh.add_rect_with_uv(
                rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
            ui.painter().add(egui::Shape::mesh(mesh));
        } else {
            ui.painter()
                .rect_filled(rect, Rounding::same(8.0), palette.accent);
        }
        ui.add_space(7.0);
        let title_font = FontId::proportional(15.5);
        let sub_font = FontId::proportional(8.5);
        let title_galley =
            ui.painter()
                .layout_no_wrap("SeqFu Trace View".to_owned(), title_font, palette.text);
        let sub_galley = ui.painter().layout_no_wrap(
            "CHROMATOGRAM WORKSPACE".to_owned(),
            sub_font,
            palette.muted,
        );
        let text_w = title_galley.size().x.max(sub_galley.size().x);
        let (text_rect, _) = ui.allocate_exact_size(Vec2::new(text_w + 4.0, 32.0), Sense::hover());
        ui.painter().galley(
            Pos2::new(text_rect.left(), text_rect.top() + 1.0),
            title_galley,
            palette.text,
        );
        ui.painter().galley(
            Pos2::new(
                text_rect.left(),
                text_rect.bottom() - sub_galley.size().y - 1.0,
            ),
            sub_galley,
            palette.muted,
        );
    }

    fn draw_workspace(&mut self, ui: &mut egui::Ui, palette: &Palette) {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(label("Chromatogram", 17.0, palette.text).strong());
                ui.label(label(
                    if self.multi_line_view {
                        "Multi-line view · scroll vertically through wrapped rows · drag across peaks or lines to select"
                    } else {
                        "Single-line view · drag across peaks or letters to select · Option-drag to pan"
                    },
                    11.5,
                    palette.secondary,
                ));
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new(if self.auto_y_scale {
                                "Auto Y"
                            } else {
                                "Uniform Y"
                            })
                            .size(11.0)
                            .color(if self.auto_y_scale {
                                palette.accent
                            } else {
                                palette.secondary
                            }),
                        )
                        .wrap_mode(egui::TextWrapMode::Extend)
                        .fill(if self.auto_y_scale {
                            palette.accent_soft
                        } else {
                            palette.canvas_alt
                        })
                        .stroke(Stroke::new(
                            1.0,
                            if self.auto_y_scale {
                                palette.accent.gamma_multiply(0.35)
                            } else {
                                palette.border
                            },
                        ))
                        .corner_radius(Rounding::same(12.0))
                        .min_size(Vec2::new(72.0, 26.0)),
                    )
                    .on_hover_text(
                        "Auto Y adapts vertical peak height per visible window/row so strong spikes or dye blobs never flatten weaker bases",
                    )
                    .clicked()
                {
                    self.auto_y_scale = !self.auto_y_scale;
                }
                ui.add_space(4.0);
                let fill_active = self.show_peak_fills;
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new(if fill_active {
                                "Shaded Peaks"
                            } else {
                                "Lines Only"
                            })
                            .size(11.0)
                            .color(if fill_active {
                                palette.accent
                            } else {
                                palette.secondary
                            }),
                        )
                        .wrap_mode(egui::TextWrapMode::Extend)
                        .fill(if fill_active {
                            palette.accent_soft
                        } else {
                            palette.canvas_alt
                        })
                        .stroke(Stroke::new(
                            1.0,
                            if fill_active {
                                palette.accent.gamma_multiply(0.35)
                            } else {
                                palette.border
                            },
                        ))
                        .corner_radius(Rounding::same(12.0))
                        .min_size(Vec2::new(86.0, 26.0)),
                    )
                    .on_hover_text("Toggle soft translucent shading under chromatogram curves")
                    .clicked()
                {
                    self.show_peak_fills = !self.show_peak_fills;
                }
                ui.add_space(6.0);
                for (index, name) in ["T", "G", "C", "A"].iter().enumerate() {
                    let ch = 3 - index;
                    let text = RichText::new(format!(
                        "● {} {}",
                        name,
                        if self.visible_channels[ch] {
                            "On"
                        } else {
                            "Off"
                        }
                    ))
                    .size(11.0)
                    .color(if self.visible_channels[ch] {
                        palette.bases[ch]
                    } else {
                        palette.muted
                    });
                    if ui
                        .add(
                            egui::Button::new(text)
                                .wrap_mode(egui::TextWrapMode::Extend)
                                .fill(if self.visible_channels[ch] {
                                    palette.bases[ch].gamma_multiply(0.10)
                                } else {
                                    palette.canvas_alt
                                })
                                .stroke(Stroke::new(
                                    1.0,
                                    if self.visible_channels[ch] {
                                        palette.bases[ch].gamma_multiply(0.35)
                                    } else {
                                        palette.border
                                    },
                                ))
                                .corner_radius(Rounding::same(12.0))
                                .min_size(Vec2::new(62.0, 26.0)),
                        )
                        .on_hover_text("Show or hide this dye channel")
                        .clicked()
                    {
                        self.visible_channels[ch] = !self.visible_channels[ch];
                    }
                    ui.add_space(4.0);
                }
                ui.add_space(6.0);
                // Segmented Single-Line / Multi-Line switch
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new("Multi-Line")
                                .size(11.0)
                                .color(if self.multi_line_view {
                                    Color32::WHITE
                                } else {
                                    palette.secondary
                                }),
                        )
                        .wrap_mode(egui::TextWrapMode::Extend)
                        .fill(if self.multi_line_view {
                            palette.accent
                        } else {
                            palette.canvas_alt
                        })
                        .stroke(Stroke::new(
                            1.0,
                            if self.multi_line_view {
                                palette.accent
                            } else {
                                palette.border
                            },
                        ))
                        .corner_radius(Rounding::same(12.0))
                        .min_size(Vec2::new(76.0, 26.0)),
                    )
                    .on_hover_text("Wrap sequence into custom-height rows with vertical scrolling (⌘M)")
                    .clicked()
                    && !self.multi_line_view
                {
                    self.toggle_multi_line();
                }
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new("Single-Line")
                                .size(11.0)
                                .color(if !self.multi_line_view {
                                    Color32::WHITE
                                } else {
                                    palette.secondary
                                }),
                        )
                        .wrap_mode(egui::TextWrapMode::Extend)
                        .fill(if !self.multi_line_view {
                            palette.accent
                        } else {
                            palette.canvas_alt
                        })
                        .stroke(Stroke::new(
                            1.0,
                            if !self.multi_line_view {
                                palette.accent
                            } else {
                                palette.border
                            },
                        ))
                        .corner_radius(Rounding::same(12.0))
                        .min_size(Vec2::new(78.0, 26.0)),
                    )
                    .on_hover_text("Full-height horizontal chromatogram strip (⌘M)")
                    .clicked()
                    && self.multi_line_view
                {
                    self.toggle_multi_line();
                }
            });
        });
        ui.add_space(10.0);

        let search_height = 40.0;
        let (search_rect, _) = ui.allocate_exact_size(
            Vec2::new(ui.available_width(), search_height),
            Sense::hover(),
        );
        ui.painter()
            .rect_filled(search_rect, Rounding::same(9.0), palette.panel);
        ui.painter().rect_stroke(
            search_rect,
            Rounding::same(9.0),
            Stroke::new(1.0, palette.border),
            StrokeKind::Inside,
        );
        ui.scope_builder(
            egui::UiBuilder::new().max_rect(search_rect.shrink2(Vec2::new(12.0, 4.0))),
            |ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(mono("⌕", 19.0, palette.muted));
                    ui.add_space(6.0);
                    let response = ui.add(
                        egui::TextEdit::singleline(&mut self.search_query)
                            .id_source("sequence_search")
                            .hint_text(label(
                                "Find motif or subsequence (e.g. ATG)…",
                                12.5,
                                palette.muted,
                            ))
                            .desired_width((ui.available_width() - 340.0).max(160.0))
                            .frame(false),
                    );
                    self.search_id = Some(response.id);
                    if response.changed() {
                        self.update_search();
                    }
                    if !self.search_query.is_empty()
                        && ui
                            .small_button(label("Clear", 11.0, palette.secondary))
                            .clicked()
                    {
                        self.search_query.clear();
                        self.update_search();
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if !self.search_query.is_empty()
                            && ui
                                .small_button(label("Next  ↵", 11.5, palette.accent))
                                .clicked()
                        {
                            self.search_next();
                        }
                        if !self.search_matches.is_empty() {
                            ui.label(label(
                                &format!(
                                    "{} / {}",
                                    self.active_match.map(|i| i + 1).unwrap_or(0),
                                    self.search_matches.len()
                                ),
                                11.0,
                                palette.secondary,
                            ));
                        } else if !self.search_query.is_empty() {
                            ui.label(label("No match", 11.0, palette.muted));
                        }
                        if ui
                            .small_button(label("⌘ K", 11.0, palette.secondary))
                            .on_hover_text("Command palette")
                            .clicked()
                        {
                            self.command_open = true;
                        }
                        if !self.multi_line_view {
                            if ui
                                .small_button(label("Fit", 11.0, palette.secondary))
                                .on_hover_text("Fit the entire read")
                                .clicked()
                            {
                                self.fit_view();
                            }
                            if ui
                                .small_button(label("60 bp", 11.0, palette.secondary))
                                .on_hover_text("Detail zoom (~60 bases)")
                                .clicked()
                            {
                                self.set_zoom(60.0);
                            }
                            if ui
                                .small_button(label("−", 15.0, palette.secondary))
                                .on_hover_text("Zoom out")
                                .clicked()
                            {
                                self.set_zoom(self.bases_per_view * 1.35);
                            }
                            if ui
                                .small_button(label("+", 15.0, palette.secondary))
                                .on_hover_text("Zoom in")
                                .clicked()
                            {
                                self.set_zoom(self.bases_per_view / 1.35);
                            }
                        } else {
                            for (preset_label, preset_h) in
                                [("Tall", 205.0_f32), ("Medium", 148.0), ("Compact", 108.0)]
                            {
                                let active = (self.line_height - preset_h).abs() < 6.0;
                                if ui
                                    .small_button(label(
                                        preset_label,
                                        11.0,
                                        if active {
                                            palette.accent
                                        } else {
                                            palette.secondary
                                        },
                                    ))
                                    .on_hover_text(format!("Set row height to {preset_h:.0} px"))
                                    .clicked()
                                {
                                    self.set_line_height(preset_h);
                                }
                            }
                        }
                    });
                });
            },
        );
        ui.add_space(10.0);

        if self.multi_line_view {
            self.draw_multiline_workspace(ui, palette);
        } else {
            self.draw_singleline_workspace(ui, palette);
        }
    }

    fn draw_multiline_workspace(&mut self, ui: &mut egui::Ui, palette: &Palette) {
        let footer_reserve = 34.0;
        let scroll_height = (ui.available_height() - footer_reserve).max(180.0);
        let total_lines = self.line_count();
        let per_line = self.bases_per_line.max(1);
        let row_height = self.line_height.clamp(92.0, 280.0);
        let row_gap = 10.0;
        let scroll_target_line = if self.scroll_to_selected {
            self.scroll_to_selected = false;
            self.selected.map(|s| s / per_line)
        } else {
            None
        };

        let pointer_down = ui.ctx().input(|i| i.pointer.primary_down());
        if !pointer_down {
            self.multiline_dragging = false;
        }
        let hover_global = ui.ctx().input(|i| i.pointer.hover_pos());
        self.hovered_base = None;

        let scroll_frame_rect = Rect::from_min_size(
            ui.cursor().min,
            Vec2::new(ui.available_width(), scroll_height),
        );

        ui.allocate_ui_with_layout(
            Vec2::new(ui.available_width(), scroll_height),
            Layout::top_down(Align::Min),
            |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("multiline_chromatogram_scroll")
                    .max_height(scroll_height)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let content_w = (ui.available_width() - 10.0).max(240.0);
                        for line_idx in 0..total_lines {
                            let line_range = self.line_range(line_idx);
                            if line_range.is_empty() {
                                continue;
                            }
                            let (row_rect, row_resp) = ui.allocate_exact_size(
                                Vec2::new(content_w, row_height),
                                Sense::click_and_drag(),
                            );
                            if scroll_target_line == Some(line_idx) {
                                row_resp.scroll_to_me(Some(egui::Align::Center));
                            }

                            if ui.is_rect_visible(row_rect) {
                                self.draw_multiline_row(
                                    ui,
                                    row_rect,
                                    &row_resp,
                                    line_idx,
                                    line_range,
                                    per_line,
                                    hover_global,
                                    palette,
                                );
                            }
                            if line_idx + 1 < total_lines {
                                ui.add_space(row_gap);
                            }
                        }
                    });
            },
        );
        self.last_plot_rect = Some(scroll_frame_rect);

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let sel_summary = if let Some(sel) = self.selection_range() {
                let len = sel.end - sel.start;
                if len > 1 {
                    format!(
                        "SELECTED {}–{} ({} BP)   ·   ",
                        format_number(sel.start + 1),
                        format_number(sel.end),
                        len
                    )
                } else {
                    format!("CURSOR AT {}   ·   ", format_number(sel.start + 1))
                }
            } else {
                String::new()
            };
            if !sel_summary.is_empty() {
                ui.label(label(&sel_summary, 10.0, palette.accent).strong());
            }
            ui.label(label(
                &format!(
                    "{} LINES  ·  {} BASES TOTAL",
                    total_lines,
                    format_number(self.document.len())
                ),
                10.0,
                palette.muted,
            ));

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let mut bpl = self.bases_per_line as f32;
                ui.label(mono(
                    &format!("{} bp", self.bases_per_line),
                    10.5,
                    palette.secondary,
                ));
                if ui
                    .add(
                        egui::Slider::new(&mut bpl, 24.0..=120.0)
                            .show_value(false)
                            .trailing_fill(true),
                    )
                    .on_hover_text("Bases shown on each horizontal row")
                    .changed()
                {
                    self.set_bases_per_line(bpl.round() as usize);
                }
                ui.label(label("BASES / LINE", 10.0, palette.muted));

                ui.add_space(12.0);

                ui.label(mono(
                    &format!("{:.0} px", self.line_height),
                    10.5,
                    palette.secondary,
                ));
                let mut lh = self.line_height;
                if ui
                    .add(
                        egui::Slider::new(&mut lh, 96.0..=260.0)
                            .show_value(false)
                            .trailing_fill(true),
                    )
                    .on_hover_text(
                        "Customise peak row height (vertical scroll adjusts automatically)",
                    )
                    .changed()
                {
                    self.set_line_height(lh);
                }
                ui.label(label("LINE HEIGHT", 10.0, palette.muted));

                ui.add_space(12.0);

                if (self.y_scale - 1.0).abs() > 0.03
                    && ui
                        .small_button(label("1×", 10.0, palette.accent))
                        .on_hover_text("Reset vertical peak gain to 1.0×")
                        .clicked()
                {
                    self.set_y_scale(1.0);
                }
                ui.label(mono(
                    &format!("{:.1}×", self.y_scale),
                    10.5,
                    palette.secondary,
                ));
                let mut ys = self.y_scale;
                if ui
                    .add(
                        egui::Slider::new(&mut ys, 0.35..=8.0)
                            .logarithmic(true)
                            .show_value(false)
                            .trailing_fill(true),
                    )
                    .on_hover_text("Vertical peak amplitude gain (boost low baseline peaks or tame tall spikes)")
                    .changed()
                {
                    self.set_y_scale(ys);
                }
                ui.label(label("Y GAIN", 10.0, palette.muted));
            });
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_multiline_row(
        &mut self,
        ui: &mut egui::Ui,
        row_rect: Rect,
        response: &egui::Response,
        line_idx: usize,
        line_range: std::ops::Range<usize>,
        per_line: usize,
        hover_global: Option<Pos2>,
        palette: &Palette,
    ) {
        let gutter_w = 58.0;
        let card_rect = row_rect;
        let inner_x = card_rect.left() + gutter_w + 10.0;
        let inner_w = (card_rect.width() - gutter_w - 22.0).max(60.0);

        let quality_h = (card_rect.height() * 0.17).clamp(16.0, 30.0);
        let seq_h = if card_rect.height() < 118.0 {
            36.0
        } else {
            44.0
        };
        let trace_h = (card_rect.height() - quality_h - seq_h).max(38.0);

        let quality_rect =
            Rect::from_min_size(card_rect.min, Vec2::new(card_rect.width(), quality_h));
        let trace_rect = Rect::from_min_size(
            Pos2::new(card_rect.left(), quality_rect.bottom()),
            Vec2::new(card_rect.width(), trace_h),
        );
        let sequence_rect = Rect::from_min_size(
            Pos2::new(card_rect.left(), trace_rect.bottom()),
            Vec2::new(card_rect.width(), seq_h),
        );
        let track_rect = Rect::from_min_size(
            Pos2::new(inner_x, card_rect.top()),
            Vec2::new(inner_w, card_rect.height()),
        );

        let view_start = line_range.start as f32;
        let bases_span = per_line as f32;

        // Hit-test pointer for hover and cross-row drag selection
        let base_from_x = |x: f32| -> usize {
            let frac =
                ((x - track_rect.left()) / track_rect.width().max(1.0)).clamp(0.0, 0.999_999);
            let idx = (view_start + frac * bases_span).floor() as usize;
            idx.clamp(line_range.start, line_range.end.saturating_sub(1))
        };

        if let Some(pos) = hover_global {
            if card_rect.contains(pos) && pos.x >= track_rect.left() - 6.0 {
                self.hovered_base = Some(base_from_x(pos.x));
                let in_seq = sequence_rect.contains(pos);
                ui.ctx().set_cursor_icon(if in_seq {
                    egui::CursorIcon::Text
                } else {
                    egui::CursorIcon::Crosshair
                });
            }
        }

        let shift_down = ui.ctx().input(|i| i.modifiers.shift);
        if response.drag_started_by(egui::PointerButton::Primary) {
            if let Some(pos) = response.interact_pointer_pos() {
                self.multiline_dragging = true;
                let base = base_from_x(pos.x);
                if shift_down {
                    self.extend_selection_to(base, false);
                } else {
                    self.select_base(base, false);
                }
            }
        }
        if self.multiline_dragging {
            if let Some(pos) = ui.ctx().input(|i| i.pointer.interact_pos()) {
                if row_rect.top() <= pos.y && pos.y <= row_rect.bottom() + 10.0 {
                    let base = base_from_x(pos.x);
                    self.extend_selection_to(base, false);
                }
            }
        }
        if response.clicked() {
            if let Some(pos) = response.interact_pointer_pos() {
                let base = base_from_x(pos.x);
                if shift_down {
                    self.extend_selection_to(base, false);
                } else {
                    self.select_base(base, false);
                }
            }
        }
        if response.double_clicked() {
            if let Some(pos) = response.interact_pointer_pos() {
                let base = base_from_x(pos.x);
                let codon_start = (base / 3) * 3;
                self.select_range(codon_start, 3, false);
                self.status = format!(
                    "Selected codon {}–{} ({})",
                    codon_start + 1,
                    (codon_start + 3).min(self.document.len()),
                    self.document
                        .slice_string(codon_start..(codon_start + 3).min(self.document.len()))
                );
            }
        }

        let has_sel_in_row = self
            .selection_range()
            .is_some_and(|sel| sel.start < line_range.end && sel.end > line_range.start);

        // Card background + sequence strip + left index gutter
        ui.painter()
            .rect_filled(card_rect, Rounding::same(10.0), palette.panel);
        ui.painter().rect_filled(
            Rect::from_min_size(
                Pos2::new(card_rect.left() + 1.0, sequence_rect.top()),
                Vec2::new(card_rect.width() - 2.0, sequence_rect.height() - 1.0),
            ),
            Rounding::same(9.0),
            palette.canvas_alt,
        );
        let gutter_rect =
            Rect::from_min_size(card_rect.min, Vec2::new(gutter_w, card_rect.height()));
        ui.painter().rect_filled(
            gutter_rect,
            Rounding::same(10.0),
            palette
                .canvas_alt
                .gamma_multiply(if self.dark_mode { 0.85 } else { 0.97 }),
        );
        ui.painter().line_segment(
            [
                Pos2::new(gutter_rect.right(), card_rect.top() + 1.0),
                Pos2::new(gutter_rect.right(), card_rect.bottom() - 1.0),
            ],
            Stroke::new(1.0, palette.border),
        );
        ui.painter().line_segment(
            [
                Pos2::new(gutter_rect.right(), quality_rect.bottom()),
                Pos2::new(card_rect.right(), quality_rect.bottom()),
            ],
            Stroke::new(1.0, palette.border.gamma_multiply(0.65)),
        );
        ui.painter().line_segment(
            [
                Pos2::new(gutter_rect.right(), trace_rect.bottom()),
                Pos2::new(card_rect.right(), trace_rect.bottom()),
            ],
            Stroke::new(1.0, palette.border),
        );

        // Left gutter row metadata (Line #, Start..End base coordinates)
        ui.painter().text(
            Pos2::new(gutter_rect.center().x, card_rect.top() + 13.0),
            Align2::CENTER_CENTER,
            format!("L{}", line_idx + 1),
            FontId::proportional(9.5),
            if has_sel_in_row {
                palette.accent
            } else {
                palette.muted
            },
        );
        ui.painter().text(
            Pos2::new(gutter_rect.center().x, trace_rect.center().y - 5.0),
            Align2::CENTER_CENTER,
            format_number(line_range.start + 1),
            FontId::monospace(10.5),
            palette.text,
        );
        ui.painter().text(
            Pos2::new(gutter_rect.center().x, trace_rect.center().y + 8.0),
            Align2::CENTER_CENTER,
            format!("–{}", format_number(line_range.end)),
            FontId::monospace(9.5),
            palette.muted,
        );

        // Shared span rendering across Quality -> Smooth Spline Peaks -> Base Letters
        self.draw_selection_backdrop_span(
            ui,
            track_rect,
            quality_rect,
            trace_rect,
            sequence_rect,
            view_start,
            bases_span,
            line_range.clone(),
            palette,
        );
        self.draw_quality_span(
            ui,
            Rect::from_min_size(
                Pos2::new(inner_x, quality_rect.top() + 3.0),
                Vec2::new(inner_w, (quality_rect.height() - 5.0).max(8.0)),
            ),
            view_start,
            bases_span,
            line_range.clone(),
            false,
            palette,
        );
        self.draw_traces_span(
            ui,
            Rect::from_min_size(
                Pos2::new(inner_x, trace_rect.top() + 4.0),
                Vec2::new(inner_w, (trace_rect.height() - 7.0).max(20.0)),
            ),
            view_start,
            bases_span,
            line_range.clone(),
            false,
            palette,
        );
        self.draw_sequence_span(
            ui,
            Rect::from_min_size(
                Pos2::new(inner_x, sequence_rect.top() + 3.0),
                Vec2::new(inner_w, (sequence_rect.height() - 5.0).max(22.0)),
            ),
            view_start,
            bases_span,
            line_range,
            false,
            palette,
        );

        ui.painter().rect_stroke(
            card_rect,
            Rounding::same(10.0),
            Stroke::new(
                if has_sel_in_row { 1.25 } else { 1.0 },
                if has_sel_in_row {
                    palette.accent.gamma_multiply(0.55)
                } else {
                    palette.border
                },
            ),
            StrokeKind::Inside,
        );
    }

    fn draw_singleline_workspace(&mut self, ui: &mut egui::Ui, palette: &Palette) {
        let width = ui.available_width();
        let quality_height = 54.0;
        let sequence_height = 84.0;
        let overview_height = 30.0;
        let trace_height = (ui.available_height()
            - (quality_height + sequence_height + overview_height + 48.0))
            .clamp(250.0, 440.0);
        let card_height = quality_height + trace_height + sequence_height;

        let (view_rect, response) =
            ui.allocate_exact_size(Vec2::new(width, card_height), Sense::click_and_drag());
        let plot_rect = Rect::from_min_size(view_rect.min, Vec2::new(width - 42.0, card_height));
        let inner_x = plot_rect.left() + 16.0;
        let inner_w = (plot_rect.width() - 32.0).max(40.0);

        let quality_rect =
            Rect::from_min_size(plot_rect.min, Vec2::new(plot_rect.width(), quality_height));
        let trace_rect = Rect::from_min_size(
            Pos2::new(plot_rect.left(), quality_rect.bottom()),
            Vec2::new(plot_rect.width(), trace_height),
        );
        let sequence_rect = Rect::from_min_size(
            Pos2::new(plot_rect.left(), trace_rect.bottom()),
            Vec2::new(plot_rect.width(), sequence_height),
        );
        let track_x_rect = Rect::from_min_size(
            Pos2::new(inner_x, plot_rect.top()),
            Vec2::new(inner_w, plot_rect.height()),
        );

        self.handle_plot_input(ui, &response, track_x_rect, sequence_rect);

        ui.painter()
            .rect_filled(plot_rect, Rounding::same(11.0), palette.panel);
        ui.painter().rect_filled(
            Rect::from_min_size(
                Pos2::new(plot_rect.left() + 1.0, sequence_rect.top()),
                Vec2::new(plot_rect.width() - 2.0, sequence_rect.height() - 1.0),
            ),
            Rounding::same(10.0),
            palette.canvas_alt,
        );
        ui.painter().line_segment(
            [
                Pos2::new(plot_rect.left(), quality_rect.bottom()),
                Pos2::new(plot_rect.right(), quality_rect.bottom()),
            ],
            Stroke::new(1.0, palette.border.gamma_multiply(0.8)),
        );
        ui.painter().line_segment(
            [
                Pos2::new(plot_rect.left(), trace_rect.bottom()),
                Pos2::new(plot_rect.right(), trace_rect.bottom()),
            ],
            Stroke::new(1.0, palette.border),
        );

        let range = self.visible_range();
        self.draw_selection_backdrop_span(
            ui,
            track_x_rect,
            quality_rect,
            trace_rect,
            sequence_rect,
            self.view_start,
            self.bases_per_view,
            range.clone(),
            palette,
        );

        self.draw_quality_span(
            ui,
            Rect::from_min_size(
                Pos2::new(inner_x, quality_rect.top() + 5.0),
                Vec2::new(inner_w, quality_rect.height() - 9.0),
            ),
            self.view_start,
            self.bases_per_view,
            range.clone(),
            true,
            palette,
        );
        self.draw_traces_span(
            ui,
            Rect::from_min_size(
                Pos2::new(inner_x, trace_rect.top() + 8.0),
                Vec2::new(inner_w, trace_rect.height() - 14.0),
            ),
            self.view_start,
            self.bases_per_view,
            range.clone(),
            true,
            palette,
        );
        self.draw_sequence_span(
            ui,
            Rect::from_min_size(
                Pos2::new(inner_x, sequence_rect.top() + 6.0),
                Vec2::new(inner_w, sequence_rect.height() - 10.0),
            ),
            self.view_start,
            self.bases_per_view,
            range.clone(),
            true,
            palette,
        );

        ui.painter().rect_stroke(
            plot_rect,
            Rounding::same(11.0),
            Stroke::new(1.0, palette.border),
            StrokeKind::Inside,
        );

        for (rect, text) in [
            (quality_rect, "Q40"),
            (quality_rect, "Q20"),
            (trace_rect, "100"),
            (trace_rect, "50"),
            (trace_rect, "0"),
        ] {
            let y = match text {
                "Q40" => rect.top() + 18.0,
                "Q20" => rect.bottom() - 13.0,
                "100" => rect.top() + 20.0,
                "50" => rect.center().y,
                _ => rect.bottom() - 16.0,
            };
            ui.painter().text(
                Pos2::new(rect.right() + 8.0, y),
                Align2::LEFT_CENTER,
                text,
                FontId::monospace(9.5),
                palette.muted,
            );
        }

        ui.add_space(8.0);
        self.draw_navigator_bar(ui, plot_rect.width(), overview_height, palette);
        ui.add_space(6.0);

        ui.horizontal(|ui| {
            let sel_summary = if let Some(sel) = self.selection_range() {
                let len = sel.end - sel.start;
                if len > 1 {
                    format!(
                        "SELECTED {}–{} ({} BP)   ·   ",
                        format_number(sel.start + 1),
                        format_number(sel.end),
                        len
                    )
                } else {
                    format!("CURSOR AT {}   ·   ", format_number(sel.start + 1))
                }
            } else {
                String::new()
            };
            if !sel_summary.is_empty() {
                ui.label(label(&sel_summary, 10.0, palette.accent).strong());
            }
            ui.label(label(
                &format!(
                    "VIEWING {}–{} OF {} BASES",
                    format_number(range.start + 1),
                    format_number(range.end),
                    format_number(self.document.len())
                ),
                10.0,
                palette.muted,
            ));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(label(
                    &format!("{:.1} px / base", inner_w / self.bases_per_view.max(1.0)),
                    10.5,
                    palette.secondary,
                ));
                ui.add_space(10.0);
                ui.add(
                    egui::Slider::new(
                        &mut self.bases_per_view,
                        14.0..=self.document.len().max(14) as f32,
                    )
                    .show_value(false)
                    .trailing_fill(true),
                )
                .on_hover_text("Visible bases (horizontal zoom)");
                ui.label(label("X ZOOM", 10.0, palette.muted));

                ui.add_space(12.0);
                if (self.y_scale - 1.0).abs() > 0.03
                    && ui
                        .small_button(label("1×", 10.0, palette.accent))
                        .on_hover_text("Reset vertical peak gain to 1.0×")
                        .clicked()
                {
                    self.set_y_scale(1.0);
                }
                ui.label(mono(
                    &format!("{:.1}×", self.y_scale),
                    10.5,
                    palette.secondary,
                ));
                let mut ys = self.y_scale;
                if ui
                    .add(
                        egui::Slider::new(&mut ys, 0.35..=8.0)
                            .logarithmic(true)
                            .show_value(false)
                            .trailing_fill(true),
                    )
                    .on_hover_text(
                        "Vertical peak amplitude gain (Shift + scroll over trace also adjusts Y gain)",
                    )
                    .changed()
                {
                    self.set_y_scale(ys);
                }
                ui.label(label("Y GAIN", 10.0, palette.muted));
            });
        });
        self.last_plot_rect = Some(plot_rect);
    }

    fn base_at_x(&self, x: f32, track_rect: Rect) -> usize {
        if self.document.len() == 0 {
            return 0;
        }
        let fraction =
            ((x - track_rect.left()) / track_rect.width().max(1.0)).clamp(0.0, 0.999_999);
        (self.view_start + fraction * self.bases_per_view)
            .floor()
            .clamp(0.0, self.document.len().saturating_sub(1) as f32) as usize
    }

    fn handle_plot_input(
        &mut self,
        ui: &egui::Ui,
        response: &egui::Response,
        track_rect: Rect,
        sequence_rect: Rect,
    ) {
        self.hovered_base = response.hover_pos().and_then(|pos| {
            if track_rect.expand2(Vec2::new(6.0, 0.0)).contains(pos) {
                Some(self.base_at_x(pos.x, track_rect))
            } else {
                None
            }
        });

        if response.hovered() {
            let in_seq = response
                .hover_pos()
                .is_some_and(|p| sequence_rect.contains(p));
            let alt = response.ctx.input(|i| i.modifiers.alt);
            ui.ctx().set_cursor_icon(if alt {
                egui::CursorIcon::Grab
            } else if in_seq {
                egui::CursorIcon::Text
            } else {
                egui::CursorIcon::Crosshair
            });
        }

        let (alt_down, shift_down, secondary_down, middle_down, scroll_delta, zoom_delta) =
            response.ctx.input(|i| {
                (
                    i.modifiers.alt,
                    i.modifiers.shift,
                    i.pointer.secondary_down(),
                    i.pointer.middle_down(),
                    i.smooth_scroll_delta,
                    i.zoom_delta(),
                )
            });

        let pan_gesture = alt_down || secondary_down || middle_down;

        // Primary press starts or extends text-like base/peak selection unless panning
        if !pan_gesture && response.drag_started_by(egui::PointerButton::Primary) {
            if let Some(pos) = response.interact_pointer_pos() {
                let base = self.base_at_x(pos.x, track_rect);
                if shift_down {
                    self.extend_selection_to(base, false);
                } else {
                    self.select_base(base, false);
                }
            }
        }

        if response.dragged() {
            if pan_gesture
                || response.dragged_by(egui::PointerButton::Secondary)
                || response.dragged_by(egui::PointerButton::Middle)
            {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                let movement = response.ctx.input(|input| input.pointer.delta()).x
                    / track_rect.width().max(1.0)
                    * self.bases_per_view;
                self.view_start = (self.view_start - movement).clamp(
                    0.0,
                    (self.document.len() as f32 - self.bases_per_view).max(0.0),
                );
            } else if response.dragged_by(egui::PointerButton::Primary) {
                if let Some(pos) = response.interact_pointer_pos() {
                    // Auto-scroll smoothly when dragging selection near left/right edge
                    if pos.x < track_rect.left() + 18.0 {
                        self.view_start = (self.view_start - 0.35).max(0.0);
                    } else if pos.x > track_rect.right() - 18.0 {
                        self.view_start = (self.view_start + 0.35)
                            .min((self.document.len() as f32 - self.bases_per_view).max(0.0));
                    }
                    let base = self.base_at_x(pos.x, track_rect);
                    self.extend_selection_to(base, false);
                }
            }
        }

        if response.hovered() {
            // Shift + vertical scroll adjusts Y-axis peak amplitude gain smoothly
            if shift_down && scroll_delta.y.abs() > 0.5 && (zoom_delta - 1.0).abs() <= 0.001 {
                let factor = (1.0 + scroll_delta.y * 0.0045).clamp(0.75, 1.35);
                self.set_y_scale(self.y_scale * factor);
            }
            // Horizontal trackpad two-finger scroll pans smoothly
            if scroll_delta.x.abs() > 0.5 && (zoom_delta - 1.0).abs() <= 0.001 {
                let movement = scroll_delta.x / track_rect.width().max(1.0) * self.bases_per_view;
                self.view_start = (self.view_start - movement).clamp(
                    0.0,
                    (self.document.len() as f32 - self.bases_per_view).max(0.0),
                );
            }
            if (zoom_delta - 1.0).abs() > 0.001 {
                let old = self.bases_per_view;
                let base_at_cursor = response.hover_pos().map(|position| {
                    let fraction =
                        ((position.x - track_rect.left()) / track_rect.width()).clamp(0.0, 1.0);
                    (self.view_start + old * fraction, fraction)
                });
                self.set_zoom(old / zoom_delta);
                if let Some((base_at_cursor, fraction)) = base_at_cursor {
                    self.view_start = (base_at_cursor - self.bases_per_view * fraction).clamp(
                        0.0,
                        (self.document.len() as f32 - self.bases_per_view).max(0.0),
                    );
                }
            }
        }

        if response.clicked() {
            if let Some(position) = response.interact_pointer_pos() {
                let base = self.base_at_x(position.x, track_rect);
                if shift_down {
                    self.extend_selection_to(base, false);
                } else {
                    self.select_base(base, false);
                }
            }
        }
        if response.double_clicked() {
            if let Some(position) = response.interact_pointer_pos() {
                // Double-clicking selects a 3-base codon around the clicked peak, just like double-clicking a word
                let base = self.base_at_x(position.x, track_rect);
                let codon_start = (base / 3) * 3;
                self.select_range(codon_start, 3, false);
                self.status = format!(
                    "Selected codon {}–{} ({})",
                    codon_start + 1,
                    (codon_start + 3).min(self.document.len()),
                    self.document
                        .slice_string(codon_start..(codon_start + 3).min(self.document.len()))
                );
            }
        }
    }

    fn draw_navigator_bar(
        &mut self,
        ui: &mut egui::Ui,
        width: f32,
        height: f32,
        palette: &Palette,
    ) {
        let (nav_rect, nav_resp) =
            ui.allocate_exact_size(Vec2::new(width, height), Sense::click_and_drag());
        ui.painter()
            .rect_filled(nav_rect, Rounding::same(8.0), palette.panel);
        ui.painter().rect_stroke(
            nav_rect,
            Rounding::same(8.0),
            Stroke::new(1.0, palette.border),
            StrokeKind::Inside,
        );

        let inner = nav_rect.shrink2(Vec2::new(8.0, 5.0));
        let len = self.document.len().max(1) as f32;

        // Quality / density sparkline along the full read
        let buckets = (inner.width() / 4.0).floor().max(24.0) as usize;
        let bucket_w = inner.width() / buckets as f32;
        for b in 0..buckets {
            let i0 = ((b as f32 / buckets as f32) * len) as usize;
            let i1 = ((((b + 1) as f32 / buckets as f32) * len) as usize)
                .max(i0 + 1)
                .min(self.document.len());
            let q = if self.document.qualities.is_empty() {
                34.0
            } else {
                let slice = &self.document.qualities[i0.min(i1)..i1];
                if slice.is_empty() {
                    30.0
                } else {
                    slice.iter().map(|&v| v as f32).sum::<f32>() / slice.len() as f32
                }
            };
            let h = (q / 48.0).clamp(0.18, 1.0) * (inner.height() - 4.0);
            let col = if q >= 30.0 {
                palette.success.gamma_multiply(0.32)
            } else if q >= 20.0 {
                palette.warning.gamma_multiply(0.35)
            } else {
                palette.danger.gamma_multiply(0.32)
            };
            ui.painter().rect_filled(
                Rect::from_min_max(
                    Pos2::new(inner.left() + b as f32 * bucket_w + 0.5, inner.bottom() - h),
                    Pos2::new(
                        inner.left() + (b + 1) as f32 * bucket_w - 0.5,
                        inner.bottom(),
                    ),
                ),
                Rounding::same(1.0),
                col,
            );
        }

        // Highlight active selection tick on overview bar
        if let Some(sel) = self.selection_range() {
            let sx0 = inner.left() + (sel.start as f32 / len) * inner.width();
            let sx1 = (inner.left() + (sel.end as f32 / len) * inner.width()).max(sx0 + 2.5);
            ui.painter().rect_filled(
                Rect::from_min_max(Pos2::new(sx0, inner.top()), Pos2::new(sx1, inner.bottom())),
                Rounding::same(2.0),
                palette.accent.gamma_multiply(0.45),
            );
        }

        // Draggable viewport lens
        let win_x0 = inner.left() + (self.view_start / len) * inner.width();
        let win_w = ((self.bases_per_view / len) * inner.width()).clamp(18.0, inner.width());
        let lens = Rect::from_min_size(
            Pos2::new(win_x0.min(inner.right() - win_w), nav_rect.top() + 2.0),
            Vec2::new(win_w, nav_rect.height() - 4.0),
        );
        ui.painter().rect_filled(
            lens,
            Rounding::same(6.0),
            palette.accent.gamma_multiply(0.13),
        );
        ui.painter().rect_stroke(
            lens,
            Rounding::same(6.0),
            Stroke::new(1.5, palette.accent),
            StrokeKind::Inside,
        );

        if nav_resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if nav_resp.clicked() || nav_resp.dragged() {
            if let Some(pos) = nav_resp.interact_pointer_pos() {
                let frac = ((pos.x - inner.left()) / inner.width().max(1.0)).clamp(0.0, 1.0);
                let target_center = frac * len;
                self.view_start = (target_center - self.bases_per_view * 0.5)
                    .clamp(0.0, (len - self.bases_per_view).max(0.0));
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_selection_backdrop_span(
        &self,
        ui: &mut egui::Ui,
        track_rect: Rect,
        quality_rect: Rect,
        trace_rect: Rect,
        sequence_rect: Rect,
        view_start: f32,
        bases_span: f32,
        range: std::ops::Range<usize>,
        palette: &Palette,
    ) {
        let span = bases_span.max(1.0);
        let x_for = |edge: f32| -> f32 {
            track_rect.left() + ((edge - view_start) / span) * track_rect.width()
        };

        let painter = ui.painter().with_clip_rect(Rect::from_min_max(
            Pos2::new(track_rect.left(), quality_rect.top() + 1.0),
            Pos2::new(track_rect.right(), sequence_rect.bottom() - 1.0),
        ));

        // Search match highlight bands intersecting this span
        if !self.search_query.is_empty() {
            let qlen = self.search_query.len();
            for &m in &self.search_matches {
                let m_end = m + qlen;
                if m_end > range.start && m < range.end {
                    let cs = m.max(range.start);
                    let ce = m_end.min(range.end);
                    let x0 = x_for(cs as f32);
                    let x1 = x_for(ce as f32);
                    if x1 >= track_rect.left() && x0 <= track_rect.right() {
                        painter.rect_filled(
                            Rect::from_min_max(
                                Pos2::new(x0, quality_rect.top() + 1.0),
                                Pos2::new(x1.max(x0 + 2.0), sequence_rect.bottom() - 1.0),
                            ),
                            Rounding::ZERO,
                            palette.warning.gamma_multiply(0.11),
                        );
                    }
                }
            }
        }

        // Hovered peak column highlight
        if let Some(hover) = self.hovered_base {
            if range.contains(&hover) {
                let already_selected = self.selection_range().is_some_and(|r| r.contains(&hover));
                if !already_selected {
                    let hx0 = x_for(hover as f32);
                    let hx1 = x_for(hover as f32 + 1.0);
                    if hx1 >= track_rect.left() && hx0 <= track_rect.right() {
                        painter.rect_filled(
                            Rect::from_min_max(
                                Pos2::new(hx0, quality_rect.top() + 2.0),
                                Pos2::new(hx1.max(hx0 + 1.5), sequence_rect.bottom() - 2.0),
                            ),
                            Rounding::same(3.0),
                            palette.accent.gamma_multiply(0.055),
                        );
                    }
                }
            }
        }

        // Continuous text-like selection across adjacent peaks + bases (also wraps cleanly across lines)
        if let Some(sel) = self.selection_range() {
            if sel.start < range.end && sel.end > range.start {
                let cs = sel.start.max(range.start);
                let ce = sel.end.min(range.end);
                let x0 = x_for(cs as f32);
                let x1 = x_for(ce as f32);
                if x1 >= track_rect.left() && x0 <= track_rect.right() {
                    let clamped_x0 = x0.max(track_rect.left());
                    let clamped_x1 = x1.min(track_rect.right()).max(clamped_x0 + 2.0);

                    painter.rect_filled(
                        Rect::from_min_max(
                            Pos2::new(clamped_x0, quality_rect.top() + 2.0),
                            Pos2::new(clamped_x1, trace_rect.bottom()),
                        ),
                        Rounding::ZERO,
                        palette
                            .accent
                            .gamma_multiply(if self.dark_mode { 0.14 } else { 0.09 }),
                    );

                    let stroke = Stroke::new(1.25, palette.accent.gamma_multiply(0.65));
                    if sel.start >= range.start
                        && x0 >= track_rect.left()
                        && x0 <= track_rect.right()
                    {
                        painter.line_segment(
                            [
                                Pos2::new(x0, quality_rect.top() + 4.0),
                                Pos2::new(x0, sequence_rect.bottom() - 5.0),
                            ],
                            stroke,
                        );
                        painter.circle_filled(
                            Pos2::new(x0, quality_rect.top() + 6.0),
                            2.8,
                            palette.accent,
                        );
                    }
                    if sel.end <= range.end && x1 >= track_rect.left() && x1 <= track_rect.right() {
                        painter.line_segment(
                            [
                                Pos2::new(x1, quality_rect.top() + 4.0),
                                Pos2::new(x1, sequence_rect.bottom() - 5.0),
                            ],
                            stroke,
                        );
                        painter.circle_filled(
                            Pos2::new(x1, sequence_rect.bottom() - 5.0),
                            2.8,
                            palette.accent,
                        );
                    }
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_quality_span(
        &self,
        ui: &mut egui::Ui,
        rect: Rect,
        view_start: f32,
        bases_span: f32,
        range: std::ops::Range<usize>,
        show_header: bool,
        palette: &Palette,
    ) {
        let painter = ui.painter().with_clip_rect(rect);
        if show_header {
            painter.text(
                rect.left_top() + Vec2::new(0.0, 2.0),
                Align2::LEFT_TOP,
                "PHRED QUALITY",
                FontId::proportional(9.0),
                palette.muted,
            );
        }
        if self.document.qualities.is_empty() {
            if show_header {
                painter.text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    "This sequence has no quality scores",
                    FontId::proportional(11.0),
                    palette.muted,
                );
            }
            return;
        }
        let chart = Rect::from_min_max(
            Pos2::new(
                rect.left(),
                rect.top() + if show_header { 17.0 } else { 1.0 },
            ),
            rect.right_bottom(),
        );
        if show_header || chart.height() >= 18.0 {
            for q in [20, 40] {
                if !show_header && q == 40 {
                    continue;
                }
                let y = chart.bottom() - chart.height() * q as f32 / 50.0;
                dashed_line(
                    ui,
                    Pos2::new(chart.left(), y),
                    Pos2::new(chart.right(), y),
                    palette.border.gamma_multiply(0.75),
                    3.0,
                );
            }
        }

        let span = bases_span.max(1.0);
        let x_for =
            |edge: f32| -> f32 { chart.left() + ((edge - view_start) / span) * chart.width() };
        let sel = self.selection_range();
        let px_per_base = chart.width() / span;
        let pad = (px_per_base * 0.14).clamp(0.4, 2.5);
        for index in range {
            let q = self.document.qualities.get(index).copied().unwrap_or(0);
            let x0 = x_for(index as f32) + pad;
            let x1 = (x_for(index as f32 + 1.0) - pad).max(x0 + 1.0);
            let height = chart.height() * (q as f32 / 50.0).clamp(0.08, 1.0);
            let is_sel = sel.as_ref().is_some_and(|r| r.contains(&index));
            let base_col = if q >= 30 {
                palette.success
            } else if q >= 20 {
                palette.warning
            } else {
                palette.danger
            };
            let color = if is_sel {
                base_col.gamma_multiply(0.92)
            } else {
                base_col.gamma_multiply(0.50)
            };
            painter.rect_filled(
                Rect::from_min_max(
                    Pos2::new(x0, chart.bottom() - height),
                    Pos2::new(x1, chart.bottom()),
                ),
                Rounding::same(1.5),
                color,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_traces_span(
        &self,
        ui: &mut egui::Ui,
        rect: Rect,
        view_start: f32,
        bases_span: f32,
        range: std::ops::Range<usize>,
        show_header: bool,
        palette: &Palette,
    ) {
        let painter = ui.painter().with_clip_rect(rect);
        let span = bases_span.max(1.0);
        let chart = Rect::from_min_max(
            Pos2::new(
                rect.left(),
                rect.top() + if show_header { 18.0 } else { 2.0 },
            ),
            Pos2::new(rect.right(), rect.bottom() - 3.0),
        );
        let x_for =
            |edge: f32| -> f32 { chart.left() + ((edge - view_start) / span) * chart.width() };

        // Subtle horizontal signal guide lines
        let h_guides: &[f32] = if show_header {
            &[0.25, 0.5, 0.75, 1.0]
        } else {
            &[0.5, 1.0]
        };
        for &fraction in h_guides {
            let y = chart.top() + chart.height() * fraction;
            painter.line_segment(
                [Pos2::new(chart.left(), y), Pos2::new(chart.right(), y)],
                Stroke::new(
                    1.0,
                    palette
                        .border
                        .gamma_multiply(if fraction == 1.0 { 0.85 } else { 0.36 }),
                ),
            );
        }

        // Subtle vertical 10-bp guide ticks aligned exactly to base coordinates
        let px_per_base = chart.width() / span;
        let tick_step = if px_per_base >= 8.0 {
            10
        } else if px_per_base >= 2.5 {
            50
        } else {
            100
        };
        for index in range.clone() {
            if (index + 1) % tick_step == 0 {
                let x = x_for(index as f32 + 0.5);
                painter.line_segment(
                    [Pos2::new(x, chart.top()), Pos2::new(x, chart.bottom())],
                    Stroke::new(1.0, palette.border.gamma_multiply(0.38)),
                );
            }
        }

        if range.is_empty() {
            return;
        }
        // Only render signal for the actual bases present in this line (leaves trailing partial row clean)
        let actual_bases = (range.end as f32 - view_start).clamp(1.0, span);
        let draw_width = chart.width() * (actual_bases / span);

        let start_sample = self.document.position_at_base(view_start - 0.5);
        let end_sample = self
            .document
            .position_at_base(view_start + actual_bases - 0.5);
        let total_samples = (end_sample - start_sample).max(1.0);
        let samples_per_pixel = total_samples / draw_width.max(1.0);

        let sel_samples = self.selection_range().map(|sel| {
            let s0 = self.document.position_at_base(sel.start as f32 - 0.5);
            let s1 = self.document.position_at_base(sel.end as f32 - 0.5);
            (s0, s1)
        });

        let stroke_w = if px_per_base >= 12.0 {
            2.05
        } else if px_per_base >= 5.0 {
            1.7
        } else {
            1.35
        };

        // Effective vertical gain combines manual Y Gain with optional local Auto-Y adaptation
        // so an extreme dye blob or single tall spike never crushes surrounding baseline peaks.
        let local_auto = if self.auto_y_scale {
            self.document.local_scale_for_range(range.clone())
        } else {
            1.0
        };
        let gain = (self.y_scale * local_auto).clamp(0.15, 25.0);

        // First pass: soft translucent area shading under smooth peaks
        if self.show_peak_fills && samples_per_pixel <= 3.2 {
            let step_scale = if show_header { 1.25 } else { 0.9 };
            let fill_steps = ((draw_width * step_scale).ceil() as usize).clamp(64, 1500);
            for channel in 0..4 {
                if !self.visible_channels[channel] {
                    continue;
                }
                let trace = &self.document.traces[channel];
                if trace.is_empty() {
                    continue;
                }
                let base_color = palette.bases[channel];
                let top_fill = base_color.gamma_multiply(if self.dark_mode { 0.22 } else { 0.14 });
                let top_sel_fill =
                    base_color.gamma_multiply(if self.dark_mode { 0.36 } else { 0.25 });
                let bottom_fill = base_color.gamma_multiply(0.01);

                let mut mesh = egui::epaint::Mesh::default();
                mesh.vertices.reserve((fill_steps + 1) * 2);
                mesh.indices.reserve(fill_steps * 6);

                for step in 0..=fill_steps {
                    let frac = step as f32 / fill_steps as f32;
                    let sample_pos = start_sample + total_samples * frac;
                    let val = (sample_trace(trace, sample_pos) * gain).clamp(0.0, 1.0);
                    let x = chart.left() + frac * draw_width;
                    let y = chart.bottom() - val * chart.height() * 0.94;
                    let in_sel =
                        sel_samples.is_some_and(|(s0, s1)| sample_pos >= s0 && sample_pos <= s1);
                    let c_top = if in_sel { top_sel_fill } else { top_fill };

                    let base_v = mesh.vertices.len() as u32;
                    mesh.vertices.push(egui::epaint::Vertex {
                        pos: Pos2::new(x, y),
                        uv: egui::epaint::WHITE_UV,
                        color: c_top,
                    });
                    mesh.vertices.push(egui::epaint::Vertex {
                        pos: Pos2::new(x, chart.bottom()),
                        uv: egui::epaint::WHITE_UV,
                        color: bottom_fill,
                    });
                    if step > 0 {
                        let p = base_v - 2;
                        mesh.indices.extend_from_slice(&[
                            p,
                            p + 1,
                            base_v,
                            p + 1,
                            base_v + 1,
                            base_v,
                        ]);
                    }
                }
                painter.add(egui::Shape::mesh(mesh));
            }
        }

        // Second pass: crisp, anti-aliased Catmull-Rom smooth curves
        for channel in 0..4 {
            if !self.visible_channels[channel] {
                continue;
            }
            let trace = &self.document.traces[channel];
            if trace.is_empty() {
                continue;
            }
            if samples_per_pixel <= 2.4 {
                let res_mult = if show_header { 2.0 } else { 1.5 };
                let curve_steps = ((draw_width * res_mult).ceil() as usize).clamp(96, 2400);
                let mut points = Vec::with_capacity(curve_steps + 1);
                for step in 0..=curve_steps {
                    let frac = step as f32 / curve_steps as f32;
                    let sample_pos = start_sample + total_samples * frac;
                    let val = (sample_trace(trace, sample_pos) * gain).clamp(0.0, 1.0);
                    let x = chart.left() + frac * draw_width;
                    let y = chart.bottom() - val * chart.height() * 0.94;
                    points.push(Pos2::new(x, y));
                }
                painter.add(egui::Shape::line(
                    points,
                    Stroke::new(stroke_w, palette.bases[channel]),
                ));
            } else {
                let buckets = (draw_width.ceil() as usize).clamp(64, 1400);
                let mut points = Vec::with_capacity(buckets + 1);
                for b in 0..=buckets {
                    let s0 = start_sample + total_samples * (b as f32 / buckets as f32);
                    let s1 = start_sample + total_samples * ((b + 1) as f32 / buckets as f32);
                    let low = s0.floor().max(0.0) as usize;
                    let high = s1.ceil().min(trace.len().saturating_sub(1) as f32) as usize;
                    let mut maximum = 0.0_f32;
                    for s in low..=high.max(low) {
                        if let Some(&v) = trace.get(s) {
                            maximum = maximum.max(v);
                        }
                    }
                    let x = chart.left() + (b as f32 / buckets as f32) * draw_width;
                    let y =
                        chart.bottom() - (maximum * gain).clamp(0.0, 1.0) * chart.height() * 0.94;
                    points.push(Pos2::new(x, y));
                }
                painter.add(egui::Shape::line(
                    points,
                    Stroke::new(1.3, palette.bases[channel].gamma_multiply(0.92)),
                ));
            }
        }

        // Peak apex dots for selected bases when zoomed in
        if px_per_base >= 7.0 {
            if let Some(sel) = self.selection_range() {
                let cs = sel.start.max(range.start);
                let ce = sel.end.min(range.end);
                for index in cs..ce {
                    let base = self.document.sequence[index];
                    if let Some(ch) = crate::model::channel_for_base(base) {
                        if self.visible_channels[ch] {
                            let sample_pos = self.document.position_at_base(index as f32);
                            let val = (sample_trace(&self.document.traces[ch], sample_pos) * gain)
                                .clamp(0.0, 1.0);
                            let x = x_for(index as f32 + 0.5);
                            let y = chart.bottom() - val * chart.height() * 0.94;
                            painter.circle_filled(Pos2::new(x, y), 3.3, palette.panel);
                            painter.circle_filled(Pos2::new(x, y), 2.3, palette.bases[ch]);
                        }
                    }
                }
            }
        }

        if show_header {
            painter.text(
                rect.left_top() + Vec2::new(0.0, 1.0),
                Align2::LEFT_TOP,
                "FLUORESCENCE SIGNAL",
                FontId::proportional(9.0),
                palette.muted,
            );
            if self.document.source == TraceSource::Estimated {
                painter.text(
                    rect.right_top() + Vec2::new(0.0, 1.0),
                    Align2::RIGHT_TOP,
                    "ILLUSTRATIVE TRACE · NOT MEASURED SIGNAL",
                    FontId::proportional(9.0),
                    palette.warning,
                );
            } else {
                let scale_note = if self.auto_y_scale {
                    format!("SMOOTH SPLINE · AUTO Y ({gain:.1}×)")
                } else {
                    format!("SMOOTH SPLINE · Y GAIN {:.1}×", self.y_scale)
                };
                painter.text(
                    rect.right_top() + Vec2::new(0.0, 1.0),
                    Align2::RIGHT_TOP,
                    scale_note,
                    FontId::proportional(9.0),
                    palette.muted,
                );
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_sequence_span(
        &self,
        ui: &mut egui::Ui,
        rect: Rect,
        view_start: f32,
        bases_span: f32,
        range: std::ops::Range<usize>,
        show_header: bool,
        palette: &Palette,
    ) {
        let painter = ui.painter().with_clip_rect(rect);
        let sel = self.selection_range();
        if show_header {
            painter.text(
                rect.left_top(),
                Align2::LEFT_TOP,
                "SEQUENCE CALLS",
                FontId::proportional(9.0),
                palette.muted,
            );
            let sel_info = if let Some(s) = &sel {
                let count = s.end - s.start;
                if count > 1 {
                    let preview = self
                        .document
                        .slice_string(s.start..(s.start + count.min(18)));
                    let ellipsis = if count > 18 { "…" } else { "" };
                    format!("{count} bases selected: {preview}{ellipsis}  (⌘C to copy)")
                } else {
                    format!(
                        "Base {} selected  ·  drag across letters or peaks to select a span",
                        s.start + 1
                    )
                }
            } else {
                "Drag across letters or peaks to select".to_owned()
            };
            painter.text(
                Pos2::new(rect.right(), rect.top()),
                Align2::RIGHT_TOP,
                sel_info,
                FontId::proportional(10.0),
                palette.secondary,
            );
        }

        let band_top = rect.top() + if show_header { 18.0 } else { 1.0 };
        let band_height = if show_header {
            34.0
        } else {
            (rect.height() - 14.0).clamp(18.0, 26.0)
        };
        let band_rect = Rect::from_min_size(
            Pos2::new(rect.left(), band_top),
            Vec2::new(rect.width(), band_height),
        );
        let ruler_y = rect.bottom() - if show_header { 7.0 } else { 4.5 };

        let span = bases_span.max(1.0);
        let x_for = |edge: f32| -> f32 {
            band_rect.left() + ((edge - view_start) / span) * band_rect.width()
        };

        // Draw continuous text-editor-style selection pill across the selected base calls in this row
        if let Some(s) = &sel {
            if s.start < range.end && s.end > range.start {
                let cs = s.start.max(range.start);
                let ce = s.end.min(range.end);
                let sx0 = x_for(cs as f32);
                let sx1 = x_for(ce as f32);
                if sx1 >= band_rect.left() && sx0 <= band_rect.right() {
                    let pill = Rect::from_min_max(
                        Pos2::new(sx0.max(band_rect.left()), band_rect.top()),
                        Pos2::new(
                            sx1.min(band_rect.right()).max(sx0 + 2.0),
                            band_rect.bottom(),
                        ),
                    );
                    let r = if show_header { 7.0 } else { 5.0 };
                    painter.rect_filled(
                        pill,
                        Rounding::same(r),
                        if self.dark_mode {
                            palette.accent.gamma_multiply(0.32)
                        } else {
                            palette.accent_soft
                        },
                    );
                    painter.rect_stroke(
                        pill,
                        Rounding::same(r),
                        Stroke::new(1.25, palette.accent.gamma_multiply(0.75)),
                        StrokeKind::Inside,
                    );
                }
            }
        }

        let cell_width = band_rect.width() / span;
        for index in range {
            let base = self.document.sequence[index];
            let channel = crate::model::channel_for_base(base).unwrap_or(2);
            let x0 = x_for(index as f32);
            let x_center = x0 + cell_width * 0.5;
            let in_sel = sel.as_ref().is_some_and(|r| r.contains(&index));
            let is_cursor_head = self.selected == Some(index);

            // Search underline bar
            if !self.search_query.is_empty()
                && self
                    .search_matches
                    .iter()
                    .any(|&start| index >= start && index < start + self.search_query.len())
            {
                painter.rect_filled(
                    Rect::from_min_max(
                        Pos2::new(x0, band_rect.bottom() - 2.5),
                        Pos2::new(x0 + cell_width, band_rect.bottom()),
                    ),
                    Rounding::ZERO,
                    palette.warning,
                );
            }

            if cell_width >= 6.2 {
                let size = if cell_width < 10.0 {
                    10.5
                } else if cell_width < 15.0 {
                    if show_header {
                        13.5
                    } else {
                        12.5
                    }
                } else if show_header {
                    16.0
                } else {
                    14.0
                };
                if is_cursor_head && sel.as_ref().is_some_and(|r| r.end - r.start > 1) {
                    painter.rect_filled(
                        Rect::from_min_size(
                            Pos2::new(x0 + 1.0, band_rect.top() + 1.5),
                            Vec2::new((cell_width - 2.0).max(2.0), band_height - 3.0),
                        ),
                        Rounding::same(4.0),
                        palette.accent.gamma_multiply(0.16),
                    );
                }
                painter.text(
                    Pos2::new(x_center, band_rect.center().y),
                    Align2::CENTER_CENTER,
                    base as char,
                    FontId::monospace(size),
                    palette.bases[channel],
                );
                if self.document.edited.contains(&index) {
                    painter.circle_filled(
                        Pos2::new(x_center, band_rect.bottom() - 3.0),
                        1.6,
                        palette.warning,
                    );
                }
            } else {
                painter.rect_filled(
                    Rect::from_min_max(
                        Pos2::new(x0, band_rect.top() + 5.0),
                        Pos2::new(
                            (x0 + cell_width * 0.85).max(x0 + 1.0),
                            band_rect.bottom() - 5.0,
                        ),
                    ),
                    Rounding::ZERO,
                    palette.bases[channel].gamma_multiply(if in_sel { 1.0 } else { 0.72 }),
                );
            }

            // Coordinate ruler ticks
            let label_every = if cell_width >= 10.0 {
                10
            } else if cell_width >= 4.5 {
                20
            } else if cell_width >= 2.0 {
                50
            } else {
                100
            };
            if (index + 1) % label_every == 0 {
                painter.line_segment(
                    [
                        Pos2::new(x_center, band_rect.bottom() + 1.5),
                        Pos2::new(x_center, band_rect.bottom() + 4.5),
                    ],
                    Stroke::new(1.0, palette.border),
                );
                painter.text(
                    Pos2::new(x_center, ruler_y),
                    Align2::CENTER_CENTER,
                    format_number(index + 1),
                    FontId::monospace(if show_header { 9.5 } else { 8.8 }),
                    if in_sel {
                        palette.accent
                    } else {
                        palette.muted
                    },
                );
            } else if cell_width >= 11.0 && (index + 1) % 5 == 0 {
                painter.line_segment(
                    [
                        Pos2::new(x_center, band_rect.bottom() + 1.5),
                        Pos2::new(x_center, band_rect.bottom() + 3.5),
                    ],
                    Stroke::new(1.0, palette.border.gamma_multiply(0.7)),
                );
            }
        }
    }

    fn draw_inspector(&mut self, ui: &mut egui::Ui, palette: &Palette) {
        let sel_range = self.selection_range().unwrap_or(0..1);
        let sel_len = (sel_range.end - sel_range.start).max(1);
        let is_multi = sel_len > 1;

        ui.horizontal(|ui| {
            ui.label(
                label(
                    if is_multi {
                        "Selection inspector"
                    } else {
                        "Base inspector"
                    },
                    16.0,
                    palette.text,
                )
                .strong(),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui
                    .small_button(label("↗", 17.0, palette.secondary))
                    .on_hover_text("Center selection in view")
                    .clicked()
                {
                    self.center_selected();
                }
            });
        });
        ui.add_space(4.0);
        ui.label(label(
            if is_multi {
                "Inspecting selected peak span"
            } else {
                "A closer look at the selected call"
            },
            11.5,
            palette.secondary,
        ));
        ui.add_space(16.0);

        let selected = self
            .selected
            .unwrap_or(0)
            .min(self.document.len().saturating_sub(1));
        let base = self
            .document
            .sequence
            .get(selected)
            .copied()
            .unwrap_or(b'N');
        let channel = crate::model::channel_for_base(base).unwrap_or(2);

        if is_multi {
            let (card_rect, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 112.0), Sense::hover());
            ui.painter()
                .rect_filled(card_rect, Rounding::same(10.0), palette.canvas_alt);
            ui.painter().rect_stroke(
                card_rect,
                Rounding::same(10.0),
                Stroke::new(1.0, palette.border),
                StrokeKind::Inside,
            );
            ui.painter().text(
                card_rect.left_top() + Vec2::new(14.0, 12.0),
                Align2::LEFT_TOP,
                "SELECTED SPAN",
                FontId::proportional(9.0),
                palette.muted,
            );
            ui.painter().text(
                card_rect.left_top() + Vec2::new(14.0, 27.0),
                Align2::LEFT_TOP,
                format!(
                    "{}–{}",
                    format_number(sel_range.start + 1),
                    format_number(sel_range.end)
                ),
                FontId::monospace(19.0),
                palette.text,
            );
            let pill_rect = Rect::from_min_size(
                Pos2::new(card_rect.right() - 72.0, card_rect.top() + 14.0),
                Vec2::new(58.0, 28.0),
            );
            ui.painter()
                .rect_filled(pill_rect, Rounding::same(8.0), palette.accent_soft);
            ui.painter().text(
                pill_rect.center(),
                Align2::CENTER_CENTER,
                format!("{sel_len} bp"),
                FontId::monospace(12.5),
                palette.accent,
            );

            // Colored sequence preview strip inside card
            let preview_max = 18;
            let preview_end = (sel_range.start + sel_len.min(preview_max)).min(self.document.len());
            let mut px = card_rect.left() + 14.0;
            let py = card_rect.bottom() - 22.0;
            for idx in sel_range.start..preview_end {
                let b = self.document.sequence[idx];
                let ch = crate::model::channel_for_base(b).unwrap_or(2);
                ui.painter().text(
                    Pos2::new(px, py),
                    Align2::LEFT_CENTER,
                    b as char,
                    FontId::monospace(13.5),
                    palette.bases[ch],
                );
                px += 9.4;
            }
            if sel_len > preview_max {
                ui.painter().text(
                    Pos2::new(px + 2.0, py),
                    Align2::LEFT_CENTER,
                    "…",
                    FontId::proportional(13.0),
                    palette.muted,
                );
            }
        } else {
            let (card_rect, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 112.0), Sense::hover());
            ui.painter()
                .rect_filled(card_rect, Rounding::same(10.0), palette.canvas_alt);
            ui.painter().rect_stroke(
                card_rect,
                Rounding::same(10.0),
                Stroke::new(1.0, palette.border),
                StrokeKind::Inside,
            );
            ui.painter().text(
                card_rect.left_top() + Vec2::new(15.0, 16.0),
                Align2::LEFT_TOP,
                "POSITION",
                FontId::proportional(9.5),
                palette.muted,
            );
            ui.painter().text(
                card_rect.left_top() + Vec2::new(15.0, 34.0),
                Align2::LEFT_TOP,
                format_number(selected + 1),
                FontId::monospace(27.0),
                palette.text,
            );
            let base_rect = Rect::from_min_size(
                Pos2::new(card_rect.right() - 79.0, card_rect.top() + 16.0),
                Vec2::new(61.0, 78.0),
            );
            ui.painter().rect_filled(
                base_rect,
                Rounding::same(9.0),
                palette.bases[channel].gamma_multiply(0.10),
            );
            ui.painter().text(
                base_rect.center() - Vec2::new(0.0, 9.0),
                Align2::CENTER_CENTER,
                base as char,
                FontId::monospace(37.0),
                palette.bases[channel],
            );
            ui.painter().text(
                base_rect.center_bottom() - Vec2::new(0.0, 9.0),
                Align2::CENTER_CENTER,
                crate::model::SequenceDocument::base_name(base),
                FontId::proportional(9.0),
                palette.secondary,
            );
        }

        ui.add_space(16.0);
        if is_multi {
            section_title(ui, "SPAN METRICS", palette);
            ui.add_space(9.0);
            let mean_q = self.document.mean_quality_in(sel_range.clone());
            let gc = self.document.gc_fraction(sel_range.clone()) * 100.0;
            detail_row(
                ui,
                "Mean Phred",
                &mean_q
                    .map(|q| format!("Q{q:.1}"))
                    .unwrap_or_else(|| "Not scored".to_owned()),
                palette,
            );
            detail_row(ui, "GC content", &format!("{gc:.1}%"), palette);
            detail_row(
                ui,
                "Active cursor",
                &format!("Base {} ({})", format_number(selected + 1), base as char),
                palette,
            );
            let edited_in_span = self.document.edited.range(sel_range.clone()).count();
            detail_row(
                ui,
                "Edited in span",
                &if edited_in_span == 0 {
                    "None".to_owned()
                } else {
                    format!("{edited_in_span} calls")
                },
                palette,
            );
        } else {
            section_title(ui, "CALL DETAILS", palette);
            ui.add_space(9.0);
            let quality = self.document.qualities.get(selected).copied();
            detail_row(
                ui,
                "Phred quality",
                &quality
                    .map(|q| format!("Q{}", q))
                    .unwrap_or_else(|| "Not scored".to_owned()),
                palette,
            );
            detail_row(
                ui,
                "Error probability",
                &quality
                    .map(|q| {
                        let error = 10_f32.powf(-(q as f32) / 10.0);
                        if error < 0.001 { "< 0.1%" } else { "≥ 0.1%" }.to_owned()
                    })
                    .unwrap_or_else(|| "—".to_owned()),
                palette,
            );
            detail_row(
                ui,
                "Sample position",
                &self
                    .document
                    .peaks
                    .get(selected)
                    .map(|position| format!("{:.0}", position))
                    .unwrap_or_else(|| "—".to_owned()),
                palette,
            );
            detail_row(
                ui,
                "Call status",
                if self.document.edited.contains(&selected) {
                    "Manually edited"
                } else {
                    "Original call"
                },
                palette,
            );
        }

        ui.add_space(14.0);
        section_title(ui, "CURSOR SIGNAL", palette);
        ui.add_space(11.0);
        let raw_signals = self.document.signal_at_base(selected);
        let max_at_cursor = raw_signals.iter().copied().fold(0.0_f32, f32::max);
        let norm_denom = max_at_cursor.max(1.0);
        for (index, name) in ["Adenine", "Cytosine", "Guanine", "Thymine"]
            .iter()
            .enumerate()
        {
            let rel = (raw_signals[index] / norm_denom).clamp(0.0, 1.0);
            ui.horizontal(|ui| {
                ui.painter().circle_filled(
                    ui.cursor().left_center() + Vec2::new(3.0, 6.0),
                    3.0,
                    palette.bases[index],
                );
                ui.add_space(10.0);
                ui.label(label(name, 11.0, palette.secondary));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(mono(&format!("{:3.0}%", rel * 100.0), 11.0, palette.text));
                });
            });
            let bar = Rect::from_min_size(
                ui.cursor().min + Vec2::new(0.0, 1.0),
                Vec2::new(ui.available_width(), 3.0),
            );
            ui.painter()
                .rect_filled(bar, Rounding::same(2.0), palette.border.gamma_multiply(0.5));
            ui.painter().rect_filled(
                Rect::from_min_size(bar.min, Vec2::new(bar.width() * rel, 3.0)),
                Rounding::same(2.0),
                palette.bases[index],
            );
            ui.add_space(11.0);
        }

        ui.add_space(4.0);
        section_title(ui, "EDIT CURSOR BASE", palette);
        ui.add_space(9.0);
        ui.horizontal(|ui| {
            for (index, &candidate) in crate::model::BASES.iter().enumerate() {
                let active = candidate == base;
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new(candidate as char)
                                .monospace()
                                .size(15.0)
                                .color(palette.bases[index]),
                        )
                        .fill(if active {
                            palette.bases[index].gamma_multiply(0.12)
                        } else {
                            palette.canvas_alt
                        })
                        .stroke(Stroke::new(
                            1.0,
                            if active {
                                palette.bases[index]
                            } else {
                                palette.border
                            },
                        ))
                        .corner_radius(Rounding::same(7.0))
                        .min_size(Vec2::new(49.0, 34.0)),
                    )
                    .clicked()
                {
                    self.edit_selected(candidate);
                }
            }
        });
        ui.add_space(9.0);
        let copy_label = if is_multi {
            format!("Copy {} selected bases (⌘C)", sel_len)
        } else {
            "Copy full read sequence (⌘C)".to_owned()
        };
        if ui
            .add(
                egui::Button::new(
                    label(
                        &copy_label,
                        12.0,
                        if is_multi {
                            Color32::WHITE
                        } else {
                            palette.secondary
                        },
                    )
                    .strong(),
                )
                .wrap_mode(egui::TextWrapMode::Extend)
                .fill(if is_multi {
                    palette.accent
                } else {
                    palette.canvas_alt
                })
                .stroke(if is_multi {
                    Stroke::NONE
                } else {
                    Stroke::new(1.0, palette.border)
                })
                .corner_radius(Rounding::same(7.0))
                .min_size(Vec2::new(ui.available_width(), 34.0)),
            )
            .clicked()
        {
            self.copy_selection_or_sequence();
        }

        ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
            ui.painter().line_segment(
                [
                    Pos2::new(ui.max_rect().left(), ui.cursor().top()),
                    Pos2::new(ui.max_rect().right(), ui.cursor().top()),
                ],
                Stroke::new(1.0, palette.border),
            );
            ui.add_space(10.0);
            ui.label(label("SELECTION & NAVIGATION", 9.0, palette.muted));
            ui.add_space(5.0);
            ui.label(label(
                "Drag peaks or bases to select text",
                10.5,
                palette.secondary,
            ));
            ui.label(label(
                "Shift + click / arrows to extend",
                10.5,
                palette.secondary,
            ));
            ui.label(label(
                if self.multi_line_view {
                    "Scroll vertically · adjust Line Height below"
                } else {
                    "Option-drag or overview bar to pan"
                },
                10.5,
                palette.secondary,
            ));
        });
    }

    fn draw_command_palette(&mut self, ctx: &egui::Context, palette: &Palette) {
        if !self.command_open {
            return;
        }
        let mut open = self.command_open;
        egui::Window::new("Command palette")
            .collapsible(false)
            .resizable(false)
            .open(&mut open)
            .anchor(Align2::CENTER_TOP, Vec2::new(0.0, 105.0))
            .fixed_size(Vec2::new(460.0, 0.0))
            .frame(
                egui::Frame::window(&ctx.style())
                    .fill(palette.panel)
                    .corner_radius(Rounding::same(12.0)),
            )
            .show(ctx, |ui| {
                ui.label(label("What would you like to do?", 17.0, palette.text).strong());
                ui.add_space(12.0);
                for (title, subtitle, action) in [
                    ("Open a sequence file", "AB1, SCF, FASTA, FASTQ, or text", 0),
                    (
                        "Open recent file…",
                        "Choose from up to 10 recently opened files (⇧⌘O)",
                        8,
                    ),
                    ("Export sequence or trace", "FASTA, CSV, or PNG", 1),
                    ("Find a sequence", "Search this read", 2),
                    (
                        "Toggle Multi-Line / Single-Line view",
                        "Switch between wrapped vertical scrolling and horizontal trace (⌘M)",
                        6,
                    ),
                    (
                        "Reverse complement",
                        "Flip the read and complement every base",
                        3,
                    ),
                    ("Fit entire read", "Return to the full overview", 4),
                    (
                        "Reset vertical peak scaling",
                        "Restore Auto Y scaling and 1.0× vertical gain",
                        7,
                    ),
                    (
                        "Load the synthetic demo",
                        "Restore the included practice read",
                        5,
                    ),
                ] {
                    if ui
                        .add(
                            egui::Button::new(label(title, 13.0, palette.text))
                                .fill(Color32::TRANSPARENT)
                                .stroke(Stroke::NONE)
                                .corner_radius(Rounding::same(7.0))
                                .min_size(Vec2::new(ui.available_width(), 39.0)),
                        )
                        .on_hover_text(subtitle)
                        .clicked()
                    {
                        self.command_open = false;
                        match action {
                            0 => self.open_dialog(),
                            1 => self.export_dialog(),
                            2 => self.focus_search = true,
                            3 => self.reverse_complement(),
                            4 => self.fit_view(),
                            6 => self.toggle_multi_line(),
                            7 => self.reset_y_scale(),
                            8 => self.show_recent_files = true,
                            _ => self.load_demo(),
                        }
                    }
                }
                if !self.recent_files.is_empty() {
                    ui.add_space(10.0);
                    section_title(ui, "RECENTLY OPENED FILES", palette);
                    ui.add_space(6.0);
                    let mut chosen = None;
                    for (idx, path) in self.recent_files.entries().iter().take(5).enumerate() {
                        let name = crate::recent::display_name(path);
                        let folder = crate::recent::display_folder(path);
                        let caption = if folder.is_empty() {
                            format!("{}. {}", idx + 1, name)
                        } else {
                            format!("{}. {}   ·   {}", idx + 1, name, folder)
                        };
                        if ui
                            .add(
                                egui::Button::new(label(&caption, 12.0, palette.secondary))
                                    .wrap_mode(egui::TextWrapMode::Truncate)
                                    .fill(Color32::TRANSPARENT)
                                    .stroke(Stroke::NONE)
                                    .corner_radius(Rounding::same(6.0))
                                    .min_size(Vec2::new(ui.available_width(), 30.0)),
                            )
                            .on_hover_text(path.to_string_lossy())
                            .clicked()
                        {
                            chosen = Some(path.clone());
                        }
                    }
                    if let Some(path) = chosen {
                        self.command_open = false;
                        self.open_file(&path);
                    }
                }
                ui.add_space(6.0);
                ui.label(label("Tip: press Escape to close", 10.5, palette.muted));
            });
        self.command_open = open;
    }

    fn draw_shortcuts(&self, ctx: &egui::Context, palette: &Palette) {
        if !self.show_shortcuts {
            return;
        }
        egui::Window::new("Keyboard shortcuts")
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label(label("Keyboard shortcuts", 17.0, palette.text).strong());
                for (key, action) in [
                    ("⌘ M", "Toggle Multi-Line / Single-Line view"),
                    ("Drag", "Select adjacent peaks / bases (even across lines)"),
                    ("Shift + click", "Extend selection from anchor"),
                    ("Shift + ←/→/↑/↓", "Grow or shrink selection by base or row"),
                    ("⌘ C / ⌘ A", "Copy selected bases / select all"),
                    ("⌥ + drag", "Pan along trace in Single-Line view"),
                    ("⌘ O / ⇧⌘ O", "Open a file / Recently opened files (10)"),
                    ("⌘ E", "Export sequence, CSV, or PNG"),
                    ("⌘ F / ⌘ R", "Search sequence / Reverse complement"),
                    ("Double click", "Select 3-base codon"),
                ] {
                    ui.horizontal(|ui| {
                        ui.label(mono(key, 12.0, palette.accent));
                        ui.label(label(action, 12.0, palette.secondary));
                    });
                }
            });
    }

    fn draw_recent_files_popup(&mut self, ctx: &egui::Context, anchor: Pos2, palette: &Palette) {
        if !self.show_recent_files {
            return;
        }
        let mut selected_path: Option<std::path::PathBuf> = None;
        let mut clear_requested = false;
        let mut close_requested = false;

        let area_resp = egui::Area::new(egui::Id::new("recent_files_popup"))
            .order(egui::Order::Foreground)
            .fixed_pos(anchor)
            .show(ctx, |ui| {
                egui::Frame::NONE
                    .fill(palette.panel)
                    .stroke(Stroke::new(1.0, palette.border))
                    .corner_radius(Rounding::same(11.0))
                    .inner_margin(Margin::symmetric(14.0, 12.0))
                    .show(ui, |ui| {
                        ui.set_width(396.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                label("RECENTLY OPENED FILES", 10.0, palette.muted).strong(),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(mono(
                                    &format!(
                                        "{}/{}",
                                        self.recent_files.len(),
                                        crate::recent::MAX_RECENT_FILES
                                    ),
                                    10.5,
                                    palette.secondary,
                                ));
                            });
                        });
                        ui.add_space(6.0);
                        ui.painter().line_segment(
                            [
                                Pos2::new(ui.cursor().left(), ui.cursor().top()),
                                Pos2::new(ui.max_rect().right(), ui.cursor().top()),
                            ],
                            Stroke::new(1.0, palette.border),
                        );
                        ui.add_space(6.0);

                        if self.recent_files.is_empty() {
                            ui.add_space(6.0);
                            ui.label(label(
                                "No recently opened files yet.",
                                12.5,
                                palette.text,
                            ));
                            ui.add_space(2.0);
                            ui.label(label(
                                "Files you open with Open File… or drag into the window will appear here (up to 10).",
                                11.0,
                                palette.muted,
                            ));
                            ui.add_space(8.0);
                        } else {
                            for (idx, path) in self.recent_files.entries().iter().enumerate() {
                                let filename = crate::recent::display_name(path);
                                let folder = crate::recent::display_folder(path);
                                let exists = path.exists();
                                let row_h = 38.0;
                                let (row_rect, resp) = ui.allocate_exact_size(
                                    Vec2::new(ui.available_width(), row_h),
                                    Sense::click(),
                                );
                                if resp.hovered() {
                                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                    ui.painter().rect_filled(
                                        row_rect,
                                        Rounding::same(7.0),
                                        palette.accent_soft,
                                    );
                                }
                                let num_color = if resp.hovered() {
                                    palette.accent
                                } else {
                                    palette.muted
                                };
                                ui.painter().text(
                                    Pos2::new(row_rect.left() + 8.0, row_rect.center().y),
                                    Align2::LEFT_CENTER,
                                    format!("{:>2}.", idx + 1),
                                    FontId::monospace(11.0),
                                    num_color,
                                );
                                let name_color = if !exists {
                                    palette.muted
                                } else if resp.hovered() {
                                    palette.accent
                                } else {
                                    palette.text
                                };
                                ui.painter().text(
                                    Pos2::new(row_rect.left() + 34.0, row_rect.top() + 6.0),
                                    Align2::LEFT_TOP,
                                    &filename,
                                    FontId::proportional(12.5),
                                    name_color,
                                );
                                let subtitle = if !exists {
                                    format!("{folder}  (missing)")
                                } else {
                                    folder
                                };
                                let clipped_sub = if subtitle.chars().count() > 54 {
                                    let tail: String = subtitle
                                        .chars()
                                        .rev()
                                        .take(51)
                                        .collect::<Vec<_>>()
                                        .into_iter()
                                        .rev()
                                        .collect();
                                    format!("…{tail}")
                                } else {
                                    subtitle
                                };
                                ui.painter().text(
                                    Pos2::new(row_rect.left() + 34.0, row_rect.bottom() - 6.0),
                                    Align2::LEFT_BOTTOM,
                                    clipped_sub,
                                    FontId::monospace(10.0),
                                    palette.muted,
                                );
                                if resp.on_hover_text(path.to_string_lossy()).clicked() {
                                    selected_path = Some(path.clone());
                                }
                            }
                            ui.add_space(6.0);
                            ui.painter().line_segment(
                                [
                                    Pos2::new(ui.cursor().left(), ui.cursor().top()),
                                    Pos2::new(ui.max_rect().right(), ui.cursor().top()),
                                ],
                                Stroke::new(1.0, palette.border),
                            );
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                if ui
                                    .add(
                                        egui::Button::new(label(
                                            "Clear Recent List",
                                            11.5,
                                            palette.secondary,
                                        ))
                                        .fill(palette.canvas_alt)
                                        .stroke(Stroke::new(1.0, palette.border))
                                        .corner_radius(Rounding::same(6.0)),
                                    )
                                    .clicked()
                                {
                                    clear_requested = true;
                                }
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if ui
                                        .add(
                                            egui::Button::new(label(
                                                "Close",
                                                11.5,
                                                palette.secondary,
                                            ))
                                            .fill(Color32::TRANSPARENT)
                                            .stroke(Stroke::NONE),
                                        )
                                        .clicked()
                                    {
                                        close_requested = true;
                                    }
                                });
                            });
                        }
                    });
            });

        if let Some(path) = selected_path {
            self.show_recent_files = false;
            self.open_file(&path);
        } else if clear_requested {
            self.clear_recent_files();
            self.show_recent_files = false;
        } else if close_requested {
            self.show_recent_files = false;
        } else if ctx.input(|input| input.pointer.any_pressed()) {
            if let Some(pos) = ctx.input(|input| input.pointer.interact_pos()) {
                // Dismiss when clicking below the top toolbar and outside the popup card
                if pos.y > 56.0 && !area_resp.response.rect.contains(pos) {
                    self.show_recent_files = false;
                }
            }
        }
    }
}

fn paint_badge(painter: &egui::Painter, left_center: Pos2, text: &str, color: Color32) {
    let font = FontId::proportional(9.5);
    let galley = painter.layout_no_wrap(text.to_owned(), font.clone(), color);
    let size = Vec2::new(galley.size().x + 16.0, 21.0);
    let rect = Rect::from_min_size(Pos2::new(left_center.x, left_center.y - size.y * 0.5), size);
    painter.rect_filled(rect, Rounding::same(10.0), color.gamma_multiply(0.11));
    painter.rect_stroke(
        rect,
        Rounding::same(10.0),
        Stroke::new(1.0, color.gamma_multiply(0.28)),
        StrokeKind::Inside,
    );
    painter.text(rect.center(), Align2::CENTER_CENTER, text, font, color);
}

fn draw_metric_card(
    painter: &egui::Painter,
    rect: Rect,
    title: &str,
    value: &str,
    subtitle: &str,
    available: bool,
    palette: &Palette,
) {
    painter.rect_filled(rect, Rounding::same(9.0), palette.panel);
    painter.rect_stroke(
        rect,
        Rounding::same(9.0),
        Stroke::new(1.0, palette.border),
        StrokeKind::Inside,
    );

    let card_painter = painter.with_clip_rect(rect.shrink(4.0));
    let left_x = rect.left() + 12.0;
    let right_x = rect.right() - 12.0;

    card_painter.text(
        Pos2::new(left_x, rect.top() + 7.5),
        Align2::LEFT_TOP,
        title,
        FontId::proportional(8.8),
        palette.muted,
    );

    let dot_color = if available {
        palette.success
    } else {
        palette.muted
    };
    let val_galley =
        card_painter.layout_no_wrap(value.to_owned(), FontId::monospace(15.5), palette.text);
    let sub_galley = card_painter.layout_no_wrap(
        subtitle.to_owned(),
        FontId::proportional(10.0),
        palette.secondary,
    );

    let value_start_x = left_x + 11.0;
    let available_row_w = (right_x - value_start_x).max(20.0);

    // Place value + subtitle side by side when there is comfortable breathing room;
    // otherwise stack subtitle cleanly beneath the value so labels can never collide.
    if val_galley.size().x + sub_galley.size().x + 12.0 <= available_row_w {
        let mid_y = rect.bottom() - 19.0;
        card_painter.circle_filled(Pos2::new(left_x + 3.5, mid_y), 3.1, dot_color);
        card_painter.galley(
            Pos2::new(value_start_x, mid_y - val_galley.size().y * 0.5),
            val_galley,
            palette.text,
        );
        card_painter.galley(
            Pos2::new(
                right_x - sub_galley.size().x,
                mid_y - sub_galley.size().y * 0.5,
            ),
            sub_galley,
            palette.secondary,
        );
    } else {
        let val_y = rect.top() + 31.0;
        card_painter.circle_filled(Pos2::new(left_x + 3.5, val_y), 3.1, dot_color);
        card_painter.galley(
            Pos2::new(value_start_x, val_y - val_galley.size().y * 0.5),
            val_galley,
            palette.text,
        );
        card_painter.galley(
            Pos2::new(value_start_x, rect.bottom() - sub_galley.size().y - 5.5),
            sub_galley,
            palette.secondary,
        );
    }
}

fn section_title(ui: &mut egui::Ui, text: &str, palette: &Palette) {
    ui.label(label(text, 9.5, palette.muted).strong());
    ui.add_space(5.0);
    ui.painter().line_segment(
        [
            Pos2::new(ui.cursor().left(), ui.cursor().top()),
            Pos2::new(ui.max_rect().right(), ui.cursor().top()),
        ],
        Stroke::new(1.0, palette.border),
    );
}

fn detail_row(ui: &mut egui::Ui, name: &str, value: &str, palette: &Palette) {
    ui.horizontal(|ui| {
        ui.add(egui::Label::new(label(name, 11.5, palette.secondary)).extend());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add(egui::Label::new(label(value, 11.5, palette.text)).extend());
        });
    });
    ui.add_space(8.0);
}

fn dashed_line(ui: &mut egui::Ui, start: Pos2, end: Pos2, color: Color32, segment: f32) {
    let mut x = start.x;
    while x < end.x {
        ui.painter().line_segment(
            [
                Pos2::new(x, start.y),
                Pos2::new((x + segment).min(end.x), end.y),
            ],
            Stroke::new(1.0, color),
        );
        x += segment * 2.0;
    }
}

fn format_number(number: usize) -> String {
    let text = number.to_string();
    let mut output = String::new();
    for (index, character) in text.chars().enumerate() {
        if index > 0 && (text.len() - index) % 3 == 0 {
            output.push(',');
        }
        output.push(character);
    }
    output
}
