// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: MIT

pub mod format;

pub use format::{
    compare_cells, format_row_csv, format_row_json, format_row_sql_insert, format_row_tsv,
    row_matches_filter, CellEdit, ColumnKeyKind, DataCell, DataColumn, DataSourceMode,
    SortDirection, SortState, TableQuery,
};

use crate::theme::Theme;
use crate::ui::badge::Badge;
use crate::ui::button::Button;
use crate::ui::context_menu::{try_context_menu_store, ContextMenuItem};
use crate::ui::icon::icon;
use crate::ui::pagination::Pagination;
use crate::ui::size::ControlSize;
use crate::ui::text_input::{TextInput, TextInputAction};
use gpui::prelude::FluentBuilder;
use gpui::{
    div, px, uniform_list, App, AppContext, ClipboardItem, Context, Entity, FocusHandle,
    Focusable, FontWeight, InteractiveElement, IntoElement, KeyDownEvent, MouseButton,
    ParentElement, Pixels, Render, ScrollStrategy, SharedString, StatefulInteractiveElement,
    Styled, UniformListScrollHandle, Window,
};
use parking_lot::Mutex;
use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::sync::Arc;

const ROW_NUM_WIDTH: f32 = 48.0;
const ROW_HEIGHT: f32 = 26.0;

#[derive(Debug, Clone)]
pub enum DataTableAction {
    CellFocused { row: usize, col: usize },
    RowDoubleClicked(usize),
    SortChanged(Option<SortState>),
    QueryChanged(TableQuery),
    CommitEdits(Vec<CellEdit>),
}

type ActionHandler = Arc<dyn Fn(DataTableAction, &mut Window, &mut App) + Send + Sync>;

/// DataGrip-grade virtualized data grid with local and lazy/server-side query modes,
/// sorting, live filtering, responsive auto-filling columns, column resizing,
/// multi-row/cell selection, keyboard navigation, inline cell editing with blur commit
/// and dirty tracking, built-in pagination, and TSV/CSV/JSON/SQL INSERT copy menus.
pub struct DataTable {
    focus_handle: FocusHandle,
    scroll_handle: UniformListScrollHandle,
    table_name: String,
    columns: Vec<DataColumn>,
    rows: Vec<Vec<DataCell>>,
    visible_indices: Vec<usize>,
    mode: DataSourceMode,
    sort: Option<SortState>,
    page: usize,
    page_size: Option<usize>,
    total_rows: usize,
    loading: bool,
    filter_input: Entity<TextInput>,
    show_toolbar: bool,
    show_row_numbers: bool,
    editable: bool,
    pending_edits: HashMap<(usize, usize), DataCell>,
    editing_cell: Option<(usize, usize)>,
    edit_input: Entity<TextInput>,
    active_cell: Option<(usize, usize)>,
    selected_rows: HashSet<usize>,
    selection_anchor: Option<usize>,
    resizing_col: Option<(usize, Pixels, f32)>,
    viewport_width: Arc<Mutex<f32>>,
    height: Option<Pixels>,
    empty_text: String,
    on_action: Option<ActionHandler>,
}

impl DataTable {
    pub fn new(
        columns: Vec<DataColumn>,
        rows: Vec<Vec<DataCell>>,
        cx: &mut Context<Self>,
    ) -> Self {
        let ent_filter = cx.entity().clone();
        let filter_input = cx.new(|cx| {
            TextInput::new("Filter rows...", cx)
                .size(ControlSize::Sm)
                .with_left_icon("search")
                .with_on_event(move |action, window, cx| {
                    if matches!(action, TextInputAction::Changed | TextInputAction::Submit(_)) {
                        ent_filter.update(cx, |this, cx| {
                            this.page = 1;
                            this.commit_active_inline_edit(cx);
                            this.rebuild_visible(cx);
                            if this.mode == DataSourceMode::Lazy {
                                let q = this.query(cx);
                                this.emit(DataTableAction::QueryChanged(q), window, cx);
                            }
                            cx.notify();
                        });
                    }
                })
        });

        let ent_edit = cx.entity().clone();
        let edit_input = cx.new(|cx| {
            TextInput::new("", cx)
                .size(ControlSize::Xs)
                .with_on_event(move |action, window, cx| match action {
                    TextInputAction::Submit(val) => {
                        ent_edit.update(cx, |this, cx| {
                            this.apply_inline_edit(DataCell::Text(val), window, cx);
                        });
                    }
                    TextInputAction::Escape => {
                        ent_edit.update(cx, |this, cx| {
                            this.cancel_inline_edit(window, cx);
                        });
                    }
                    _ => {}
                })
        });

        let total_rows = rows.len();
        let visible_indices = (0..total_rows).collect();
        Self {
            focus_handle: cx.focus_handle().tab_stop(true),
            scroll_handle: UniformListScrollHandle::new(),
            table_name: "table".to_string(),
            columns,
            rows,
            visible_indices,
            mode: DataSourceMode::Local,
            sort: None,
            page: 1,
            page_size: None,
            total_rows,
            loading: false,
            filter_input,
            show_toolbar: true,
            show_row_numbers: true,
            editable: false,
            pending_edits: HashMap::new(),
            editing_cell: None,
            edit_input,
            active_cell: None,
            selected_rows: HashSet::new(),
            selection_anchor: None,
            resizing_col: None,
            viewport_width: Arc::new(Mutex::new(0.0)),
            height: None,
            empty_text: "No matching rows".to_string(),
            on_action: None,
        }
    }

    pub fn table_name(mut self, name: impl Into<String>) -> Self {
        self.table_name = name.into();
        self
    }

    pub fn lazy_mode(mut self, lazy: bool) -> Self {
        self.mode = if lazy {
            DataSourceMode::Lazy
        } else {
            DataSourceMode::Local
        };
        self
    }

    pub fn page_size(mut self, size: usize) -> Self {
        self.page_size = Some(size.max(1));
        self
    }

    pub fn editable(mut self, editable: bool) -> Self {
        self.editable = editable;
        self
    }

    pub fn show_toolbar(mut self, show: bool) -> Self {
        self.show_toolbar = show;
        self
    }

    pub fn show_row_numbers(mut self, show: bool) -> Self {
        self.show_row_numbers = show;
        self
    }

    pub fn height(mut self, height: Pixels) -> Self {
        self.height = Some(height);
        self
    }

    pub fn empty_text(mut self, text: impl Into<String>) -> Self {
        self.empty_text = text.into();
        self
    }

    pub fn with_on_action(
        mut self,
        handler: impl Fn(DataTableAction, &mut Window, &mut App) + Send + Sync + 'static,
    ) -> Self {
        self.on_action = Some(Arc::new(handler));
        self
    }

    pub fn query(&self, cx: &App) -> TableQuery {
        TableQuery {
            filter: self.filter_input.read(cx).value().trim().to_string(),
            sort: self.sort,
            page: self.page,
            page_size: self.page_size.unwrap_or(self.rows.len().max(1)),
        }
    }

    pub fn set_loading(&mut self, loading: bool, cx: &mut Context<Self>) {
        self.loading = loading;
        cx.notify();
    }

    /// Replaces the currently loaded page rows (used in `DataSourceMode::Lazy`).
    pub fn set_page_data(
        &mut self,
        rows: Vec<Vec<DataCell>>,
        total_rows: usize,
        cx: &mut Context<Self>,
    ) {
        self.rows = rows;
        self.total_rows = total_rows;
        self.loading = false;
        self.pending_edits.clear();
        self.editing_cell = None;
        self.active_cell = None;
        self.selected_rows.clear();
        self.selection_anchor = None;
        self.rebuild_visible(cx);
        cx.notify();
    }

    pub fn set_data(
        &mut self,
        columns: Vec<DataColumn>,
        rows: Vec<Vec<DataCell>>,
        cx: &mut Context<Self>,
    ) {
        self.columns = columns;
        self.rows = rows;
        self.sort = None;
        self.page = 1;
        self.total_rows = self.rows.len();
        self.pending_edits.clear();
        self.editing_cell = None;
        self.active_cell = None;
        self.selected_rows.clear();
        self.selection_anchor = None;
        self.rebuild_visible(cx);
        cx.notify();
    }

    pub fn set_rows(&mut self, rows: Vec<Vec<DataCell>>, cx: &mut Context<Self>) {
        self.rows = rows;
        self.total_rows = self.rows.len();
        self.page = 1;
        self.pending_edits.clear();
        self.editing_cell = None;
        self.active_cell = None;
        self.selected_rows.clear();
        self.selection_anchor = None;
        self.rebuild_visible(cx);
        cx.notify();
    }

    pub fn effective_cell(&self, raw_row: usize, col: usize) -> &DataCell {
        if let Some(edited) = self.pending_edits.get(&(raw_row, col)) {
            return edited;
        }
        self.rows
            .get(raw_row)
            .and_then(|r| r.get(col))
            .unwrap_or(&DataCell::Null)
    }

    fn effective_row(&self, raw_row: usize) -> Vec<DataCell> {
        (0..self.columns.len())
            .map(|c| self.effective_cell(raw_row, c).clone())
            .collect()
    }

    pub fn pending_edit_count(&self) -> usize {
        self.pending_edits.len()
    }

    pub fn selected_row_indices(&self) -> Vec<usize> {
        let mut out: Vec<usize> = self.selected_rows.iter().copied().collect();
        out.sort_unstable();
        out
    }

    pub fn set_filter(&mut self, query: impl Into<String>, window: &mut Window, cx: &mut Context<Self>) {
        let q = query.into();
        self.filter_input.update(cx, |ti, cx| ti.set_value(q, cx));
        self.page = 1;
        self.commit_active_inline_edit(cx);
        self.rebuild_visible(cx);
        if self.mode == DataSourceMode::Lazy {
            let q = self.query(cx);
            self.emit(DataTableAction::QueryChanged(q), window, cx);
        }
        cx.notify();
    }

    pub fn set_page(&mut self, page: usize, window: &mut Window, cx: &mut Context<Self>) {
        let total_pages = self.total_pages();
        let next = page.clamp(1, total_pages);
        if next == self.page {
            return;
        }
        self.commit_active_inline_edit(cx);
        self.page = next;
        self.active_cell = None;
        self.selected_rows.clear();
        self.selection_anchor = None;
        self.rebuild_visible(cx);
        if self.mode == DataSourceMode::Lazy {
            let q = self.query(cx);
            self.emit(DataTableAction::QueryChanged(q), window, cx);
        }
        cx.notify();
    }

    fn total_pages(&self) -> usize {
        match self.page_size {
            Some(ps) if ps > 0 => self.total_rows.div_ceil(ps).max(1),
            _ => 1,
        }
    }

    pub fn toggle_sort(&mut self, col: usize, window: &mut Window, cx: &mut Context<Self>) {
        if !self.columns.get(col).is_some_and(|c| c.sortable) {
            return;
        }
        self.commit_active_inline_edit(cx);
        self.sort = match self.sort {
            Some(s) if s.column == col && s.direction == SortDirection::Asc => Some(SortState {
                column: col,
                direction: SortDirection::Desc,
            }),
            Some(s) if s.column == col && s.direction == SortDirection::Desc => None,
            _ => Some(SortState {
                column: col,
                direction: SortDirection::Asc,
            }),
        };
        self.page = 1;
        self.rebuild_visible(cx);
        self.emit(DataTableAction::SortChanged(self.sort), window, cx);
        if self.mode == DataSourceMode::Lazy {
            let q = self.query(cx);
            self.emit(DataTableAction::QueryChanged(q), window, cx);
        }
        cx.notify();
    }

    pub fn auto_fit_column(&mut self, col: usize, cx: &mut Context<Self>) {
        let Some(column) = self.columns.get(col) else {
            return;
        };
        let mut max_chars = column.label.chars().count();
        for &ri in self.visible_indices.iter().take(200) {
            let len = self.effective_cell(ri, col).display_str().chars().count();
            if len > max_chars {
                max_chars = len;
            }
        }
        let target = ((max_chars as f32) * 7.6 + 34.0).clamp(column.min_width, 420.0);
        if let Some(c) = self.columns.get_mut(col) {
            c.width = target;
        }
        cx.notify();
    }

    pub fn commit_edits(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.commit_active_inline_edit(cx);
        if self.pending_edits.is_empty() {
            return;
        }
        let mut edits = Vec::with_capacity(self.pending_edits.len());
        let pending: Vec<((usize, usize), DataCell)> = self.pending_edits.drain().collect();
        for ((row, col), new_value) in pending {
            let old_value = self
                .rows
                .get(row)
                .and_then(|r| r.get(col))
                .cloned()
                .unwrap_or(DataCell::Null);
            if old_value != new_value {
                if let Some(r) = self.rows.get_mut(row) {
                    if col >= r.len() {
                        r.resize(col + 1, DataCell::Null);
                    }
                    r[col] = new_value.clone();
                }
                edits.push(CellEdit {
                    row,
                    col,
                    old_value,
                    new_value,
                });
            }
        }
        self.rebuild_visible(cx);
        if !edits.is_empty() {
            self.emit(DataTableAction::CommitEdits(edits), window, cx);
        }
        cx.notify();
    }

    pub fn revert_all_edits(&mut self, cx: &mut Context<Self>) {
        self.pending_edits.clear();
        self.editing_cell = None;
        self.rebuild_visible(cx);
        cx.notify();
    }

    fn set_pending_edit(&mut self, raw_row: usize, col: usize, new_val: DataCell) {
        let orig = self
            .rows
            .get(raw_row)
            .and_then(|r| r.get(col))
            .unwrap_or(&DataCell::Null);
        if orig == &new_val {
            self.pending_edits.remove(&(raw_row, col));
        } else {
            self.pending_edits.insert((raw_row, col), new_val);
        }
    }

    fn start_inline_edit(
        &mut self,
        raw_row: usize,
        col: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.editable || !self.columns.get(col).is_some_and(|c| c.editable) {
            return;
        }
        self.commit_active_inline_edit(cx);
        let initial = match self.effective_cell(raw_row, col) {
            DataCell::Text(s) => s.clone(),
            DataCell::Null => String::new(),
        };
        self.editing_cell = Some((raw_row, col));
        self.active_cell = Some((raw_row, col));
        self.edit_input.update(cx, |ti, cx| {
            ti.set_value(initial, cx);
        });
        let fh = self.edit_input.read(cx).focus_handle(cx);
        window.focus(&fh, cx);
        cx.notify();
    }

    fn commit_active_inline_edit(&mut self, cx: &mut Context<Self>) {
        if let Some((row, col)) = self.editing_cell.take() {
            let val = self.edit_input.read(cx).value().to_string();
            let orig_was_null = matches!(
                self.rows.get(row).and_then(|r| r.get(col)),
                Some(DataCell::Null) | None
            );
            if !(orig_was_null && val.is_empty()) {
                self.set_pending_edit(row, col, DataCell::Text(val));
            }
            if self.mode == DataSourceMode::Local {
                self.rebuild_visible(cx);
            }
        }
    }

    fn apply_inline_edit(
        &mut self,
        new_val: DataCell,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some((row, col)) = self.editing_cell.take() {
            self.set_pending_edit(row, col, new_val);
            if self.mode == DataSourceMode::Local {
                self.rebuild_visible(cx);
            }
        }
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    fn cancel_inline_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.editing_cell.take().is_some() {
            window.focus(&self.focus_handle, cx);
            cx.notify();
        }
    }

    fn rebuild_visible(&mut self, cx: &App) {
        if self.mode == DataSourceMode::Lazy {
            self.visible_indices = (0..self.rows.len()).collect();
            return;
        }
        let q = self
            .filter_input
            .read(cx)
            .value()
            .trim()
            .to_ascii_lowercase();
        let mut indices: Vec<usize> = (0..self.rows.len())
            .filter(|&ri| {
                if q.is_empty() {
                    return true;
                }
                let eff = self.effective_row(ri);
                row_matches_filter(&eff, &q)
            })
            .collect();
        if let Some(sort) = self.sort {
            indices.sort_by(|&a, &b| {
                let ca = self.effective_cell(a, sort.column);
                let cb = self.effective_cell(b, sort.column);
                compare_cells(ca, cb, sort.direction)
            });
        }
        self.total_rows = indices.len();
        if let Some(ps) = self.page_size {
            let max_page = self.total_rows.div_ceil(ps).max(1);
            if self.page > max_page {
                self.page = max_page;
            }
            let start = (self.page - 1).saturating_mul(ps).min(indices.len());
            let end = start.saturating_add(ps).min(indices.len());
            self.visible_indices = indices[start..end].to_vec();
        } else {
            self.visible_indices = indices;
        }
    }

    fn emit(&self, action: DataTableAction, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(cb) = self.on_action.clone() {
            window.defer(cx, move |window, cx| cb(action, window, cx));
        }
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let ks = &event.keystroke;
        let ctrl = ks.modifiers.control || ks.modifiers.platform;
        if self.editing_cell.is_some() {
            if ks.key.as_str() == "escape" {
                self.cancel_inline_edit(window, cx);
                cx.stop_propagation();
            }
            return;
        }

        match ks.key.as_str() {
            "a" | "A" if ctrl => {
                self.selected_rows = self.visible_indices.iter().copied().collect();
                cx.notify();
                cx.stop_propagation();
            }
            "c" | "C" if ctrl => {
                if self.selected_rows.len() > 1 {
                    let tsv = self
                        .visible_indices
                        .iter()
                        .filter(|ri| self.selected_rows.contains(ri))
                        .map(|&ri| format_row_tsv(&self.effective_row(ri)))
                        .collect::<Vec<_>>()
                        .join("\n");
                    cx.write_to_clipboard(ClipboardItem::new_string(tsv));
                } else if let Some((ri, ci)) = self.active_cell {
                    let txt = self.effective_cell(ri, ci).as_tsv_str().to_string();
                    cx.write_to_clipboard(ClipboardItem::new_string(txt));
                }
                cx.stop_propagation();
            }
            "escape" => {
                self.selected_rows.clear();
                self.active_cell = None;
                cx.notify();
                cx.stop_propagation();
            }
            "f2" | "enter" => {
                if let Some((ri, ci)) = self.active_cell {
                    self.start_inline_edit(ri, ci, window, cx);
                    cx.stop_propagation();
                }
            }
            "up" | "down" | "left" | "right" => {
                if self.visible_indices.is_empty() || self.columns.is_empty() {
                    return;
                }
                let (cur_vis, cur_col) = self
                    .active_cell
                    .and_then(|(ri, ci)| {
                        self.visible_indices
                            .iter()
                            .position(|&x| x == ri)
                            .map(|vi| (vi, ci))
                    })
                    .unwrap_or((0, 0));
                let (next_vis, next_col) = match ks.key.as_str() {
                    "up" => (cur_vis.saturating_sub(1), cur_col),
                    "down" => (
                        (cur_vis + 1).min(self.visible_indices.len() - 1),
                        cur_col,
                    ),
                    "left" => (cur_vis, cur_col.saturating_sub(1)),
                    _ => (cur_vis, (cur_col + 1).min(self.columns.len() - 1)),
                };
                let next_raw = self.visible_indices[next_vis];
                self.active_cell = Some((next_raw, next_col));
                self.selected_rows.clear();
                self.selected_rows.insert(next_raw);
                self.selection_anchor = Some(next_vis);
                self.scroll_handle
                    .scroll_to_item(next_vis, ScrollStrategy::Center);
                self.emit(
                    DataTableAction::CellFocused {
                        row: next_raw,
                        col: next_col,
                    },
                    window,
                    cx,
                );
                cx.notify();
                cx.stop_propagation();
            }
            _ => {}
        }
    }

    fn show_cell_context_menu(
        &self,
        raw_row: usize,
        col: usize,
        position: gpui::Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        let Some(store) = try_context_menu_store(cx) else {
            return;
        };
        let ent = cx.entity().clone();
        let row_vals = self.effective_row(raw_row);
        let cell_val = row_vals.get(col).cloned().unwrap_or(DataCell::Null);
        let cell_txt = cell_val.as_tsv_str().to_string();
        let cell_display = cell_val.display_str().to_string();
        let tsv = format_row_tsv(&row_vals);
        let csv = format_row_csv(&row_vals);
        let json = format_row_json(&self.columns, &row_vals);
        let sql = format_row_sql_insert(&self.table_name, &self.columns, &row_vals);
        let can_edit = self.editable && self.columns.get(col).is_some_and(|c| c.editable);
        let is_modified = self.pending_edits.contains_key(&(raw_row, col));

        let mut items = vec![
            ContextMenuItem::new("dt-copy-cell", "Copy Cell", move |_, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(cell_txt.clone()));
            })
            .icon("copy")
            .shortcut("Ctrl+C"),
            ContextMenuItem::new("dt-copy-tsv", "Copy Row (TSV)", move |_, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(tsv.clone()));
            })
            .icon("copy")
            .divider_before(),
            ContextMenuItem::new("dt-copy-csv", "Copy Row (CSV)", move |_, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(csv.clone()));
            })
            .icon("copy"),
            ContextMenuItem::new("dt-copy-json", "Copy Row (JSON)", move |_, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(json.clone()));
            })
            .icon("copy"),
            ContextMenuItem::new("dt-copy-sql", "Copy Row (SQL INSERT)", move |_, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(sql.clone()));
            })
            .icon("copy"),
            ContextMenuItem::new("dt-filter-val", "Filter by Value", {
                let ent_f = ent.clone();
                let fval = cell_display;
                move |window, cx| {
                    ent_f.update(cx, |this, cx| this.set_filter(fval.clone(), window, cx));
                }
            })
            .icon("search")
            .divider_before(),
        ];

        if can_edit {
            let ent_edit = ent.clone();
            items.push(
                ContextMenuItem::new("dt-edit-cell", "Edit Cell", move |window, cx| {
                    ent_edit.update(cx, |this, cx| {
                        this.start_inline_edit(raw_row, col, window, cx);
                    });
                })
                .icon("pencil")
                .shortcut("F2")
                .divider_before(),
            );
            let ent_null = ent.clone();
            items.push(
                ContextMenuItem::new("dt-set-null", "Set NULL", move |_, cx| {
                    ent_null.update(cx, |this, cx| {
                        this.set_pending_edit(raw_row, col, DataCell::Null);
                        if this.mode == DataSourceMode::Local {
                            this.rebuild_visible(cx);
                        }
                        cx.notify();
                    });
                })
                .icon("x"),
            );
            if is_modified {
                items.push(
                    ContextMenuItem::new("dt-revert-cell", "Revert Cell", move |_, cx| {
                        ent.update(cx, |this, cx| {
                            this.pending_edits.remove(&(raw_row, col));
                            if this.mode == DataSourceMode::Local {
                                this.rebuild_visible(cx);
                            }
                            cx.notify();
                        });
                    })
                    .icon("rotate-ccw"),
                );
            }
        }

        store.update(cx, |m, cx| m.show(position, items, cx));
    }

    fn compute_layout_widths(&self) -> (Vec<(usize, f32, bool)>, f32) {
        let show_rn = self.show_row_numbers;
        let gutter_w = if show_rn { ROW_NUM_WIDTH } else { 0.0 };
        let visible_cols: Vec<(usize, f32, bool)> = self
            .columns
            .iter()
            .enumerate()
            .filter(|(_, col)| col.visible)
            .map(|(i, col)| (i, col.width, col.align_right))
            .collect();
        let raw_cols_w: f32 = visible_cols.iter().map(|(_, w, _)| *w).sum();
        let measured_vp_w = *self.viewport_width.lock();
        let avail_cols_w = (measured_vp_w - gutter_w).max(0.0);

        if measured_vp_w > 0.0 && raw_cols_w > 0.0 && raw_cols_w < avail_cols_w {
            let scale = avail_cols_w / raw_cols_w;
            let scaled = visible_cols
                .into_iter()
                .map(|(i, w, ar)| (i, w * scale, ar))
                .collect();
            (scaled, measured_vp_w)
        } else {
            (visible_cols, gutter_w + raw_cols_w)
        }
    }
}

impl Focusable for DataTable {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for DataTable {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::active(cx).colors;
        let hover_bg = c.surface_hover;
        let visible_len = self.visible_indices.len();
        let total_rows = self.total_rows;
        let pending_count = self.pending_edits.len();
        let filter_non_empty = !self.filter_input.read(cx).value().is_empty();
        let show_row_nums = self.show_row_numbers;
        let row_num_offset = if self.mode == DataSourceMode::Lazy {
            self.page
                .saturating_sub(1)
                .saturating_mul(self.page_size.unwrap_or(0))
        } else {
            0
        };
        let (rendered_cols, render_total_w) = self.compute_layout_widths();
        let vp_ref = self.viewport_width.clone();
        let ent_clear = cx.entity().clone();
        let ent_commit = cx.entity().clone();
        let ent_revert = cx.entity().clone();
        let ent_vp = cx.entity().clone();

        let toolbar = self.show_toolbar.then(|| {
            div()
                .w_full()
                .px_2p5()
                .py_1p5()
                .bg(c.bg_tertiary)
                .border_b_1()
                .border_color(c.border_subtle)
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(div().w(px(220.0)).child(self.filter_input.clone()))
                        .when(filter_non_empty, |el| {
                            el.child(
                                Button::icon_only("dt-filter-clear", "x")
                                    .xs()
                                    .on_click(move |window, cx| {
                                        ent_clear
                                            .update(cx, |this, cx| this.set_filter("", window, cx));
                                    }),
                            )
                        })
                        .child(
                            div()
                                .text_xs()
                                .text_color(c.text_muted)
                                .child(if self.mode == DataSourceMode::Lazy {
                                    format!("{total_rows} total rows (lazy)")
                                } else if visible_len == total_rows {
                                    format!("{total_rows} rows")
                                } else {
                                    format!("{visible_len} / {total_rows} rows")
                                }),
                        )
                        .when(self.loading, |el| {
                            el.child(Badge::new("Loading...").xs().accent())
                        }),
                )
                .when(pending_count > 0, |el| {
                    el.child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .child(Badge::new(format!("{pending_count} modified")).xs().accent())
                            .child(
                                Button::new("dt-revert-edits", "Revert")
                                    .xs()
                                    .ghost()
                                    .icon("rotate-ccw")
                                    .on_click(move |_, cx| {
                                        ent_revert
                                            .update(cx, |this, cx| this.revert_all_edits(cx));
                                    }),
                            )
                            .child(
                                Button::new("dt-commit-edits", "Commit")
                                    .xs()
                                    .primary()
                                    .icon("check")
                                    .on_click(move |window, cx| {
                                        ent_commit
                                            .update(cx, |this, cx| this.commit_edits(window, cx));
                                    }),
                            ),
                    )
                })
        });

        let header = div()
            .h(px(30.0))
            .w(px(render_total_w))
            .flex_shrink_0()
            .flex()
            .items_center()
            .bg(c.bg_tertiary)
            .border_b_1()
            .border_color(c.border_subtle)
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .text_color(c.text_muted)
            .when(show_row_nums, |el| {
                el.child(
                    div()
                        .w(px(ROW_NUM_WIDTH))
                        .h_full()
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .border_r_1()
                        .border_color(c.border_subtle)
                        .child("#"),
                )
            })
            .children(rendered_cols.iter().enumerate().map(|(pos, &(ci, draw_w, align_right))| {
                let col = &self.columns[ci];
                let is_last = pos + 1 == rendered_cols.len();
                let ent_sort = cx.entity().clone();
                let ent_res = cx.entity().clone();
                let start_w = col.width;
                let sortable = col.sortable;
                let sort_icon = match self.sort {
                    Some(s) if s.column == ci && s.direction == SortDirection::Asc => {
                        Some(("chevron-up", c.accent))
                    }
                    Some(s) if s.column == ci && s.direction == SortDirection::Desc => {
                        Some(("chevron-down", c.accent))
                    }
                    _ if sortable => Some(("arrow-up-down", c.text_dim)),
                    _ => None,
                };
                let accent = c.accent;
                let is_light = Theme::active(cx).is_light;
                let key_icon = col.key_kind.map(|k| {
                    let color = match k {
                        ColumnKeyKind::Primary => gpui::rgb(if is_light { 0x0284c7 } else { 0x38bdf8 }),
                        ColumnKeyKind::Foreign => gpui::rgb(if is_light { 0xd97706 } else { 0xfbbf24 }),
                    };
                    ("key", color)
                });
                let type_label = col.type_label.clone();

                div()
                    .id(SharedString::from(format!("dt-hdr-{ci}")))
                    .relative()
                    .w(px(draw_w))
                    .h_full()
                    .flex_shrink_0()
                    .px_2p5()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_1()
                    .when(!is_last, |el| el.border_r_1().border_color(c.border_subtle))
                    .when(sortable, |el| el.cursor_pointer().hover(move |s| s.bg(hover_bg)))
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        if sortable {
                            ent_sort.update(cx, |this, cx| this.toggle_sort(ci, window, cx));
                        }
                    })
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .when(align_right, |el| el.justify_end())
                            .when_some(key_icon, |el, (name, col_c)| {
                                el.child(icon(name, 11.0, col_c))
                            })
                            .child(
                                div()
                                    .min_w_0()
                                    .truncate()
                                    .child(col.label.clone()),
                            )
                            .when_some(type_label, |el, t| {
                                el.child(
                                    div()
                                        .text_size(px(10.0))
                                        .font_weight(FontWeight::NORMAL)
                                        .text_color(c.text_dim)
                                        .flex_shrink_0()
                                        .child(t),
                                )
                            }),
                    )
                    .when_some(sort_icon, |el, (name, col_c)| {
                        el.child(icon(name, 11.0, col_c))
                    })
                    .child(
                        div()
                            .id(SharedString::from(format!("dt-col-res-{ci}")))
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .right(px(-3.0))
                            .w(px(6.0))
                            .cursor_col_resize()
                            .hover(move |s| s.bg(accent))
                            .on_mouse_down(MouseButton::Left, move |ev, _, cx| {
                                cx.stop_propagation();
                                ent_res.update(cx, |this, cx| {
                                    if ev.click_count >= 2 {
                                        this.auto_fit_column(ci, cx);
                                    } else {
                                        this.resizing_col = Some((ci, ev.position.x, start_w));
                                    }
                                });
                            }),
                    )
            }));

        let body = if visible_len == 0 {
            div()
                .flex_1()
                .min_h(px(80.0))
                .w(px(render_total_w))
                .flex()
                .items_center()
                .justify_center()
                .text_xs()
                .text_color(c.text_muted)
                .child(self.empty_text.clone())
                .into_any_element()
        } else {
            let rendered_cols_body = rendered_cols.clone();
            uniform_list(
                "dt-virtual-rows",
                visible_len,
                cx.processor(move |this, range: Range<usize>, _window, cx| {
                    let c = Theme::active(cx).colors;
                    let ent = cx.entity().clone();
                    let modified_bg = gpui::rgba(0xf59e0b22);
                    let row_hover = c.surface_hover;
                    let show_rn = this.show_row_numbers;
                    let is_lazy = this.mode == DataSourceMode::Lazy;

                    range
                        .map(|vis_idx| {
                            let raw_row = this.visible_indices[vis_idx];
                            let is_row_selected = this.selected_rows.contains(&raw_row);
                            let display_row_num = if is_lazy {
                                row_num_offset + vis_idx + 1
                            } else {
                                raw_row + 1
                            };

                            div()
                                .id(SharedString::from(format!("dt-vrow-{vis_idx}")))
                                .h(px(ROW_HEIGHT))
                                .w(px(render_total_w))
                                .flex()
                                .items_center()
                                .bg(if is_row_selected {
                                    c.surface_hover
                                } else if vis_idx % 2 == 0 {
                                    c.bg_secondary
                                } else {
                                    c.bg_primary
                                })
                                .border_b_1()
                                .border_color(c.border_subtle)
                                .hover(move |s| s.bg(row_hover))
                                .when(show_rn, |el| {
                                    el.child(
                                        div()
                                            .w(px(ROW_NUM_WIDTH))
                                            .h_full()
                                            .flex_shrink_0()
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .border_r_1()
                                            .border_color(c.border_subtle)
                                            .text_xs()
                                            .text_color(c.text_dim)
                                            .child(format!("{display_row_num}")),
                                    )
                                })
                                .children(rendered_cols_body.iter().enumerate().map(
                                    |(pos, &(ci, draw_w, align_right))| {
                                        let is_last_col = pos + 1 == rendered_cols_body.len();
                                        let is_active = this.active_cell == Some((raw_row, ci));
                                        let is_editing = this.editing_cell == Some((raw_row, ci));
                                        let is_modified =
                                            this.pending_edits.contains_key(&(raw_row, ci));
                                        let cell_val = this.effective_cell(raw_row, ci);
                                        let txt = cell_val.display_str().to_string();
                                        let is_null = matches!(cell_val, DataCell::Null);
                                        let ent_l = ent.clone();
                                        let ent_r = ent.clone();
                                        let ent_out = ent.clone();

                                        div()
                                            .id(SharedString::from(format!(
                                                "dt-cell-{vis_idx}-{ci}"
                                            )))
                                            .w(px(draw_w))
                                            .h_full()
                                            .flex_shrink_0()
                                            .px_2()
                                            .flex()
                                            .items_center()
                                            .when(!is_last_col, |el| {
                                                el.border_r_1().border_color(c.border_subtle)
                                            })
                                            .when(is_modified, |el| el.bg(modified_bg))
                                            .when(is_active, |el| {
                                                el.border_1().border_color(c.accent)
                                            })
                                            .when(is_editing, |el| {
                                                el.on_mouse_down_out(move |_, _, cx| {
                                                    ent_out.update(cx, |this, cx| {
                                                        if this.editing_cell
                                                            == Some((raw_row, ci))
                                                        {
                                                            this.commit_active_inline_edit(cx);
                                                            cx.notify();
                                                        }
                                                    });
                                                })
                                            })
                                            .on_mouse_down(MouseButton::Left, move |ev, window, cx| {
                                                ent_l.update(cx, |this, cx| {
                                                    if this.editing_cell.is_some()
                                                        && this.editing_cell != Some((raw_row, ci))
                                                    {
                                                        this.commit_active_inline_edit(cx);
                                                    }
                                                    window.focus(&this.focus_handle, cx);
                                                    if ev.click_count >= 2 {
                                                        if this.editable
                                                            && this
                                                                .columns
                                                                .get(ci)
                                                                .is_some_and(|col| col.editable)
                                                        {
                                                            this.start_inline_edit(
                                                                raw_row, ci, window, cx,
                                                            );
                                                        } else {
                                                            this.emit(
                                                                DataTableAction::RowDoubleClicked(
                                                                    raw_row,
                                                                ),
                                                                window,
                                                                cx,
                                                            );
                                                        }
                                                    } else if ev.modifiers.shift {
                                                        if let Some(anchor) = this.selection_anchor
                                                        {
                                                            let (a, b) = if anchor <= vis_idx {
                                                                (anchor, vis_idx)
                                                            } else {
                                                                (vis_idx, anchor)
                                                            };
                                                            this.selected_rows.clear();
                                                            for vi in a..=b {
                                                                this.selected_rows.insert(
                                                                    this.visible_indices[vi],
                                                                );
                                                            }
                                                        } else {
                                                            this.selected_rows.clear();
                                                            this.selected_rows.insert(raw_row);
                                                            this.selection_anchor = Some(vis_idx);
                                                        }
                                                        this.active_cell = Some((raw_row, ci));
                                                    } else if ev.modifiers.control
                                                        || ev.modifiers.platform
                                                    {
                                                        if !this.selected_rows.remove(&raw_row) {
                                                            this.selected_rows.insert(raw_row);
                                                        }
                                                        this.active_cell = Some((raw_row, ci));
                                                        this.selection_anchor = Some(vis_idx);
                                                    } else {
                                                        this.selected_rows.clear();
                                                        this.selected_rows.insert(raw_row);
                                                        this.active_cell = Some((raw_row, ci));
                                                        this.selection_anchor = Some(vis_idx);
                                                    }
                                                    this.emit(
                                                        DataTableAction::CellFocused {
                                                            row: raw_row,
                                                            col: ci,
                                                        },
                                                        window,
                                                        cx,
                                                    );
                                                    cx.notify();
                                                });
                                            })
                                            .on_mouse_down(
                                                MouseButton::Right,
                                                move |ev, window, cx| {
                                                    cx.stop_propagation();
                                                    let pos = ev.position;
                                                    ent_r.update(cx, |this, cx| {
                                                        if this.editing_cell.is_some()
                                                            && this.editing_cell
                                                                != Some((raw_row, ci))
                                                        {
                                                            this.commit_active_inline_edit(cx);
                                                        }
                                                        window.focus(&this.focus_handle, cx);
                                                        this.active_cell = Some((raw_row, ci));
                                                        if !this.selected_rows.contains(&raw_row) {
                                                            this.selected_rows.clear();
                                                            this.selected_rows.insert(raw_row);
                                                        }
                                                        this.show_cell_context_menu(
                                                            raw_row, ci, pos, cx,
                                                        );
                                                        cx.notify();
                                                    });
                                                },
                                            )
                                            .child(if is_editing {
                                                div()
                                                    .w_full()
                                                    .flex()
                                                    .child(this.edit_input.clone())
                                                    .into_any_element()
                                            } else {
                                                div()
                                                    .w_full()
                                                    .truncate()
                                                    .text_xs()
                                                    .text_color(if is_null {
                                                        c.text_dim
                                                    } else {
                                                        c.text_secondary
                                                    })
                                                    .when(align_right, |el| el.text_right())
                                                    .child(txt)
                                                    .into_any_element()
                                            })
                                    },
                                ))
                        })
                        .collect()
                }),
            )
            .track_scroll(&self.scroll_handle)
            .flex_1()
            .min_h_0()
            .w(px(render_total_w))
            .into_any_element()
        };

        let pagination_footer = self.page_size.map(|ps| {
            let total_pages = self.total_pages();
            let ent_pg = cx.entity().clone();
            div()
                .w_full()
                .px_2p5()
                .py_1p5()
                .bg(c.bg_tertiary)
                .border_t_1()
                .border_color(c.border_subtle)
                .child(
                    Pagination::new("dt-pagination", self.page, total_pages)
                        .total_items(total_rows)
                        .page_size(ps)
                        .on_page_change(move |next_page, window, cx| {
                            ent_pg.update(cx, |this, cx| this.set_page(next_page, window, cx));
                        }),
                )
        });

        div()
            .id("data-table-root")
            .w_full()
            .when_some(self.height, |el, h| el.h(h))
            .when(self.height.is_none(), |el| el.flex_1().min_h_0())
            .flex()
            .flex_col()
            .border_1()
            .border_color(c.border_subtle)
            .rounded_md()
            .overflow_hidden()
            .bg(c.bg_secondary)
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::on_key_down))
            .on_mouse_move(cx.listener(|this, ev: &gpui::MouseMoveEvent, _, cx| {
                if let Some((ci, start_x, start_w)) = this.resizing_col {
                    let delta = f32::from(ev.position.x - start_x);
                    if let Some(col) = this.columns.get_mut(ci) {
                        col.width = (start_w + delta).clamp(col.min_width, 600.0);
                        cx.notify();
                    }
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, _| {
                    this.resizing_col = None;
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, _| {
                    this.resizing_col = None;
                }),
            )
            .children(toolbar)
            .child(
                div()
                    .id("data-table-hscroll")
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .overflow_x_scroll()
                    .child(
                        gpui::canvas(
                            |_, _, _| {},
                            move |bounds, _, window, cx| {
                                let w = f32::from(bounds.size.width);
                                let mut prev = vp_ref.lock();
                                if (*prev - w).abs() >= 1.0 {
                                    *prev = w;
                                    let ent = ent_vp.clone();
                                    window.defer(cx, move |_, cx| {
                                        ent.update(cx, |_, cx| cx.notify());
                                    });
                                }
                            },
                        )
                        .absolute()
                        .inset_0()
                        .size_full(),
                    )
                    .child(
                        div()
                            .w(px(render_total_w))
                            .h_full()
                            .flex()
                            .flex_col()
                            .child(header)
                            .child(body),
                    ),
            )
            .children(pagination_footer)
    }
}
