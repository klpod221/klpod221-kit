// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: MIT

use crate::theme::Theme;
use crate::ui::button::Button;
use crate::ui::context_menu::{try_context_menu_store, ContextMenuItem};
use crate::ui::icon::icon;
use crate::ui::size::ControlSize;
use crate::ui::text_input::{TextInput, TextInputAction};
use gpui::prelude::FluentBuilder;
use gpui::{
    div, px, App, AppContext, ClipboardItem, Context, Entity, FontWeight, InteractiveElement,
    IntoElement, MouseButton, ParentElement, Render, SharedString, Styled, Window,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

type ChangeHandler = Arc<dyn Fn(&mut Window, &mut App) + Send + Sync>;

/// Serializable row model for [`KeyValueTable`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyValueEntry {
    pub enabled: bool,
    pub key: String,
    pub value: String,
    #[serde(default)]
    pub description: String,
}

impl Default for KeyValueEntry {
    fn default() -> Self {
        Self {
            enabled: true,
            key: String::new(),
            value: String::new(),
            description: String::new(),
        }
    }
}

impl KeyValueEntry {
    pub fn new(key: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            enabled: true,
            key: key.into(),
            value: value.into(),
            description: String::new(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.key.is_empty() && self.value.is_empty() && self.description.is_empty()
    }
}

struct TableRow {
    id: u64,
    enabled: bool,
    key: Entity<TextInput>,
    value: Entity<TextInput>,
    description: Entity<TextInput>,
}

/// Reusable key-value table with enable/disable checkboxes, optional description column,
/// optional secret value masking, delete buttons, and automatic trailing empty row.
pub struct KeyValueTable {
    rows: Vec<TableRow>,
    next_id: u64,
    show_description: bool,
    secret_values: bool,
    key_placeholder: String,
    value_placeholder: String,
    desc_placeholder: String,
    on_change: Option<ChangeHandler>,
}

impl KeyValueTable {
    pub fn new(initial: Vec<KeyValueEntry>, cx: &mut Context<Self>) -> Self {
        let mut this = Self {
            rows: Vec::new(),
            next_id: 1,
            show_description: true,
            secret_values: false,
            key_placeholder: "Key".to_string(),
            value_placeholder: "Value".to_string(),
            desc_placeholder: "Description".to_string(),
            on_change: None,
        };
        this.load_entries(initial, cx);
        this
    }

    pub fn with_description(mut self, show: bool) -> Self {
        self.show_description = show;
        self
    }

    pub fn with_secret_values(mut self, secret: bool) -> Self {
        self.secret_values = secret;
        self
    }

    pub fn with_placeholders(
        mut self,
        key: impl Into<String>,
        value: impl Into<String>,
        desc: impl Into<String>,
    ) -> Self {
        self.key_placeholder = key.into();
        self.value_placeholder = value.into();
        self.desc_placeholder = desc.into();
        self
    }

    pub fn with_on_change(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + Send + Sync + 'static,
    ) -> Self {
        self.on_change = Some(Arc::new(handler));
        self
    }

    fn create_row(&mut self, entry: KeyValueEntry, cx: &mut Context<Self>) -> TableRow {
        let id = self.next_id;
        self.next_id += 1;

        let table_ent_k = cx.entity().clone();
        let key_ph = self.key_placeholder.clone();
        let key = cx.new(|cx| {
            let mut input = TextInput::new(key_ph, cx)
                .size(ControlSize::Sm)
                .with_on_event(move |action, window, cx| {
                    if matches!(action, TextInputAction::Changed) {
                        let cb = table_ent_k.update(cx, |this, cx| {
                            this.ensure_trailing_empty(cx);
                            cx.notify();
                            this.on_change.clone()
                        });
                        if let Some(cb) = cb {
                            cb(window, cx);
                        }
                    }
                });
            input.set_value(entry.key, cx);
            input
        });

        let table_ent_v = cx.entity().clone();
        let val_ph = self.value_placeholder.clone();
        let secret = self.secret_values;
        let value = cx.new(|cx| {
            let mut input = TextInput::new(val_ph, cx)
                .size(ControlSize::Sm)
                .password(secret)
                .with_on_event(move |action, window, cx| {
                    if matches!(action, TextInputAction::Changed) {
                        let cb = table_ent_v.update(cx, |this, cx| {
                            this.ensure_trailing_empty(cx);
                            cx.notify();
                            this.on_change.clone()
                        });
                        if let Some(cb) = cb {
                            cb(window, cx);
                        }
                    }
                });
            input.set_value(entry.value, cx);
            input
        });

        let table_ent_d = cx.entity().clone();
        let desc_ph = self.desc_placeholder.clone();
        let description = cx.new(|cx| {
            let mut input = TextInput::new(desc_ph, cx)
                .size(ControlSize::Sm)
                .with_on_event(move |action, window, cx| {
                    if matches!(action, TextInputAction::Changed) {
                        let cb = table_ent_d.update(cx, |this, cx| {
                            this.ensure_trailing_empty(cx);
                            cx.notify();
                            this.on_change.clone()
                        });
                        if let Some(cb) = cb {
                            cb(window, cx);
                        }
                    }
                });
            input.set_value(entry.description, cx);
            input
        });

        TableRow {
            id,
            enabled: entry.enabled,
            key,
            value,
            description,
        }
    }

    fn load_entries(&mut self, entries: Vec<KeyValueEntry>, cx: &mut Context<Self>) {
        self.rows.clear();
        for entry in entries {
            let row = self.create_row(entry, cx);
            self.rows.push(row);
        }
        self.ensure_trailing_empty_raw(cx);
    }

    fn ensure_trailing_empty_raw(&mut self, cx: &mut Context<Self>) {
        if self.rows.is_empty() {
            let row = self.create_row(KeyValueEntry::default(), cx);
            self.rows.push(row);
        }
    }

    fn ensure_trailing_empty(&mut self, cx: &mut Context<Self>) {
        let last_has_content = self.rows.last().is_some_and(|r| {
            !r.key.read(cx).value().is_empty()
                || !r.value.read(cx).value().is_empty()
                || !r.description.read(cx).value().is_empty()
        });
        if self.rows.is_empty() || last_has_content {
            let row = self.create_row(KeyValueEntry::default(), cx);
            self.rows.push(row);
        }
    }

    /// Replaces all table rows from external state (e.g. URL query sync or tab switch).
    pub fn set_entries(&mut self, entries: Vec<KeyValueEntry>, cx: &mut Context<Self>) {
        self.load_entries(entries, cx);
        cx.notify();
    }

    /// Returns all non-empty entries currently in the table.
    pub fn entries(&self, cx: &App) -> Vec<KeyValueEntry> {
        self.rows
            .iter()
            .filter_map(|r| {
                let entry = KeyValueEntry {
                    enabled: r.enabled,
                    key: r.key.read(cx).value().to_string(),
                    value: r.value.read(cx).value().to_string(),
                    description: r.description.read(cx).value().to_string(),
                };
                (!entry.is_empty()).then_some(entry)
            })
            .collect()
    }

    pub fn add_empty_row(&mut self, cx: &mut Context<Self>) {
        let row = self.create_row(KeyValueEntry::default(), cx);
        self.rows.push(row);
        cx.notify();
    }

    pub fn remove_row(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        self.rows.retain(|r| r.id != id);
        self.ensure_trailing_empty_raw(cx);
        let cb = self.on_change.clone();
        cx.notify();
        if let Some(cb) = cb {
            cb(window, cx);
        }
    }

    pub fn toggle_row(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(row) = self.rows.iter_mut().find(|r| r.id == id) {
            row.enabled = !row.enabled;
        }
        let cb = self.on_change.clone();
        cx.notify();
        if let Some(cb) = cb {
            cb(window, cx);
        }
    }

    pub fn duplicate_row(&mut self, id: u64, window: &mut Window, cx: &mut Context<Self>) {
        let Some(pos) = self.rows.iter().position(|r| r.id == id) else {
            return;
        };
        let entry = {
            let r = &self.rows[pos];
            KeyValueEntry {
                enabled: r.enabled,
                key: r.key.read(cx).value().to_string(),
                value: r.value.read(cx).value().to_string(),
                description: r.description.read(cx).value().to_string(),
            }
        };
        let new_row = self.create_row(entry, cx);
        self.rows.insert(pos + 1, new_row);
        self.ensure_trailing_empty(cx);
        let cb = self.on_change.clone();
        cx.notify();
        if let Some(cb) = cb {
            cb(window, cx);
        }
    }
}

impl Render for KeyValueTable {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Theme::active(cx).colors;
        let show_desc = self.show_description;
        let row_count = self.rows.len();

        div()
            .w_full()
            .flex()
            .flex_col()
            .border_1()
            .border_color(c.border_subtle)
            .rounded_md()
            .overflow_hidden()
            // Header row
            .child(
                div()
                    .h(px(28.0))
                    .w_full()
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_2()
                    .bg(c.bg_tertiary)
                    .border_b_1()
                    .border_color(c.border_subtle)
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(c.text_muted)
                    .child(div().w(px(20.0)).flex_shrink_0())
                    .child(div().flex_1().child(self.key_placeholder.clone()))
                    .child(div().flex_1().child(self.value_placeholder.clone()))
                    .when(show_desc, |el| {
                        el.child(div().flex_1().child(self.desc_placeholder.clone()))
                    })
                    .child(div().w(px(24.0)).flex_shrink_0()),
            )
            // Data rows
            .children(self.rows.iter().enumerate().map(|(idx, row)| {
                let id = row.id;
                let enabled = row.enabled;
                let is_last = idx + 1 == row_count;
                let row_ent_toggle = cx.entity().clone();
                let row_ent_del = cx.entity().clone();
                let row_ent_ctx = cx.entity().clone();
                let key_text = row.key.read(cx).value().to_string();
                let val_text = row.value.read(cx).value().to_string();
                let secret_values = self.secret_values;

                let check_box = div()
                    .id(SharedString::from(format!("kv-chk-{id}")))
                    .w(px(16.0))
                    .h(px(16.0))
                    .flex_shrink_0()
                    .rounded_sm()
                    .border_1()
                    .border_color(if enabled {
                        c.accent_border
                    } else {
                        c.border_strong
                    })
                    .bg(if enabled { c.accent_bg } else { c.bg_input })
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .when(enabled, |el| el.child(icon("check", 11.0, c.accent)))
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        row_ent_toggle.update(cx, |this, cx| this.toggle_row(id, window, cx));
                        cx.stop_propagation();
                    });

                div()
                    .id(SharedString::from(format!("kv-row-{id}")))
                    .w_full()
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_2()
                    .py_1()
                    .bg(c.bg_secondary)
                    .when(!is_last, |el| el.border_b_1().border_color(c.border_subtle))
                    .on_mouse_down(MouseButton::Right, move |ev, _window, cx| {
                        let Some(store) = try_context_menu_store(cx) else {
                            return;
                        };
                        cx.stop_propagation();
                        let mut items = Vec::new();
                        if !key_text.is_empty() {
                            let k = key_text.clone();
                            items.push(
                                ContextMenuItem::new("kv-copy-key", "Copy Key", move |_, cx| {
                                    cx.write_to_clipboard(ClipboardItem::new_string(k.clone()));
                                })
                                .icon("copy"),
                            );
                        }
                        if !val_text.is_empty() && !secret_values {
                            let v = val_text.clone();
                            items.push(
                                ContextMenuItem::new("kv-copy-val", "Copy Value", move |_, cx| {
                                    cx.write_to_clipboard(ClipboardItem::new_string(v.clone()));
                                })
                                .icon("copy"),
                            );
                        }
                        let ent_dup = row_ent_ctx.clone();
                        let mut dup_item =
                            ContextMenuItem::new("kv-dup", "Duplicate Row", move |window, cx| {
                                ent_dup.update(cx, |this, cx| this.duplicate_row(id, window, cx));
                            })
                            .icon("copy-plus");
                        if !items.is_empty() {
                            dup_item = dup_item.divider_before();
                        }
                        items.push(dup_item);
                        let ent_del_ctx = row_ent_ctx.clone();
                        items.push(
                            ContextMenuItem::new("kv-del", "Delete Row", move |window, cx| {
                                ent_del_ctx
                                    .update(cx, |this, cx| this.remove_row(id, window, cx));
                            })
                            .icon("trash-2")
                            .danger(true)
                            .divider_before(),
                        );
                        let pos = ev.position;
                        store.update(cx, |m, cx| m.show(pos, items, cx));
                    })
                    .child(div().w(px(20.0)).flex_shrink_0().flex().justify_center().child(check_box))
                    .child(div().flex_1().min_w_0().child(row.key.clone()))
                    .child(div().flex_1().min_w_0().child(row.value.clone()))
                    .when(show_desc, |el| {
                        el.child(div().flex_1().min_w_0().child(row.description.clone()))
                    })
                    .child(
                        div().w(px(24.0)).flex_shrink_0().flex().justify_center().child(
                            Button::icon_only(
                                SharedString::from(format!("kv-del-{id}")),
                                "trash-2",
                            )
                            .xs()
                            .on_click(move |window, cx| {
                                row_ent_del.update(cx, |this, cx| this.remove_row(id, window, cx));
                            }),
                        ),
                    )
            }))
    }
}
