use crate::model::SequenceDocument;
use crate::recent::RecentFiles;
use eframe::egui;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const APP_ICON_PNG: &[u8] = include_bytes!("../assets/icon.png");

pub struct StudioApp {
    pub document: SequenceDocument,
    pub recent_files: RecentFiles,
    pub show_recent_files: bool,
    pub brand_icon: Option<egui::TextureHandle>,
    pub dark_mode: bool,
    pub selected: Option<usize>,
    pub selection_anchor: Option<usize>,
    pub hovered_base: Option<usize>,
    pub view_start: f32,
    pub bases_per_view: f32,
    pub multi_line_view: bool,
    pub line_height: f32,
    pub bases_per_line: usize,
    pub y_scale: f32,
    pub auto_y_scale: bool,
    pub scroll_to_selected: bool,
    pub multiline_dragging: bool,
    pub visible_channels: [bool; 4],
    pub show_peak_fills: bool,
    pub search_query: String,
    pub search_matches: Vec<usize>,
    pub active_match: Option<usize>,
    pub command_open: bool,
    pub show_shortcuts: bool,
    pub focus_search: bool,
    pub search_id: Option<egui::Id>,
    pub copy_text_queue: Option<String>,
    pub status: String,
    pub error_message: Option<String>,
    pub last_plot_rect: Option<egui::Rect>,
    pending_png_path: Option<PathBuf>,
    pending_png_requested: bool,
    screenshot_path: Option<PathBuf>,
    screenshot_requested: bool,
    screenshot_saved: bool,
    screenshot_frames: u32,
    startup: std::time::Instant,
}

impl StudioApp {
    pub fn new(cc: &eframe::CreationContext<'_>, screenshot_path: Option<PathBuf>) -> Self {
        let mut fonts = egui::FontDefinitions::default();
        if cfg!(target_os = "macos") {
            for path in [
                "/System/Library/Fonts/SFNSMono.ttf",
                "/System/Library/Fonts/Supplemental/Menlo.ttc",
            ] {
                if let Ok(data) = std::fs::read(path) {
                    fonts.font_data.insert(
                        "system_mono".to_owned(),
                        std::sync::Arc::new(egui::FontData::from_owned(data)),
                    );
                    fonts
                        .families
                        .entry(egui::FontFamily::Monospace)
                        .or_default()
                        .insert(0, "system_mono".to_owned());
                    break;
                }
            }
        }
        cc.egui_ctx.set_fonts(fonts);
        let mut visuals = egui::Visuals::light();
        visuals.widgets.noninteractive.fg_stroke.color = egui::Color32::from_rgb(70, 82, 96);
        visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(239, 243, 249);
        visuals.widgets.inactive.fg_stroke.color = egui::Color32::from_rgb(66, 79, 95);
        visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(229, 237, 251);
        visuals.widgets.hovered.fg_stroke.color = egui::Color32::from_rgb(43, 82, 145);
        visuals.widgets.active.bg_fill = egui::Color32::from_rgb(215, 228, 252);
        visuals.selection.bg_fill = egui::Color32::from_rgb(46, 105, 207);
        visuals.hyperlink_color = egui::Color32::from_rgb(43, 106, 214);
        visuals.window_corner_radius = egui::CornerRadius::same(11);
        visuals.window_shadow = egui::Shadow::NONE;
        cc.egui_ctx.set_visuals(visuals);
        cc.egui_ctx.style_mut(|style| {
            style.spacing.item_spacing = egui::Vec2::new(7.0, 7.0);
            style.spacing.button_padding = egui::Vec2::new(9.0, 5.0);
            style.spacing.interact_size.y = 28.0;
        });
        let brand_icon = load_brand_texture(&cc.egui_ctx);
        let recent_files = RecentFiles::load_default();
        let document = SequenceDocument::demo("Practice read 07", 760, 0x4f1a_7c21);
        let bases_per_view = 64.0_f32.min(document.len() as f32);
        let view_start = (7.0_f32).max(0.0);
        Self {
            document,
            recent_files,
            show_recent_files: false,
            brand_icon,
            dark_mode: false,
            selected: Some(81),
            selection_anchor: Some(73),
            hovered_base: None,
            view_start,
            bases_per_view,
            multi_line_view: true,
            line_height: 148.0,
            bases_per_line: 64,
            y_scale: 1.0,
            auto_y_scale: true,
            scroll_to_selected: false,
            multiline_dragging: false,
            visible_channels: [true; 4],
            show_peak_fills: true,
            search_query: String::new(),
            search_matches: Vec::new(),
            active_match: None,
            command_open: false,
            show_shortcuts: false,
            focus_search: false,
            search_id: None,
            copy_text_queue: None,
            status: "Multi-line view · scroll vertically through wrapped chromatogram rows · drag across peaks to select"
                .to_owned(),
            error_message: None,
            last_plot_rect: None,
            pending_png_path: None,
            pending_png_requested: false,
            screenshot_path,
            screenshot_requested: false,
            screenshot_saved: false,
            screenshot_frames: 0,
            startup: std::time::Instant::now(),
        }
    }

    pub fn visible_range(&self) -> Range<usize> {
        let start = self.view_start.floor().max(0.0) as usize;
        let end = (self.view_start + self.bases_per_view)
            .ceil()
            .min(self.document.len() as f32) as usize;
        start.min(self.document.len())..end.max(start).min(self.document.len())
    }

    pub fn fit_view(&mut self) {
        self.multi_line_view = false;
        self.view_start = 0.0;
        self.bases_per_view = self.document.len().max(1) as f32;
        self.status = "Single-line overview · entire read fitted to the window".to_owned();
    }

    pub fn toggle_multi_line(&mut self) {
        self.multi_line_view = !self.multi_line_view;
        if self.multi_line_view {
            self.bases_per_line = (self.bases_per_view.round() as usize).clamp(24, 120);
            self.scroll_to_selected = true;
            self.status = format!(
                "Multi-line view · {} bases per line · {:.0} px line height · scroll vertically",
                self.bases_per_line, self.line_height
            );
        } else {
            self.bases_per_view = self.bases_per_line as f32;
            self.center_selected();
            self.status = "Single-line horizontal chromatogram view".to_owned();
        }
    }

    pub fn set_line_height(&mut self, height: f32) {
        self.line_height = height.clamp(92.0, 280.0);
    }

    pub fn set_bases_per_line(&mut self, count: usize) {
        self.bases_per_line = count.clamp(20, 140);
    }

    pub fn set_y_scale(&mut self, scale: f32) {
        self.y_scale = scale.clamp(0.25, 12.0);
    }

    pub fn reset_y_scale(&mut self) {
        self.y_scale = 1.0;
        self.auto_y_scale = true;
        self.status = "Vertical peak scaling reset to Auto (outlier-resistant)".to_owned();
    }

    pub fn line_count(&self) -> usize {
        let per_line = self.bases_per_line.max(1);
        self.document.len().div_ceil(per_line).max(1)
    }

    pub fn line_range(&self, line_index: usize) -> Range<usize> {
        let per_line = self.bases_per_line.max(1);
        let start = (line_index * per_line).min(self.document.len());
        let end = (start + per_line).min(self.document.len());
        start..end
    }

    pub fn set_zoom(&mut self, mut bases_per_view: f32) {
        if self.multi_line_view {
            self.set_bases_per_line(bases_per_view.round() as usize);
            return;
        }
        let center = self.view_start + self.bases_per_view / 2.0;
        bases_per_view = bases_per_view.clamp(18.0, self.document.len().max(18) as f32);
        self.bases_per_view = bases_per_view;
        self.view_start = (center - bases_per_view / 2.0)
            .clamp(0.0, (self.document.len() as f32 - bases_per_view).max(0.0));
    }

    pub fn selection_range(&self) -> Option<Range<usize>> {
        let end_idx = self.selected?;
        if self.document.len() == 0 {
            return None;
        }
        let max_idx = self.document.len() - 1;
        let a = self.selection_anchor.unwrap_or(end_idx).min(max_idx);
        let b = end_idx.min(max_idx);
        Some(a.min(b)..(a.max(b) + 1))
    }

    pub fn select_base(&mut self, base: usize, center: bool) {
        let clamped = base.min(self.document.len().saturating_sub(1));
        self.selected = Some(clamped);
        self.selection_anchor = Some(clamped);
        if center {
            self.center_selected();
        } else {
            self.ensure_base_visible(clamped);
        }
    }

    pub fn extend_selection_to(&mut self, base: usize, ensure_visible: bool) {
        if self.document.len() == 0 {
            return;
        }
        let clamped = base.min(self.document.len() - 1);
        if self.selection_anchor.is_none() {
            self.selection_anchor = Some(self.selected.unwrap_or(clamped));
        }
        self.selected = Some(clamped);
        if ensure_visible {
            self.ensure_base_visible(clamped);
        }
        if let Some(range) = self.selection_range() {
            let count = range.end - range.start;
            if count > 1 {
                self.status = format!(
                    "Selected {count} adjacent bases ({}–{}) · press ⌘C to copy",
                    range.start + 1,
                    range.end
                );
            } else {
                self.status = format!(
                    "Base {} ({}) selected",
                    clamped + 1,
                    self.document.sequence[clamped] as char
                );
            }
        }
    }

    pub fn select_range(&mut self, start: usize, len: usize, center: bool) {
        if self.document.len() == 0 || len == 0 {
            return;
        }
        let max_idx = self.document.len() - 1;
        let a = start.min(max_idx);
        let b = (start + len - 1).min(max_idx);
        self.selection_anchor = Some(a);
        self.selected = Some(b);
        if center {
            self.scroll_to_selected = true;
            let mid = (a + b) as f32 * 0.5;
            if self.bases_per_view >= self.document.len() as f32 {
                self.bases_per_view = (self.document.len() as f32 / 3.0).clamp(36.0, 96.0);
            }
            self.view_start = (mid + 0.5 - self.bases_per_view / 2.0).clamp(
                0.0,
                (self.document.len() as f32 - self.bases_per_view).max(0.0),
            );
        }
    }

    pub fn select_all(&mut self) {
        if self.document.len() == 0 {
            return;
        }
        self.selection_anchor = Some(0);
        self.selected = Some(self.document.len() - 1);
        self.status = format!(
            "Selected all {} bases · press ⌘C to copy",
            self.document.len()
        );
    }

    fn ensure_base_visible(&mut self, base: usize) {
        if self.multi_line_view {
            self.scroll_to_selected = true;
            return;
        }
        if (base as f32) < self.view_start {
            self.view_start = (base as f32 - 2.0).max(0.0);
        } else if (base as f32) > self.view_start + self.bases_per_view - 1.5 {
            self.view_start = (base as f32 - self.bases_per_view + 3.0).clamp(
                0.0,
                (self.document.len() as f32 - self.bases_per_view).max(0.0),
            );
        }
    }

    pub fn center_selected(&mut self) {
        if self.multi_line_view {
            self.scroll_to_selected = true;
        }
        if let Some(range) = self.selection_range() {
            if self.bases_per_view >= self.document.len() as f32 {
                self.bases_per_view = (self.document.len() as f32 / 3.0).clamp(36.0, 96.0);
            }
            let mid = (range.start + range.end.saturating_sub(1)) as f32 * 0.5;
            self.view_start = (mid + 0.5 - self.bases_per_view / 2.0).clamp(
                0.0,
                (self.document.len() as f32 - self.bases_per_view).max(0.0),
            );
        }
    }

    pub fn update_search(&mut self) {
        self.search_matches.clear();
        self.active_match = None;
        let query = self
            .search_query
            .as_bytes()
            .iter()
            .map(|base| base.to_ascii_uppercase())
            .collect::<Vec<_>>();
        if query.is_empty() {
            return;
        }
        self.document
            .sequence
            .windows(query.len())
            .enumerate()
            .for_each(|(index, window)| {
                if window == query {
                    self.search_matches.push(index);
                }
            });
        if !self.search_matches.is_empty() {
            self.active_match = Some(0);
            if let Some(&index) = self.search_matches.first() {
                self.select_range(index, query.len(), true);
            }
        }
        self.status = match self.search_matches.len() {
            0 => format!("No match for {}", self.search_query),
            1 => "1 sequence match selected".to_owned(),
            count => format!("{count} sequence matches · first match selected"),
        };
    }

    pub fn search_next(&mut self) {
        if self.search_matches.is_empty() {
            return;
        }
        let next = self
            .active_match
            .map(|active| (active + 1) % self.search_matches.len())
            .unwrap_or(0);
        self.active_match = Some(next);
        let base = self.search_matches[next];
        let len = self.search_query.trim().len().max(1);
        self.select_range(base, len, true);
        self.status = format!(
            "Match {} of {} · bases {}–{}",
            next + 1,
            self.search_matches.len(),
            base + 1,
            base + len
        );
    }

    pub fn edit_selected(&mut self, base: u8) {
        if let Some(index) = self.selected {
            self.document.set_base(index, base);
            self.status = format!(
                "Base {} changed to {} · raw trace unchanged",
                index + 1,
                base as char
            );
        }
    }

    pub fn reverse_complement(&mut self) {
        let old_len = self.document.len();
        self.document.reverse_complement();
        self.selected = self.selected.map(|index| old_len.saturating_sub(index + 1));
        self.selection_anchor = self
            .selection_anchor
            .map(|index| old_len.saturating_sub(index + 1));
        self.view_start = 0.0;
        self.update_search();
        self.status =
            "Reverse complement applied · bases, qualities, and trace reversed".to_owned();
    }

    pub fn trim_to_quality(&mut self) {
        if self.document.qualities.is_empty() {
            self.error_message = Some("This sequence has no quality scores to trim.".to_owned());
            return;
        }
        let start = self
            .document
            .qualities
            .iter()
            .position(|&q| q >= 20)
            .unwrap_or(0);
        let end = self
            .document
            .qualities
            .iter()
            .rposition(|&q| q >= 20)
            .map(|index| index + 1)
            .unwrap_or(start);
        if end <= start {
            self.error_message = Some("No bases meet the Q20 threshold.".to_owned());
            return;
        }
        self.select_range(start, end - start, false);
        self.bases_per_view =
            ((end - start) as f32).clamp(18.0, self.document.len().max(18) as f32);
        self.view_start = start as f32;
        self.status = format!(
            "Q20 high-quality region selected: bases {}–{} ({} bp)",
            start + 1,
            end,
            end - start
        );
        self.error_message = None;
    }

    pub fn load_demo(&mut self) {
        self.document = SequenceDocument::demo("Practice read 07", 760, 0x4f1a_7c21);
        self.selection_anchor = Some(73);
        self.selected = Some(81);
        self.search_query.clear();
        self.search_matches.clear();
        self.active_match = None;
        self.error_message = None;
        self.bases_per_view = 64.0_f32.min(self.document.len() as f32);
        self.view_start = (77.0 - self.bases_per_view / 2.0).max(0.0);
        self.scroll_to_selected = true;
        self.status =
            "9 adjacent bases selected (74–82) · drag across peaks or letters to select".to_owned();
    }

    fn set_document(&mut self, document: SequenceDocument) {
        self.status = document.source.status().to_owned();
        self.document = document;
        self.selected = Some(0);
        self.selection_anchor = Some(0);
        self.y_scale = 1.0;
        self.search_query.clear();
        self.search_matches.clear();
        self.active_match = None;
        self.error_message = None;
        self.bases_per_view = 64.0_f32.min(self.document.len().max(1) as f32);
        self.view_start = 0.0;
        self.scroll_to_selected = true;
    }

    pub fn open_dialog(&mut self) {
        let mut dialog = rfd::FileDialog::new()
            .set_title("Open sequence")
            .add_filter(
                "Sequences",
                &[
                    "ab1", "abi", "scf", "fa", "fasta", "fastq", "fq", "seq", "txt",
                ],
            );
        if let Some(last_parent) = self
            .recent_files
            .entries()
            .first()
            .and_then(|path| path.parent())
            .filter(|dir| dir.is_dir())
        {
            dialog = dialog.set_directory(last_parent);
        }
        let path = dialog.pick_file();
        if let Some(path) = path {
            self.open_file(&path);
        }
    }

    pub fn open_file(&mut self, path: &Path) {
        match crate::format::open_path(path) {
            Ok(document) => {
                self.recent_files.record(path);
                self.show_recent_files = false;
                self.set_document(document);
            }
            Err(error) => {
                if !path.exists() {
                    self.recent_files.remove(path);
                }
                self.error_message = Some(error.clone());
                self.status = "Could not open sequence".to_owned();
            }
        }
    }

    pub fn clear_recent_files(&mut self) {
        self.recent_files.clear();
        self.status = "Cleared recently opened files list".to_owned();
    }

    pub fn copy_selection_or_sequence(&mut self) {
        if let Some(range) = self.selection_range() {
            let count = range.end - range.start;
            if count > 1 {
                self.copy_text_queue = Some(self.document.slice_string(range.clone()));
                self.status = format!(
                    "Copied {count} selected bases ({}–{}) to clipboard",
                    range.start + 1,
                    range.end
                );
                return;
            }
        }
        self.copy_full_sequence();
    }

    pub fn copy_full_sequence(&mut self) {
        self.copy_text_queue = Some(self.document.sequence_string());
        self.status = format!(
            "Copied full read ({} bases) to clipboard",
            self.document.len()
        );
    }

    pub fn export_dialog(&mut self) {
        let path = rfd::FileDialog::new()
            .set_title("Export sequence")
            .set_file_name(format!("{}.fasta", self.document.name))
            .add_filter("FASTA sequence", &["fasta"])
            .add_filter("Base calls (CSV)", &["csv"])
            .add_filter("Window image (PNG)", &["png"])
            .save_file();
        if let Some(path) = path {
            let is_png = path
                .extension()
                .and_then(|value| value.to_str())
                .is_some_and(|value| value.eq_ignore_ascii_case("png"));
            if is_png {
                self.pending_png_path = Some(path);
                self.pending_png_requested = false;
                self.status = "Preparing the window image…".to_owned();
                return;
            }
            let is_csv = path
                .extension()
                .and_then(|value| value.to_str())
                .is_some_and(|value| value.eq_ignore_ascii_case("csv"));
            let contents = if is_csv {
                self.document.csv()
            } else {
                self.document.fasta()
            };
            match std::fs::write(&path, contents) {
                Ok(()) => {
                    self.status = format!(
                        "Exported {} to {}",
                        if is_csv { "base calls" } else { "FASTA" },
                        path.display()
                    );
                    self.error_message = None;
                }
                Err(error) => self.error_message = Some(format!("Export failed: {error}")),
            }
        }
    }

    fn handle_input(&mut self, ctx: &egui::Context) {
        let (command, shift) = ctx.input(|input| (input.modifiers.command, input.modifiers.shift));
        let search_has_focus = self
            .search_id
            .is_some_and(|id| ctx.memory(|memory| memory.has_focus(id)));
        let (
            open,
            open_recent,
            export,
            reverse,
            search,
            palette,
            toggle_multiline,
            select_all,
            escape,
        ) = ctx.input_mut(|input| {
            (
                input.consume_key(egui::Modifiers::COMMAND, egui::Key::O),
                input.consume_key(
                    egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
                    egui::Key::O,
                ),
                input.consume_key(egui::Modifiers::COMMAND, egui::Key::E),
                input.consume_key(egui::Modifiers::COMMAND, egui::Key::R),
                input.consume_key(egui::Modifiers::COMMAND, egui::Key::F),
                input.consume_key(egui::Modifiers::COMMAND, egui::Key::K),
                input.consume_key(egui::Modifiers::COMMAND, egui::Key::M),
                if search_has_focus {
                    false
                } else {
                    input.consume_key(egui::Modifiers::COMMAND, egui::Key::A)
                },
                input.consume_key(egui::Modifiers::NONE, egui::Key::Escape),
            )
        });
        let (left, right, up, down, shift_left, shift_right, shift_up, shift_down_key, enter) = ctx
            .input_mut(|input| {
                if input.focused && !search_has_focus {
                    (
                        false, false, false, false, false, false, false, false, false,
                    )
                } else if search_has_focus {
                    (
                        false,
                        false,
                        false,
                        false,
                        false,
                        false,
                        false,
                        false,
                        input.consume_key(egui::Modifiers::NONE, egui::Key::Enter),
                    )
                } else {
                    (
                        input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowLeft),
                        input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight),
                        input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp),
                        input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown),
                        input.consume_key(egui::Modifiers::SHIFT, egui::Key::ArrowLeft),
                        input.consume_key(egui::Modifiers::SHIFT, egui::Key::ArrowRight),
                        input.consume_key(egui::Modifiers::SHIFT, egui::Key::ArrowUp),
                        input.consume_key(egui::Modifiers::SHIFT, egui::Key::ArrowDown),
                        input.consume_key(egui::Modifiers::NONE, egui::Key::Enter),
                    )
                }
            });
        let dropped_path = ctx.input(|input| {
            input
                .raw
                .dropped_files
                .iter()
                .find_map(|file| file.path.clone())
        });
        if let Some(path) = dropped_path {
            self.open_file(&path);
        }
        if open_recent {
            self.show_recent_files = !self.show_recent_files;
        } else if open {
            self.open_dialog();
        }
        if export {
            self.export_dialog();
        }
        if reverse {
            self.reverse_complement();
        }
        if toggle_multiline {
            self.toggle_multi_line();
        }
        if select_all {
            self.select_all();
        }
        if search || self.focus_search {
            self.focus_search = false;
            if let Some(id) = self.search_id {
                ctx.memory_mut(|memory| memory.request_focus(id));
            }
            self.status = "Type in the sequence search field".to_owned();
        }
        if palette {
            self.command_open = true;
        }
        if escape {
            if self.command_open || self.show_shortcuts || self.show_recent_files {
                self.command_open = false;
                self.show_shortcuts = false;
                self.show_recent_files = false;
            } else if let Some(sel) = self.selected {
                self.selection_anchor = Some(sel);
            }
        }
        let line_step = self.bases_per_line.max(1);
        if !command && shift_left {
            let next = self.selected.unwrap_or(0).saturating_sub(1);
            self.extend_selection_to(next, true);
        } else if !command && shift_right {
            let next = (self.selected.unwrap_or(0) + 1).min(self.document.len().saturating_sub(1));
            self.extend_selection_to(next, true);
        } else if !command && self.multi_line_view && shift_up {
            let next = self.selected.unwrap_or(0).saturating_sub(line_step);
            self.extend_selection_to(next, true);
        } else if !command && self.multi_line_view && shift_down_key {
            let next =
                (self.selected.unwrap_or(0) + line_step).min(self.document.len().saturating_sub(1));
            self.extend_selection_to(next, true);
        } else if !command && !shift && left {
            let base = if let Some(range) = self.selection_range() {
                if range.end - range.start > 1 {
                    range.start
                } else {
                    self.selected.unwrap_or(0).saturating_sub(1)
                }
            } else {
                0
            };
            self.select_base(base, false);
        } else if !command && !shift && right {
            let base = if let Some(range) = self.selection_range() {
                if range.end - range.start > 1 {
                    range.end.saturating_sub(1)
                } else {
                    (self.selected.unwrap_or(0) + 1).min(self.document.len().saturating_sub(1))
                }
            } else {
                0
            };
            self.select_base(base, false);
        } else if !command && !shift && self.multi_line_view && up {
            let next = self.selected.unwrap_or(0).saturating_sub(line_step);
            self.select_base(next, false);
        } else if !command && !shift && self.multi_line_view && down {
            let next =
                (self.selected.unwrap_or(0) + line_step).min(self.document.len().saturating_sub(1));
            self.select_base(next, false);
        }
        if enter {
            self.search_next();
        }
    }

    fn handle_image_export(&mut self, ctx: &egui::Context) {
        if self.pending_png_path.is_some() && !self.pending_png_requested {
            self.pending_png_requested = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
        }
        let mut completed = None;
        ctx.input(|input| {
            for event in &input.events {
                if let egui::Event::Screenshot { image, .. } = event {
                    if let Some(path) = self.pending_png_path.take() {
                        completed = Some(match save_png(&path, image) {
                            Ok(()) => {
                                self.status = format!("Window image saved to {}", path.display());
                                None
                            }
                            Err(error) => Some(error),
                        });
                    }
                }
            }
        });
        if let Some(error) = completed.flatten() {
            self.error_message = Some(error);
        }
        if self.pending_png_path.is_none() {
            self.pending_png_requested = false;
        }
    }

    fn handle_screenshot(&mut self, ctx: &egui::Context) {
        if self.screenshot_path.is_none() || self.screenshot_saved {
            return;
        }
        self.screenshot_frames += 1;
        if self.screenshot_frames == 112 && !self.screenshot_requested {
            self.screenshot_requested = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
        }
        if self.screenshot_frames >= 112 && !self.screenshot_saved {
            ctx.input(|input| {
                for event in &input.events {
                    if let egui::Event::Screenshot { image, .. } = event {
                        let path = self.screenshot_path.clone().unwrap();
                        match save_png(path.as_path(), image) {
                            Ok(()) => {
                                println!("Saved window screenshot to {}", path.display());
                                std::process::exit(0);
                            }
                            Err(error) => {
                                eprintln!("Could not save screenshot: {error}");
                                std::process::exit(1);
                            }
                        }
                    }
                }
            });
        }
        if self.screenshot_frames > 300 || self.startup.elapsed() > Duration::from_secs(20) {
            eprintln!("Timed out waiting for a window screenshot");
            std::process::exit(1);
        }
    }
}

impl eframe::App for StudioApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let search_has_focus = self
            .search_id
            .is_some_and(|id| ctx.memory(|memory| memory.has_focus(id)));
        let copy = if search_has_focus {
            false
        } else {
            ctx.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::C))
        };
        self.handle_input(ctx);
        if copy {
            self.copy_selection_or_sequence();
        }
        if let Some(text) = self.copy_text_queue.take() {
            ctx.copy_text(text);
        }
        let visuals = if self.dark_mode {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        ctx.set_visuals(visuals);
        self.draw(ctx);
        self.handle_image_export(ctx);
        self.handle_screenshot(ctx);
        if self.screenshot_path.is_some() && !self.screenshot_saved {
            ctx.request_repaint_after(Duration::from_millis(12));
        }
    }
}

fn save_png(path: &Path, image: &egui::ColorImage) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("Could not create the destination folder: {error}"))?;
    }
    let rgba = image
        .pixels
        .iter()
        .flat_map(|pixel| [pixel.r(), pixel.g(), pixel.b(), 255])
        .collect::<Vec<_>>();
    let buffer = image::RgbaImage::from_raw(image.width() as u32, image.height() as u32, rgba)
        .ok_or_else(|| "Invalid screenshot dimensions.".to_owned())?;
    buffer
        .save(path)
        .map_err(|error| format!("PNG encoding failed: {error}"))
}

fn load_brand_texture(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    let decoded = image::load_from_memory(APP_ICON_PNG).ok()?;
    let resized = decoded.resize_exact(128, 128, image::imageops::FilterType::Lanczos3);
    let rgba = resized.to_rgba8();
    let color_image = egui::ColorImage::from_rgba_unmultiplied([128, 128], rgba.as_raw());
    Some(ctx.load_texture(
        "seqfu_brand_icon",
        color_image,
        egui::TextureOptions::LINEAR,
    ))
}
