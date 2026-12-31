// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: MIT

pub mod buffer;
pub mod completion;
pub mod syntax;

pub use completion::{
    CompletionContext, CompletionItem, CompletionKind, CompletionProvider, CompletionRange,
    CompletionResult,
};

use crate::theme::Theme;
use crate::ui::badge::Badge;
use crate::ui::button::Button;
use crate::ui::context_menu::{try_context_menu_store, ContextMenuItem};
use crate::ui::text_input::{TextInput, TextInputAction};
use buffer::{CodeBuffer, TextPos};
use completion::{CompletionState, MAX_VISIBLE_ITEMS};
use gpui::prelude::FluentBuilder;
use gpui::{
    div, px, uniform_list, AnyElement, App, AppContext, Bounds, ClipboardItem, Context,
    ElementInputHandler, Entity, EntityInputHandler, FocusHandle, Focusable, FontWeight,
    InteractiveElement, IntoElement, KeyDownEvent, MouseButton, ParentElement, Pixels, Render,
    ScrollStrategy, SharedString, Styled, UTF16Selection, UniformListScrollHandle, Window,
};
use parking_lot::Mutex;
use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::ops::Range;
use std::sync::Arc;
use syntax::{token_color_for_theme, tokenize_line, Language, Token};

type SaveHandler = Arc<dyn Fn(&mut Window, &mut App) + Send + Sync>;

/// Multi-line GPUI code editor with line numbers, syntax highlighting, find/replace,
/// undo/redo, clipboard, selection, and IME support.
pub struct CodeEditor {
    focus_handle: FocusHandle,
    scroll_handle: UniformListScrollHandle,
    buffer: CodeBuffer,
    language: Language,
    read_only: bool,
    find_open: bool,
    find_input: Entity<TextInput>,
    replace_input: Entity<TextInput>,
    current_match: usize,
    marked_text: Option<String>,
    bounds_ref: Arc<Mutex<Option<Bounds<Pixels>>>>,
    token_cache: Mutex<HashMap<u64, Vec<Token>>>,
    is_dragging: bool,
    on_save: Option<SaveHandler>,
    completion_provider: Option<CompletionProvider>,
    completion_triggers: Vec<char>,
    completion: CompletionState,
    first_visible_line: Arc<Mutex<usize>>,
}

impl CodeEditor {
    pub fn new(content: &str, filename: &str, cx: &mut Context<Self>) -> Self {
        let ent_find = cx.entity().clone();
        let find_input = cx.new(|cx| {
            TextInput::new("Find...", cx)
                .compact()
                .with_left_icon("search")
                .with_on_event(move |action, _, cx| match action {
                    TextInputAction::Changed => {
                        ent_find.update(cx, |this, cx| {
                            this.current_match = 0;
                            cx.notify();
                        });
                    }
                    TextInputAction::Submit(_) => {
                        ent_find.update(cx, |this, cx| this.next_match(cx));
                    }
                    TextInputAction::Escape => {
                        ent_find.update(cx, |this, cx| {
                            this.find_open = false;
                            cx.notify();
                        });
                    }
                    _ => {}
                })
        });

        let ent_rep = cx.entity().clone();
        let replace_input = cx.new(|cx| {
            TextInput::new("Replace...", cx)
                .compact()
                .with_on_event(move |action, _, cx| {
                    if matches!(action, TextInputAction::Escape) {
                        ent_rep.update(cx, |this, cx| {
                            this.find_open = false;
                            cx.notify();
                        });
                    }
                })
        });

        Self {
            focus_handle: cx.focus_handle().tab_stop(true),
            scroll_handle: UniformListScrollHandle::new(),
            buffer: CodeBuffer::from_text(content),
            language: Language::from_filename(filename),
            read_only: false,
            find_open: false,
            find_input,
            replace_input,
            current_match: 0,
            marked_text: None,
            bounds_ref: Arc::new(Mutex::new(None)),
            token_cache: Mutex::new(HashMap::new()),
            is_dragging: false,
            on_save: None,
            completion_provider: None,
            completion_triggers: vec!['.'],
            completion: CompletionState::new(),
            first_visible_line: Arc::new(Mutex::new(0)),
        }
    }

    pub fn read_only(mut self, ro: bool) -> Self {
        self.read_only = ro;
        self
    }

    pub fn with_on_save(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + Send + Sync + 'static,
    ) -> Self {
        self.on_save = Some(Arc::new(handler));
        self
    }

    pub fn with_completion_provider(mut self, provider: CompletionProvider) -> Self {
        self.completion_provider = Some(provider);
        self
    }

    pub fn set_completion_provider(&mut self, provider: Option<CompletionProvider>) {
        self.completion_provider = provider;
        if self.completion_provider.is_none() {
            self.completion.close();
        }
    }

    pub fn with_completion_triggers(mut self, triggers: Vec<char>) -> Self {
        self.completion_triggers = triggers;
        self
    }

    pub fn content(&self) -> String {
        self.buffer.text()
    }

    pub fn is_dirty(&self) -> bool {
        self.buffer.is_dirty()
    }

    pub fn mark_saved(&mut self, cx: &mut Context<Self>) {
        self.buffer.mark_saved();
        cx.notify();
    }

    pub fn reset_content(&mut self, content: &str, cx: &mut Context<Self>) {
        self.buffer.reset(content);
        cx.notify();
    }

    pub fn scroll_to_line(&mut self, line: usize, cx: &mut Context<Self>) {
        let last = self.buffer.lines().len().saturating_sub(1);
        let target = line.min(last);
        self.buffer.set_cursor(TextPos::new(target, 0), false);
        self.scroll_handle
            .scroll_to_item(target, ScrollStrategy::Center);
        cx.notify();
    }

    pub fn set_language(&mut self, filename: &str, cx: &mut Context<Self>) {
        let lang = Language::from_filename(filename);
        if self.language != lang {
            self.language = lang;
            self.token_cache.lock().clear();
            cx.notify();
        }
    }

    fn col_from_x(&self, line: &str, x: Pixels, window: &Window) -> usize {
        if line.is_empty() {
            return 0;
        }
        let Some(bounds) = *self.bounds_ref.lock() else {
            return line.chars().count();
        };
        // 8px horizontal padding (px_2) + 42px line number gutter + 12px gap (gap_3)
        let rel_x = (x - bounds.origin.x - px(62.0)).max(px(0.0));
        let run = gpui::TextRun {
            len: line.len(),
            font: gpui::font("FiraCode Nerd Font"),
            color: gpui::rgb(0xffffff).into(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let shaped = window.text_system().shape_line(
            SharedString::from(line.to_string()),
            px(12.0),
            &[run],
            None,
        );
        let byte_idx = shaped.closest_index_for_x(rel_x).min(line.len());
        let mut safe_byte = byte_idx;
        while safe_byte > 0 && !line.is_char_boundary(safe_byte) {
            safe_byte -= 1;
        }
        line[..safe_byte].chars().count()
    }

    fn x_for_col(&self, line: &str, col: usize, window: &Window) -> Pixels {
        let base = px(62.0);
        if line.is_empty() || col == 0 {
            return base;
        }
        let byte_idx = line
            .char_indices()
            .nth(col)
            .map(|(i, _)| i)
            .unwrap_or(line.len());
        let run = gpui::TextRun {
            len: line.len(),
            font: gpui::font("FiraCode Nerd Font"),
            color: gpui::rgb(0xffffff).into(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let shaped = window.text_system().shape_line(
            SharedString::from(line.to_string()),
            px(12.0),
            &[run],
            None,
        );
        base + shaped.x_for_index(byte_idx)
    }

    fn cursor_byte_offset(&self) -> usize {
        let cursor = self.buffer.cursor();
        let lines = self.buffer.lines();
        let mut offset = 0usize;
        for line in lines.iter().take(cursor.line) {
            offset += line.len() + 1;
        }
        if let Some(cur_line) = lines.get(cursor.line) {
            let line_byte = cur_line
                .char_indices()
                .nth(cursor.col)
                .map(|(i, _)| i)
                .unwrap_or(cur_line.len());
            offset += line_byte;
        }
        offset
    }

    fn current_word_prefix(&self) -> (usize, usize, String) {
        let cursor = self.buffer.cursor();
        let Some(line) = self.buffer.lines().get(cursor.line) else {
            return (0, 0, String::new());
        };
        let chars: Vec<char> = line.chars().collect();
        let col = cursor.col.min(chars.len());
        let is_ident = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
        let mut start = col;
        while start > 0 && is_ident(chars[start - 1]) {
            start -= 1;
        }
        let mut end = col;
        while end < chars.len() && is_ident(chars[end]) {
            end += 1;
        }
        let prefix: String = chars[start..col].iter().collect();
        (start, end, prefix)
    }

    fn trigger_completion(
        &mut self,
        trigger: Option<char>,
        explicit: bool,
        cx: &mut Context<Self>,
    ) {
        if self.read_only {
            self.completion.close();
            return;
        }
        let Some(provider) = self.completion_provider.clone() else {
            return;
        };
        let cursor = self.buffer.cursor();
        let (start_col, end_col, prefix) = self.current_word_prefix();
        if !explicit && trigger.is_none() && prefix.is_empty() {
            self.completion.close();
            cx.notify();
            return;
        }

        // Monaco client-side re-filter fast path when typing within the same word.
        if self.completion.is_open()
            && !explicit
            && trigger.is_none()
            && !self.completion.cached_incomplete()
            && self.completion.anchor_line() == cursor.line
            && self.completion.anchor_start_col() == start_col
        {
            self.completion.refilter(&prefix);
            cx.notify();
            return;
        }

        let text = self.buffer.text();
        let cursor_byte = self.cursor_byte_offset();
        let ctx = CompletionContext {
            text: &text,
            line: cursor.line,
            col: cursor.col,
            cursor_byte,
            prefix: &prefix,
            replace_start_col: start_col,
            replace_end_col: end_col,
            trigger,
            explicit,
        };
        let result = provider(&ctx);
        self.completion.open_with(cursor.line, start_col, &prefix, result);
        cx.notify();
    }

    fn accept_completion(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(item) = self.completion.accept_selected() else {
            return false;
        };
        let cursor = self.buffer.cursor();
        let line_len = self
            .buffer
            .lines()
            .get(cursor.line)
            .map(|l| l.chars().count())
            .unwrap_or(0);
        let (r_start, r_end) = if let Some(range) = item.replace_range {
            (range.start_col.min(line_len), range.end_col.min(line_len))
        } else {
            let (word_start, _, _) = self.current_word_prefix();
            (word_start.min(line_len), cursor.col.min(line_len))
        };
        self.buffer
            .replace_match(cursor.line, r_start, r_end, &item.insert_text);
        cx.notify();
        true
    }

    fn word_bounds_in_line(line: &str, col: usize) -> (usize, usize) {
        let chars: Vec<char> = line.chars().collect();
        let len = chars.len();
        if len == 0 {
            return (0, 0);
        }
        let is_word = |c: char| c.is_alphanumeric() || c == '_';
        let idx = col.min(len.saturating_sub(1));
        if !is_word(chars[idx]) {
            let mut start = idx;
            let mut end = idx + 1;
            while start > 0 && !is_word(chars[start - 1]) {
                start -= 1;
            }
            while end < len && !is_word(chars[end]) {
                end += 1;
            }
            return (start, end);
        }
        let mut start = idx;
        let mut end = idx + 1;
        while start > 0 && is_word(chars[start - 1]) {
            start -= 1;
        }
        while end < len && is_word(chars[end]) {
            end += 1;
        }
        (start, end)
    }

    fn current_matches(&self, cx: &App) -> Vec<(usize, usize, usize)> {
        let q = self.find_input.read(cx).value();
        self.buffer.find_matches(q, false)
    }

    fn next_match(&mut self, cx: &mut Context<Self>) {
        let matches = self.current_matches(cx);
        if matches.is_empty() {
            return;
        }
        self.current_match = (self.current_match + 1) % matches.len();
        let (line, col, _) = matches[self.current_match];
        self.buffer.set_cursor(TextPos::new(line, col), false);
        self.scroll_handle
            .scroll_to_item(line, ScrollStrategy::Center);
        cx.notify();
    }

    fn prev_match(&mut self, cx: &mut Context<Self>) {
        let matches = self.current_matches(cx);
        if matches.is_empty() {
            return;
        }
        self.current_match = if self.current_match == 0 {
            matches.len() - 1
        } else {
            self.current_match - 1
        };
        let (line, col, _) = matches[self.current_match];
        self.buffer.set_cursor(TextPos::new(line, col), false);
        self.scroll_handle
            .scroll_to_item(line, ScrollStrategy::Center);
        cx.notify();
    }

    fn replace_current(&mut self, cx: &mut Context<Self>) {
        if self.read_only {
            return;
        }
        let matches = self.current_matches(cx);
        if matches.is_empty() {
            return;
        }
        let idx = self.current_match.min(matches.len() - 1);
        let (line, c0, c1) = matches[idx];
        let rep = self.replace_input.read(cx).value().to_string();
        self.buffer.replace_match(line, c0, c1, &rep);
        cx.notify();
    }

    fn replace_all(&mut self, cx: &mut Context<Self>) {
        if self.read_only {
            return;
        }
        let q = self.find_input.read(cx).value().to_string();
        let rep = self.replace_input.read(cx).value().to_string();
        if self.buffer.replace_all(&q, &rep, false) > 0 {
            self.current_match = 0;
            cx.notify();
        }
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        let ctrl = event.keystroke.modifiers.control || event.keystroke.modifiers.platform;
        let shift = event.keystroke.modifiers.shift;

        if ctrl {
            match key {
                "space" => {
                    self.trigger_completion(None, true, cx);
                    cx.stop_propagation();
                    return;
                }
                "s" => {
                    if let Some(cb) = &self.on_save {
                        let cb = cb.clone();
                        cb(window, cx);
                        cx.stop_propagation();
                        return;
                    }
                }
                "f" if !shift => {
                    self.find_open = !self.find_open;
                    if self.find_open {
                        let fh = self.find_input.read(cx).focus_handle(cx);
                        window.focus(&fh, cx);
                    }
                    cx.notify();
                    cx.stop_propagation();
                    return;
                }
                "a" => {
                    self.buffer.select_all();
                    cx.notify();
                    cx.stop_propagation();
                    return;
                }
                "c" => {
                    if let Some(sel) = self.buffer.selected_text() {
                        cx.write_to_clipboard(ClipboardItem::new_string(sel));
                    }
                    cx.stop_propagation();
                    return;
                }
                "x" => {
                    if let Some(sel) = self.buffer.selected_text() {
                        cx.write_to_clipboard(ClipboardItem::new_string(sel));
                        if !self.read_only {
                            self.buffer.backspace();
                            cx.notify();
                        }
                    }
                    cx.stop_propagation();
                    return;
                }
                "v" => {
                    if !self.read_only {
                        if let Some(text) = cx.read_from_clipboard().and_then(|i| i.text()) {
                            self.buffer.insert_text(&text);
                            cx.notify();
                        }
                    }
                    cx.stop_propagation();
                    return;
                }
                "z" | "Z" => {
                    if !self.read_only {
                        let changed = if shift {
                            self.buffer.redo()
                        } else {
                            self.buffer.undo()
                        };
                        if changed {
                            cx.notify();
                        }
                    }
                    cx.stop_propagation();
                    return;
                }
                "y" => {
                    if !self.read_only && self.buffer.redo() {
                        cx.notify();
                    }
                    cx.stop_propagation();
                    return;
                }
                _ => {}
            }
        }

        if self.completion.is_open() {
            match key {
                "up" => {
                    self.completion.move_selection(-1);
                    cx.notify();
                    cx.stop_propagation();
                    return;
                }
                "down" => {
                    self.completion.move_selection(1);
                    cx.notify();
                    cx.stop_propagation();
                    return;
                }
                "tab" | "enter" => {
                    if self.accept_completion(cx) {
                        cx.stop_propagation();
                        return;
                    }
                }
                "escape" => {
                    self.completion.close();
                    cx.notify();
                    cx.stop_propagation();
                    return;
                }
                "left" | "right" | "home" | "end" | "pageup" | "pagedown" => {
                    self.completion.close();
                }
                _ => {}
            }
        }

        match key {
            "left" => {
                self.buffer.move_left(shift);
                cx.notify();
                cx.stop_propagation();
            }
            "right" => {
                self.buffer.move_right(shift);
                cx.notify();
                cx.stop_propagation();
            }
            "up" => {
                self.buffer.move_up(shift);
                self.scroll_handle
                    .scroll_to_item(self.buffer.cursor().line, ScrollStrategy::Center);
                cx.notify();
                cx.stop_propagation();
            }
            "down" => {
                self.buffer.move_down(shift);
                self.scroll_handle
                    .scroll_to_item(self.buffer.cursor().line, ScrollStrategy::Center);
                cx.notify();
                cx.stop_propagation();
            }
            "home" => {
                self.buffer.move_home(shift);
                cx.notify();
                cx.stop_propagation();
            }
            "end" => {
                self.buffer.move_end(shift);
                cx.notify();
                cx.stop_propagation();
            }
            "pageup" => {
                self.buffer.move_page_up(20, shift);
                self.scroll_handle
                    .scroll_to_item(self.buffer.cursor().line, ScrollStrategy::Center);
                cx.notify();
                cx.stop_propagation();
            }
            "pagedown" => {
                self.buffer.move_page_down(20, shift);
                self.scroll_handle
                    .scroll_to_item(self.buffer.cursor().line, ScrollStrategy::Center);
                cx.notify();
                cx.stop_propagation();
            }
            "backspace" if !self.read_only => {
                self.buffer.backspace();
                if self.completion.is_open() {
                    let cur = self.buffer.cursor();
                    if cur.line != self.completion.anchor_line()
                        || cur.col < self.completion.anchor_start_col()
                    {
                        self.completion.close();
                    } else {
                        self.trigger_completion(None, false, cx);
                    }
                }
                cx.notify();
                cx.stop_propagation();
            }
            "delete" if !self.read_only => {
                self.buffer.delete();
                cx.notify();
                cx.stop_propagation();
            }
            "enter" if !self.read_only && !ctrl => {
                self.buffer.insert_newline();
                self.scroll_handle
                    .scroll_to_item(self.buffer.cursor().line, ScrollStrategy::Center);
                cx.notify();
                cx.stop_propagation();
            }
            "tab" if !self.read_only => {
                self.buffer.insert_tab();
                cx.notify();
                cx.stop_propagation();
            }
            "escape" if self.find_open => {
                self.find_open = false;
                cx.notify();
                cx.stop_propagation();
            }
            _ => {}
        }
    }

    fn render_find_bar(&self, matches_len: usize, cx: &mut Context<Self>) -> impl IntoElement {
        let ent = cx.entity().clone();
        let ent_prev = ent.clone();
        let ent_next = ent.clone();
        let ent_rep = ent.clone();
        let ent_rep_all = ent.clone();
        let ent_close = ent;

        let match_label = if matches_len == 0 {
            "0/0".to_string()
        } else {
            format!("{}/{}", (self.current_match % matches_len) + 1, matches_len)
        };

        let c = Theme::active(cx).colors;
        div()
            .px_3()
            .py_1p5()
            .bg(c.bg_secondary)
            .border_b_1()
            .border_color(c.border_subtle)
            .flex()
            .items_center()
            .gap_2()
            .child(div().flex().w(px(200.0)).child(self.find_input.clone()))
            .child(
                div()
                    .text_xs()
                    .text_color(c.text_dim)
                    .min_w(px(36.0))
                    .child(match_label),
            )
            .child(
                Button::icon_only("ce-find-prev", "chevron-up").on_click(move |_, cx| {
                    ent_prev.update(cx, |this, cx| this.prev_match(cx));
                }),
            )
            .child(
                Button::icon_only("ce-find-next", "chevron-down").on_click(move |_, cx| {
                    ent_next.update(cx, |this, cx| this.next_match(cx));
                }),
            )
            .when(!self.read_only, |el| {
                el.child(div().flex().w(px(180.0)).child(self.replace_input.clone()))
                    .child(
                        Button::new("ce-replace-one", "Replace")
                            .ghost()
                            .on_click(move |_, cx| {
                                ent_rep.update(cx, |this, cx| this.replace_current(cx));
                            }),
                    )
                    .child(
                        Button::new("ce-replace-all", "All")
                            .ghost()
                            .on_click(move |_, cx| {
                                ent_rep_all.update(cx, |this, cx| this.replace_all(cx));
                            }),
                    )
            })
            .child(div().flex_1())
            .child(
                Button::icon_only("ce-find-close", "x").on_click(move |_, cx| {
                    ent_close.update(cx, |this, cx| {
                        this.find_open = false;
                        cx.notify();
                    });
                }),
            )
    }

    fn render_completion_popup(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !self.completion.is_open() {
            return None;
        }
        let filtered = self.completion.filtered();
        if filtered.is_empty() {
            return None;
        }

        let theme = Theme::active(cx);
        let c = theme.colors;
        let is_light = theme.is_light;
        let cursor = self.buffer.cursor();
        let cur_line = self
            .buffer
            .lines()
            .get(cursor.line)
            .map(String::as_str)
            .unwrap_or("");
        let first_visible = *self.first_visible_line.lock();
        let row_in_view = cursor.line.saturating_sub(first_visible);

        let visible_count = filtered.len().min(MAX_VISIBLE_ITEMS);
        let row_h = 24.0_f32;
        let footer_h = 22.0_f32;
        let popup_w = 360.0_f32;
        let popup_h = (visible_count as f32) * row_h + footer_h + 2.0;

        let anchor_x: f32 = self
            .x_for_col(cur_line, self.completion.anchor_start_col(), window)
            .into();
        let bounds = *self.bounds_ref.lock();
        let (left, top) = if let Some(b) = bounds {
            let editor_w: f32 = b.size.width.into();
            let editor_h: f32 = b.size.height.into();
            let clamped_x = anchor_x.clamp(8.0, (editor_w - popup_w - 8.0).max(8.0));
            let below_y = 8.0 + ((row_in_view + 1) as f32) * 20.0;
            let y = if below_y + popup_h > editor_h {
                (8.0 + (row_in_view as f32) * 20.0 - popup_h).max(4.0)
            } else {
                below_y
            };
            (clamped_x, y)
        } else {
            (anchor_x.max(8.0), 8.0 + ((row_in_view + 1) as f32) * 20.0)
        };

        let offset = self.completion.scroll_offset();
        let selected = self.completion.selected();
        let end = (offset + MAX_VISIBLE_ITEMS).min(filtered.len());
        let entity = cx.entity().clone();

        let rows: Vec<AnyElement> = (offset..end)
            .map(|idx| {
                let entry = &filtered[idx];
                let is_sel = idx == selected;
                let badge_color = gpui::rgb(entry.item.kind.badge_color(is_light));
                let badge_text = entry.item.kind.badge_label();
                let ent_click = entity.clone();

                // Build label spans with highlighted fuzzy-matched characters.
                let mut label_el = div()
                    .flex()
                    .items_center()
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .min_w_0();
                let chars: Vec<char> = entry.item.label.chars().collect();
                let mut i = 0usize;
                while i < chars.len() {
                    let is_match = entry.matched_indices.contains(&i);
                    let start = i;
                    i += 1;
                    while i < chars.len() && entry.matched_indices.contains(&i) == is_match {
                        i += 1;
                    }
                    let seg: String = chars[start..i].iter().collect();
                    if is_match {
                        label_el = label_el.child(
                            div()
                                .text_color(c.accent)
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(seg),
                        );
                    } else {
                        label_el = label_el.child(div().text_color(c.text_primary).child(seg));
                    }
                }

                div()
                    .id(SharedString::from(format!("ce-comp-{idx}")))
                    .h(px(row_h))
                    .w_full()
                    .px_2()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .cursor_pointer()
                    .when(is_sel, |el| el.bg(c.accent_bg))
                    .when(!is_sel, |el| el.hover(|s| s.bg(c.surface_hover)))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .min_w_0()
                            .flex_1()
                            .child(
                                div()
                                    .w(px(22.0))
                                    .h(px(16.0))
                                    .flex_shrink_0()
                                    .rounded_sm()
                                    .border_1()
                                    .border_color(badge_color)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(badge_color)
                                    .child(badge_text),
                            )
                            .child(label_el),
                    )
                    .when_some(entry.item.detail.clone(), |el, detail| {
                        el.child(
                            div()
                                .text_xs()
                                .text_color(c.text_dim)
                                .whitespace_nowrap()
                                .flex_shrink_0()
                                .child(detail),
                        )
                    })
                    .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                        cx.stop_propagation();
                        ent_click.update(cx, |this, cx| {
                            this.completion.select_index(idx);
                            this.accept_completion(cx);
                        });
                    })
                    .into_any_element()
            })
            .collect();

        Some(
            div()
                .id("code-editor-completion")
                .occlude()
                .absolute()
                .left(px(left))
                .top(px(top))
                .w(px(popup_w))
                .rounded_md()
                .border_1()
                .border_color(c.border_subtle)
                .bg(c.bg_secondary)
                .overflow_hidden()
                .flex()
                .flex_col()
                .on_mouse_down(MouseButton::Left, |_, _, cx| {
                    cx.stop_propagation();
                })
                .children(rows)
                .child(
                    div()
                        .h(px(footer_h))
                        .px_2()
                        .border_t_1()
                        .border_color(c.border_subtle)
                        .bg(c.bg_primary)
                        .flex()
                        .items_center()
                        .justify_between()
                        .text_xs()
                        .text_color(c.text_dim)
                        .child(format!("{}/{}", selected + 1, filtered.len()))
                        .child("Tab/Enter accept · Esc close"),
                )
                .into_any_element(),
        )
    }

    fn render_line_content(
        &self,
        line_idx: usize,
        line: &str,
        is_focused: bool,
        sel: Option<(TextPos, TextPos)>,
        c: &crate::theme::ui_theme::ThemeColors,
        is_light: bool,
    ) -> AnyElement {
        let tokens = {
            let mut hasher = DefaultHasher::new();
            line.hash(&mut hasher);
            (self.language as u8).hash(&mut hasher);
            let key = hasher.finish();
            let mut cache = self.token_cache.lock();
            if let Some(cached) = cache.get(&key) {
                cached.clone()
            } else {
                let computed = tokenize_line(line, self.language);
                if cache.len() >= 8192 {
                    cache.clear();
                }
                cache.insert(key, computed.clone());
                computed
            }
        };

        let cursor = self.buffer.cursor();
        let is_cursor_line = cursor.line == line_idx;
        let line_char_len = line.chars().count();
        let sel_range = sel.and_then(|(s, e)| {
            if line_idx < s.line || line_idx > e.line {
                None
            } else {
                let c0 = if line_idx == s.line { s.col } else { 0 };
                let c1 = if line_idx == e.line {
                    e.col
                } else {
                    line_char_len
                };
                Some((c0.min(line_char_len), c1.min(line_char_len)))
            }
        });

        // Selection line: preserve syntax colors while tinting selected slice with accent_bg.
        if let Some((c0, c1)) = sel_range {
            if tokens.is_empty() {
                return div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .child(div().bg(c.accent_bg).child(" "))
                    .into_any_element();
            }
            let mut children: Vec<AnyElement> = Vec::new();
            let mut pos = 0usize;
            for tok in tokens {
                let tok_chars: Vec<char> = tok.text.chars().collect();
                let tok_len = tok_chars.len();
                let tok_end = pos + tok_len;
                let color = gpui::rgb(token_color_for_theme(tok.kind, is_light));

                if tok_end <= c0 || pos >= c1 {
                    children.push(div().text_color(color).child(tok.text).into_any_element());
                } else {
                    let s_rel = c0.saturating_sub(pos).min(tok_len);
                    let e_rel = c1.saturating_sub(pos).min(tok_len);
                    if s_rel > 0 {
                        let before: String = tok_chars[..s_rel].iter().collect();
                        children.push(div().text_color(color).child(before).into_any_element());
                    }
                    if e_rel > s_rel {
                        let mid: String = tok_chars[s_rel..e_rel].iter().collect();
                        children.push(
                            div()
                                .bg(c.accent_bg)
                                .text_color(color)
                                .child(mid)
                                .into_any_element(),
                        );
                    }
                    if e_rel < tok_len {
                        let after: String = tok_chars[e_rel..].iter().collect();
                        children.push(div().text_color(color).child(after).into_any_element());
                    }
                }
                pos = tok_end;
            }
            if c0 == c1 {
                children.push(div().bg(c.accent_bg).child(" ").into_any_element());
            }
            return div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .whitespace_nowrap()
                .children(children)
                .into_any_element();
        }

        // Active cursor line: preserve syntax colors and split only at caret column.
        if is_focused && is_cursor_line {
            let col = cursor.col.min(line_char_len);
            let preedit = self.marked_text.clone();
            let mut children: Vec<AnyElement> = Vec::new();
            let mut pos = 0usize;
            let mut caret_inserted = false;

            let push_caret = |children: &mut Vec<AnyElement>| {
                if let Some(p) = &preedit {
                    children.push(
                        div()
                            .text_color(c.text_primary)
                            .underline()
                            .child(p.clone())
                            .into_any_element(),
                    );
                }
                children.push(div().w(px(1.5)).h(px(15.0)).bg(c.accent).into_any_element());
            };

            for tok in tokens {
                let tok_chars: Vec<char> = tok.text.chars().collect();
                let tok_len = tok_chars.len();
                let tok_end = pos + tok_len;
                let color = gpui::rgb(token_color_for_theme(tok.kind, is_light));

                if !caret_inserted && col >= pos && col < tok_end {
                    let split = col - pos;
                    if split > 0 {
                        let before: String = tok_chars[..split].iter().collect();
                        children.push(div().text_color(color).child(before).into_any_element());
                    }
                    push_caret(&mut children);
                    caret_inserted = true;
                    let after: String = tok_chars[split..].iter().collect();
                    if !after.is_empty() {
                        children.push(div().text_color(color).child(after).into_any_element());
                    }
                } else {
                    children.push(div().text_color(color).child(tok.text).into_any_element());
                }
                pos = tok_end;
            }
            if !caret_inserted {
                push_caret(&mut children);
            }
            return div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .whitespace_nowrap()
                .children(children)
                .into_any_element();
        }

        if tokens.is_empty() {
            return div().flex_1().min_w_0().child(" ").into_any_element();
        }
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .whitespace_nowrap()
            .children(tokens.into_iter().map(|tok| {
                div()
                    .text_color(gpui::rgb(token_color_for_theme(tok.kind, is_light)))
                    .child(tok.text)
            }))
            .into_any_element()
    }
}

impl Focusable for CodeEditor {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl EntityInputHandler for CodeEditor {
    fn text_for_range(
        &mut self,
        _range_utf16: Range<usize>,
        _adjusted_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        self.marked_text.clone()
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: 0..0,
            reversed: false,
        })
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.marked_text
            .as_ref()
            .map(|t| 0..t.encode_utf16().count())
    }

    fn unmark_text(&mut self, _window: &mut Window, _cx: &mut Context<Self>) {
        self.marked_text = None;
    }

    fn replace_text_in_range(
        &mut self,
        _range_utf16: Option<Range<usize>>,
        new_text: &str,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.marked_text = None;
        if !self.read_only && !new_text.is_empty() {
            self.buffer.insert_text(new_text);
            if new_text.chars().count() == 1 {
                if let Some(ch) = new_text.chars().next() {
                    if self.completion_triggers.contains(&ch) {
                        self.trigger_completion(Some(ch), false, cx);
                    } else if ch.is_alphanumeric() || ch == '_' || ch == '$' {
                        self.trigger_completion(None, false, cx);
                    } else {
                        self.completion.close();
                    }
                }
            } else {
                self.completion.close();
            }
            cx.notify();
        }
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        _range_utf16: Option<Range<usize>>,
        new_text: &str,
        _new_selected_range_utf16: Option<Range<usize>>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.marked_text = if new_text.is_empty() {
            None
        } else {
            Some(new_text.to_string())
        };
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        _range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        self.bounds_ref.lock().or(Some(bounds))
    }

    fn character_index_for_point(
        &mut self,
        _point: gpui::Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        None
    }
}

impl Render for CodeEditor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::active(cx).colors;
        let is_focused = self.focus_handle.is_focused(window);
        let focus_handle = self.focus_handle.clone();
        let entity = cx.entity().clone();
        let bounds_ref = self.bounds_ref.clone();
        let first_visible_line = self.first_visible_line.clone();
        let cursor = self.buffer.cursor();
        let total_lines = self.buffer.lines().len();
        let matches = if self.find_open {
            self.current_matches(cx)
        } else {
            Vec::new()
        };
        let matches_len = matches.len();
        let matches = Arc::new(matches);

        div()
            .flex_1()
            .min_h_0()
            .w_full()
            .flex()
            .flex_col()
            .rounded_lg()
            .border_1()
            .border_color(if is_focused {
                c.border_focus
            } else {
                c.border_subtle
            })
            .bg(c.bg_primary)
            .overflow_hidden()
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::on_key_down))
            .when(self.find_open, |el| el.child(self.render_find_bar(matches_len, cx)))
            .child(
                div()
                    .id("code-editor-scroll")
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .cursor_text()
                    .py_2()
                    .font_family("FiraCode Nerd Font")
                    .text_xs()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _ev: &gpui::MouseDownEvent, window, cx| {
                            window.focus(&this.focus_handle, cx);
                            let last_line = this.buffer.lines().len().saturating_sub(1);
                            let last_col = this
                                .buffer
                                .lines()
                                .get(last_line)
                                .map(|l| l.chars().count())
                                .unwrap_or(0);
                            this.buffer.set_cursor(TextPos::new(last_line, last_col), false);
                            this.is_dragging = false;
                            this.completion.close();
                            cx.notify();
                        }),
                    )
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(|this, _ev: &gpui::MouseUpEvent, _window, _cx| {
                            this.is_dragging = false;
                        }),
                    )
                    .on_mouse_up_out(
                        MouseButton::Left,
                        cx.listener(|this, _ev: &gpui::MouseUpEvent, _window, _cx| {
                            this.is_dragging = false;
                        }),
                    )
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(|this, ev: &gpui::MouseDownEvent, window, cx| {
                            window.focus(&this.focus_handle, cx);
                            cx.stop_propagation();
                            let Some(store) = try_context_menu_store(cx) else {
                                return;
                            };
                            let has_sel = this.buffer.selected_text().is_some();
                            let read_only = this.read_only;
                            let non_empty = this
                                .buffer
                                .lines()
                                .iter()
                                .any(|l| !l.is_empty())
                                || this.buffer.lines().len() > 1;
                            let ent = cx.entity().clone();
                            let mut items = Vec::new();

                            if !read_only && has_sel {
                                let ent_cut = ent.clone();
                                items.push(
                                    ContextMenuItem::new("ce-cut", "Cut", move |_, cx| {
                                        ent_cut.update(cx, |ed, cx| {
                                            if let Some(sel) = ed.buffer.selected_text() {
                                                cx.write_to_clipboard(ClipboardItem::new_string(
                                                    sel,
                                                ));
                                                ed.buffer.backspace();
                                                cx.notify();
                                            }
                                        });
                                    })
                                    .shortcut("Ctrl+X"),
                                );
                            }
                            if has_sel {
                                let ent_copy = ent.clone();
                                items.push(
                                    ContextMenuItem::new("ce-copy", "Copy", move |_, cx| {
                                        ent_copy.update(cx, |ed, cx| {
                                            if let Some(sel) = ed.buffer.selected_text() {
                                                cx.write_to_clipboard(ClipboardItem::new_string(
                                                    sel,
                                                ));
                                            }
                                        });
                                    })
                                    .icon("copy")
                                    .shortcut("Ctrl+C"),
                                );
                            }
                            if !read_only {
                                let ent_paste = ent.clone();
                                items.push(
                                    ContextMenuItem::new("ce-paste", "Paste", move |_, cx| {
                                        if let Some(text) =
                                            cx.read_from_clipboard().and_then(|i| i.text())
                                        {
                                            ent_paste.update(cx, |ed, cx| {
                                                ed.buffer.insert_text(&text);
                                                cx.notify();
                                            });
                                        }
                                    })
                                    .shortcut("Ctrl+V"),
                                );
                            }
                            if non_empty {
                                let ent_all = ent.clone();
                                let mut all_item = ContextMenuItem::new(
                                    "ce-select-all",
                                    "Select All",
                                    move |_, cx| {
                                        ent_all.update(cx, |ed, cx| {
                                            ed.buffer.select_all();
                                            cx.notify();
                                        });
                                    },
                                )
                                .shortcut("Ctrl+A");
                                if !items.is_empty() {
                                    all_item = all_item.divider_before();
                                }
                                items.push(all_item);
                            }

                            let ent_find = ent;
                            let mut find_item =
                                ContextMenuItem::new("ce-find", "Find", move |window, cx| {
                                    ent_find.update(cx, |ed, cx| {
                                        ed.find_open = true;
                                        let fh = ed.find_input.read(cx).focus_handle(cx);
                                        window.focus(&fh, cx);
                                        cx.notify();
                                    });
                                })
                                .icon("search")
                                .shortcut("Ctrl+F");
                            if !items.is_empty() {
                                find_item = find_item.divider_before();
                            }
                            items.push(find_item);

                            let pos = ev.position;
                            store.update(cx, |m, cx| m.show(pos, items, cx));
                        }),
                    )
                    .child(
                        gpui::canvas(
                            |_, _, _| {},
                            move |bounds, _, window, cx| {
                                *bounds_ref.lock() = Some(bounds);
                                window.handle_input(
                                    &focus_handle,
                                    ElementInputHandler::new(bounds, entity.clone()),
                                    cx,
                                );
                            },
                        )
                        .absolute()
                        .inset_0()
                        .size_full(),
                    )
                    .child(
                        uniform_list(
                            "code-editor-list",
                            total_lines,
                            cx.processor(move |this, range: Range<usize>, window, cx| {
                                *first_visible_line.lock() = range.start;
                                let theme = Theme::active(cx);
                                let c = theme.colors;
                                let is_light = theme.is_light;
                                let focused = this.focus_handle.is_focused(window);
                                let sel = this.buffer.selection_range();
                                let cursor = this.buffer.cursor();
                                let lines = this.buffer.lines();
                                let ent_click = cx.entity().clone();
                                let match_bg = gpui::rgba(0xf59e0b22);

                                range
                                    .map(|idx| {
                                        let line = lines.get(idx).map(String::as_str).unwrap_or("");
                                        let is_active = idx == cursor.line;
                                        let has_match = matches.iter().any(|&(ml, _, _)| ml == idx);
                                        let ent_row = ent_click.clone();
                                        let ent_move = ent_click.clone();
                                        let line_down = line.to_string();
                                        let line_move = line.to_string();
                                        let line_char_len = line.chars().count();

                                        div()
                                            .id(SharedString::from(format!("ce-line-{idx}")))
                                            .w_full()
                                            .h(px(20.0))
                                            .px_2()
                                            .cursor_text()
                                            .flex()
                                            .items_center()
                                            .gap_3()
                                            .when(is_active, |el| el.bg(c.surface_hover))
                                            .when(!is_active && has_match, |el| el.bg(match_bg))
                                            .child(
                                                div()
                                                    .w(px(42.0))
                                                    .flex_shrink_0()
                                                    .text_right()
                                                    .text_color(if is_active {
                                                        c.text_secondary
                                                    } else {
                                                        c.text_dim
                                                    })
                                                    .child(format!("{}", idx + 1)),
                                            )
                                            .child(
                                                this.render_line_content(
                                                    idx, line, focused, sel, &c, is_light,
                                                ),
                                            )
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                move |ev: &gpui::MouseDownEvent, window, cx| {
                                                    cx.stop_propagation();
                                                    ent_row.update(cx, |this, cx| {
                                                        window.focus(&this.focus_handle, cx);
                                                        if ev.click_count >= 3 {
                                                            this.buffer.set_cursor(
                                                                TextPos::new(idx, 0),
                                                                false,
                                                            );
                                                            this.buffer.set_cursor(
                                                                TextPos::new(idx, line_char_len),
                                                                true,
                                                            );
                                                            this.is_dragging = false;
                                                        } else if ev.click_count == 2 {
                                                            let col = this.col_from_x(
                                                                &line_down,
                                                                ev.position.x,
                                                                window,
                                                            );
                                                            let (s, e) = Self::word_bounds_in_line(
                                                                &line_down, col,
                                                            );
                                                            this.buffer.set_cursor(
                                                                TextPos::new(idx, s),
                                                                false,
                                                            );
                                                            this.buffer.set_cursor(
                                                                TextPos::new(idx, e),
                                                                true,
                                                            );
                                                            this.is_dragging = false;
                                                        } else {
                                                            let col = this.col_from_x(
                                                                &line_down,
                                                                ev.position.x,
                                                                window,
                                                            );
                                                            this.buffer.set_cursor(
                                                                TextPos::new(idx, col),
                                                                ev.modifiers.shift,
                                                            );
                                                            this.is_dragging = !ev.modifiers.shift;
                                                        }
                                                        this.completion.close();
                                                        cx.notify();
                                                    });
                                                },
                                            )
                                            .on_mouse_move(
                                                move |ev: &gpui::MouseMoveEvent, window, cx| {
                                                    ent_move.update(cx, |this, cx| {
                                                        if this.is_dragging {
                                                            let col = this.col_from_x(
                                                                &line_move,
                                                                ev.position.x,
                                                                window,
                                                            );
                                                            this.buffer.set_cursor(
                                                                TextPos::new(idx, col),
                                                                true,
                                                            );
                                                            cx.notify();
                                                        }
                                                    });
                                                },
                                            )
                                    })
                                    .collect()
                            }),
                        )
                        .track_scroll(&self.scroll_handle)
                        .size_full(),
                    )
                    .when(is_focused, |el| {
                        el.when_some(self.render_completion_popup(window, cx), |el, popup| {
                            el.child(popup)
                        })
                    }),
            )
            .child(
                div()
                    .h(px(26.0))
                    .px_3()
                    .bg(c.bg_secondary)
                    .border_t_1()
                    .border_color(c.border_subtle)
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_xs()
                    .text_color(c.text_dim)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(format!("Ln {}, Col {}", cursor.line + 1, cursor.col + 1))
                            .child(format!("{total_lines} lines"))
                            .when(self.buffer.is_dirty(), |el| {
                                el.child(Badge::new("Modified").accent())
                            })
                            .when(self.read_only, |el| el.child(Badge::new("Read-only"))),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(self.language.display_name())
                            .child("UTF-8"),
                    ),
            )
    }
}
