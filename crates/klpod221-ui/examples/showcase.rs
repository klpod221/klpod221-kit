// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: MIT

//! Interactive showcase ("mini Storybook") for `klpod221-ui`.
//!
//! Run with:
//! `cargo run --example showcase`

use gpui::prelude::FluentBuilder;
use gpui::{
    div, px, size, App, AppContext, AssetSource, Bounds, ClipboardItem, Context, Entity,
    InteractiveElement, IntoElement, MouseButton, ParentElement, Render, SharedString,
    StatefulInteractiveElement, Styled, TaskExt, Window, WindowBounds, WindowOptions,
};
use klpod221_ui::theme::Theme;
use klpod221_ui::ui::{
    alert_box, checkbox, compare_cells, divider, empty_state, icon, render_context_menu_overlay,
    row_matches_filter, select_field_sized, toggle_switch, AlertKind, Badge, Button, Card,
    ContextMenuStore, ContextMenuStoreHandle, ControlSize, DataCell, DataColumn, DataTable,
    DataTableAction, Kbd, KeyValueEntry, KeyValueTable, ListRow, ProgressBar, SectionHeader,
    SelectOption, SettingRow, StatusBar, StatusBarItem, TabItem, Tabs, TableQuery, TextInput,
    TreeNode,
};
use klpod221_ui::UiKitAssets;

const VIRTUAL_DB_TOTAL: usize = 10_000;

fn virtual_db_row(i: usize) -> Vec<DataCell> {
    let roles = ["admin", "editor", "viewer", "maintainer"];
    let role = roles[i % roles.len()];
    let latency = if i.is_multiple_of(7) {
        DataCell::Null
    } else {
        DataCell::from(((i * 37) % 420 + 8).to_string())
    };
    let last_login = if i.is_multiple_of(5) {
        DataCell::Null
    } else {
        DataCell::from(format!("2026-12-{:02} {:02}:15", (i % 28) + 1, i % 24))
    };
    vec![
        DataCell::from(i.to_string()),
        DataCell::from(format!("user{i}@klpod221.com")),
        DataCell::from(role),
        latency,
        last_login,
    ]
}

fn query_virtual_db(q: &TableQuery) -> (Vec<Vec<DataCell>>, usize) {
    let needle = q.filter.to_ascii_lowercase();
    let mut rows: Vec<Vec<DataCell>> = (1..=VIRTUAL_DB_TOTAL)
        .map(virtual_db_row)
        .filter(|r| row_matches_filter(r, &needle))
        .collect();
    if let Some(sort) = q.sort {
        rows.sort_by(|a, b| {
            let ca = a.get(sort.column).unwrap_or(&DataCell::Null);
            let cb = b.get(sort.column).unwrap_or(&DataCell::Null);
            compare_cells(ca, cb, sort.direction)
        });
    }
    let total = rows.len();
    let start = (q.page.saturating_sub(1))
        .saturating_mul(q.page_size)
        .min(total);
    let end = start.saturating_add(q.page_size).min(total);
    (rows[start..end].to_vec(), total)
}

const ACCENTS: &[(&str, u32)] = &[
    ("Cyan", 0x0284c7),
    ("Violet", 0x8b5cf6),
    ("Emerald", 0x10b981),
    ("Amber", 0xf59e0b),
    ("Rose", 0xf43f5e),
];

struct Showcase {
    is_light: bool,
    accent_hex: u32,
    input_sm: Entity<TextInput>,
    input_md: Entity<TextInput>,
    input_lg: Entity<TextInput>,
    icon_filter: Entity<TextInput>,
    icon_names: Vec<String>,
    copied_icon: Option<String>,
    select_value: String,
    checked: bool,
    toggled: bool,
    active_tab: usize,
    active_nav: usize,
    selected_row: usize,
    kv_table: Entity<KeyValueTable>,
    data_table: Entity<DataTable>,
    tree_expanded: bool,
    tree_selected: String,
}

impl Showcase {
    fn new(cx: &mut Context<Self>) -> Self {
        let ctx_menu = cx.new(|_| ContextMenuStore::default());
        cx.set_global(ContextMenuStoreHandle(ctx_menu.clone()));
        cx.observe(&ctx_menu, |_, _, cx| cx.notify()).detach();

        let input_sm = cx.new(|cx| TextInput::new("Search (Sm)...", cx).sm());
        let input_md = cx.new(|cx| TextInput::new("Hostname or URL (Md)...", cx).md());
        let input_lg = cx.new(|cx| TextInput::new("Project name (Lg)...", cx).lg());
        let icon_filter = cx.new(|cx| {
            TextInput::new("Filter icons...", cx)
                .sm()
                .with_left_icon("search")
        });
        cx.observe(&icon_filter, |_, _, cx| cx.notify()).detach();

        let mut icon_names: Vec<String> = UiKitAssets
            .list("icons/")
            .unwrap_or_default()
            .into_iter()
            .filter_map(|p| {
                p.strip_prefix("icons/")
                    .and_then(|s| s.strip_suffix(".svg"))
                    .map(str::to_string)
            })
            .collect();
        icon_names.sort();

        let kv_table = cx.new(|cx| {
            KeyValueTable::new(
                vec![
                    KeyValueEntry::new("Content-Type", "application/json"),
                    KeyValueEntry::new("Authorization", "Bearer ***"),
                ],
                cx,
            )
        });
        let (initial_rows, initial_total) = query_virtual_db(&TableQuery {
            filter: String::new(),
            sort: None,
            page: 1,
            page_size: 25,
        });
        let data_table = cx.new(|cx| {
            let dt_ent = cx.entity().clone();
            let mut dt = DataTable::new(
                vec![
                    DataColumn::new("id", "id").width(72.0).align_right(),
                    DataColumn::new("email", "email").width(210.0),
                    DataColumn::new("role", "role").width(120.0),
                    DataColumn::new("latency_ms", "latency_ms")
                        .width(110.0)
                        .align_right(),
                    DataColumn::new("last_login", "last_login").width(170.0),
                ],
                Vec::new(),
                cx,
            )
            .table_name("users")
            .lazy_mode(true)
            .page_size(25)
            .editable(true)
            .height(px(320.0))
            .with_on_action(move |action, _, cx| {
                if let DataTableAction::QueryChanged(q) = action {
                    let (rows, total) = query_virtual_db(&q);
                    dt_ent.update(cx, |this, cx| this.set_page_data(rows, total, cx));
                }
            });
            dt.set_page_data(initial_rows, initial_total, cx);
            dt
        });
        Self {
            is_light: false,
            accent_hex: ACCENTS[0].1,
            input_sm,
            input_md,
            input_lg,
            icon_filter,
            icon_names,
            copied_icon: None,
            select_value: "https".to_string(),
            checked: true,
            toggled: true,
            active_tab: 0,
            active_nav: 0,
            selected_row: 0,
            kv_table,
            data_table,
            tree_expanded: true,
            tree_selected: "users".to_string(),
        }
    }

    fn apply_theme(&self, cx: &mut App) {
        let base = if self.is_light {
            Theme::light()
        } else {
            Theme::dark()
        };
        cx.set_global(base.with_accent(self.accent_hex).with_resolved_ui_font(cx));
    }

    fn section_card(title: &str, theme: &Theme, content: impl IntoElement) -> impl IntoElement {
        let c = &theme.colors;
        div()
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .rounded_lg()
            .bg(c.bg_secondary)
            .border_1()
            .border_color(c.border_subtle)
            .child(
                div()
                    .text_xs()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(c.text_muted)
                    .child(title.to_uppercase()),
            )
            .child(content)
    }
}

impl Render for Showcase {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::active(cx);
        let c = &theme.colors;
        let entity_mode = cx.entity().clone();
        let entity_check = cx.entity().clone();
        let entity_toggle = cx.entity().clone();

        let accent_buttons = ACCENTS.iter().map(|&(name, hex)| {
            let active = self.accent_hex == hex;
            let ent = cx.entity().clone();
            Button::new(format!("accent-{name}"), name)
                .sm()
                .active(active)
                .on_click(move |_, cx| {
                    ent.update(cx, |this, cx| {
                        this.accent_hex = hex;
                        this.apply_theme(cx);
                        cx.notify();
                    });
                })
        });

        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .pb_3()
            .border_b_1()
            .border_color(c.border_subtle)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_0p5()
                    .child(
                        div()
                            .text_lg()
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(c.text_primary)
                            .child("klpod221-ui Showcase"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(c.text_muted)
                            .child("Dynamic Theme + Ant Design-style ControlSize (Xs..Xl)"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .children(accent_buttons)
                    .child(
                        Button::new(
                            "toggle-mode",
                            if self.is_light { "Light" } else { "Dark" },
                        )
                        .primary()
                        .sm()
                        .on_click(move |_, cx| {
                            entity_mode.update(cx, |this, cx| {
                                this.is_light = !this.is_light;
                                this.apply_theme(cx);
                                cx.notify();
                            });
                        }),
                    ),
            );

        let button_variants = div()
            .flex()
            .items_center()
            .gap_2()
            .flex_wrap()
            .child(Button::new("btn-primary", "Primary").primary())
            .child(Button::new("btn-secondary", "Secondary"))
            .child(Button::new("btn-active", "Active").active(true))
            .child(Button::new("btn-danger", "Danger").danger())
            .child(Button::new("btn-ghost", "Ghost").ghost());

        let button_sizes = div()
            .flex()
            .items_center()
            .gap_2()
            .flex_wrap()
            .child(Button::new("sz-xs", "Xs (22px)").primary().xs())
            .child(Button::new("sz-sm", "Sm (26px)").primary().sm())
            .child(Button::new("sz-md", "Md (30px)").primary().md())
            .child(Button::new("sz-lg", "Lg (36px)").primary().lg())
            .child(Button::new("sz-xl", "Xl (42px)").primary().xl());

        let aligned_rows = div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(div().flex_1().child(self.input_sm.clone()))
                    .child(Button::new("go-sm", "Run Sm").primary().sm()),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(div().flex_1().child(self.input_md.clone()))
                    .child(Button::new("go-md", "Connect Md").primary().md()),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(div().flex_1().child(self.input_lg.clone()))
                    .child(Button::new("go-lg", "Create Lg").primary().lg()),
            );

        let badges_and_forms = div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .flex_wrap()
                    .child(Badge::new("Accent").accent().size(ControlSize::Sm))
                    .child(Badge::new("Success").success().size(ControlSize::Sm))
                    .child(Badge::new("Danger").danger().size(ControlSize::Sm))
                    .child(Badge::new("Neutral").size(ControlSize::Md)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_6()
                    .child(checkbox(
                        "chk-demo",
                        "Enable auto-sync",
                        self.checked,
                        move |_, cx| {
                            entity_check.update(cx, |this, cx| {
                                this.checked = !this.checked;
                                cx.notify();
                            });
                        },
                    ))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(toggle_switch("tgl-demo", self.toggled, move |_, cx| {
                                entity_toggle.update(cx, |this, cx| {
                                    this.toggled = !this.toggled;
                                    cx.notify();
                                });
                            }))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(c.text_secondary)
                                    .child("Keep running in background"),
                            ),
                    ),
            )
            .child(alert_box(
                AlertKind::Info,
                "All controls share the exact same ControlSize tokens and react immediately to Theme::with_accent() and Dark/Light mode.",
            ));

        let ent_tab = cx.entity().clone();
        let ent_nav = cx.entity().clone();
        let ent_row = cx.entity().clone();
        let ent_set_toggle = cx.entity().clone();

        let tabs_demo = div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                Tabs::underline()
                    .items(["Overview", "Activity", "Settings"].into_iter().enumerate().map(|(i, label)| {
                        let ent = ent_tab.clone();
                        TabItem::new(format!("utab-{i}"), label)
                            .active(self.active_tab == i)
                            .on_click(move |_, cx| {
                                ent.update(cx, |this, cx| {
                                    this.active_tab = i;
                                    cx.notify();
                                });
                            })
                    })),
            )
            .child(
                Tabs::pill()
                    .items(["Databases", "Devices", "Logs"].into_iter().enumerate().map(|(i, label)| {
                        let ent = ent_tab.clone();
                        let mut item = TabItem::new(format!("ptab-{i}"), label)
                            .active(self.active_tab == i)
                            .on_click(move |_, cx| {
                                ent.update(cx, |this, cx| {
                                    this.active_tab = i;
                                    cx.notify();
                                });
                            });
                        if i == 2 {
                            item = item.badge("3");
                        }
                        item
                    }))
                    .trailing(Button::new("tab-refresh", "Refresh").sm().icon("refresh-cw")),
            )
            .child(
                div()
                    .flex()
                    .gap_4()
                    .child(
                        Tabs::vertical()
                            .width(px(190.0))
                            .item(
                                TabItem::new("vtab-0", "General")
                                    .icon("settings")
                                    .active(self.active_nav == 0)
                                    .on_click({
                                        let ent = ent_nav.clone();
                                        move |_, cx| {
                                            ent.update(cx, |this, cx| {
                                                this.active_nav = 0;
                                                cx.notify();
                                            });
                                        }
                                    }),
                            )
                            .item(
                                TabItem::new("vtab-1", "Sync")
                                    .icon("cloud")
                                    .dot_success(true)
                                    .active(self.active_nav == 1)
                                    .on_click({
                                        let ent = ent_nav.clone();
                                        move |_, cx| {
                                            ent.update(cx, |this, cx| {
                                                this.active_nav = 1;
                                                cx.notify();
                                            });
                                        }
                                    }),
                            )
                            .divider()
                            .item(
                                TabItem::new("vtab-2", "Updates")
                                    .icon("download")
                                    .badge("1")
                                    .active(self.active_nav == 2)
                                    .on_click(move |_, cx| {
                                        ent_nav.update(cx, |this, cx| {
                                            this.active_nav = 2;
                                            cx.notify();
                                        });
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(
                                SectionHeader::new("General Settings")
                                    .icon("settings")
                                    .description("Reusable Card, SectionHeader, SettingRow & divider."),
                            )
                            .child(
                                Card::new()
                                    .child(
                                        SettingRow::new("Keep Running in Background")
                                            .description("Keep background services alive in the system tray.")
                                            .control(toggle_switch(
                                                "card-tgl-demo",
                                                self.toggled,
                                                move |_, cx| {
                                                    ent_set_toggle.update(cx, |this, cx| {
                                                        this.toggled = !this.toggled;
                                                        cx.notify();
                                                    });
                                                },
                                            )),
                                    )
                                    .child(divider(cx))
                                    .child(
                                        SettingRow::new("Check for Updates")
                                            .description("Latest version v0.2.0 is up to date.")
                                            .control(Button::new("card-upd", "Check").sm()),
                                    ),
                            ),
                    ),
            );

        let progress_demo = div()
            .flex()
            .flex_col()
            .gap_2p5()
            .child(ProgressBar::new(0.65).size(ControlSize::Sm))
            .child(ProgressBar::new(0.92).success().size(ControlSize::Md))
            .child(ProgressBar::new(0.50).warning().size(ControlSize::Md))
            .child(ProgressBar::new(0.28).danger().size(ControlSize::Lg));

        let list_and_kbd_demo = div()
            .flex()
            .flex_col()
            .gap_1p5()
            .children(
                [
                    ("Open Command Palette", "Ctrl+Shift+P"),
                    ("Toggle Sidebar", "Ctrl+B"),
                    ("New Tab", "Ctrl+T"),
                ]
                .into_iter()
                .enumerate()
                .map(|(idx, (label, shortcut))| {
                    let ent = ent_row.clone();
                    ListRow::new(format!("demo-row-{idx}"))
                        .selected(self.selected_row == idx)
                        .leading(div().text_xs().text_color(c.text_primary).child(label))
                        .trailing(Kbd::new(shortcut))
                        .on_click(move |_, cx| {
                            ent.update(cx, |this, cx| {
                                this.selected_row = idx;
                                cx.notify();
                            });
                        })
                }),
            );

        let ent_select = cx.entity().clone();
        let select_and_empty_demo = div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .w(px(260.0))
                    .child(select_field_sized(
                        "showcase-protocol-select",
                        vec![
                            SelectOption::new("https", "HTTPS"),
                            SelectOption::new("http", "HTTP"),
                            SelectOption::new("ws", "WebSocket"),
                            SelectOption::new("mcp", "MCP"),
                        ],
                        Some(self.select_value.clone()),
                        "Select protocol...",
                        Some("globe"),
                        ControlSize::Sm,
                        move |val, _, cx| {
                            ent_select.update(cx, |this, cx| {
                                this.select_value = val;
                                cx.notify();
                            });
                        },
                    )),
            )
            .child(divider(cx))
            .child(empty_state(
                "database",
                "No items yet",
                "Empty state preview — adapts automatically to Dark/Light mode.",
                None,
            ));

        let filter_q = self.icon_filter.read(cx).value().trim().to_ascii_lowercase();
        let total_icons = self.icon_names.len();
        let filtered_icons: Vec<String> = self
            .icon_names
            .iter()
            .filter(|name| filter_q.is_empty() || name.to_ascii_lowercase().contains(&filter_q))
            .cloned()
            .collect();
        let shown_icons = filtered_icons.len();
        let copied_icon = self.copied_icon.clone();
        let ent_icon = cx.entity().clone();
        let hover_bg = c.surface_hover;

        let icons_gallery = div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(div().w(px(240.0)).child(self.icon_filter.clone()))
                    .child(
                        div()
                            .text_xs()
                            .text_color(c.text_muted)
                            .child(format!("{shown_icons}/{total_icons} icons (click to copy)")),
                    )
                    .when_some(copied_icon, |el, name| {
                        el.child(Badge::new(format!("Copied: {name}")).xs().success())
                    }),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .children(filtered_icons.into_iter().map(|name| {
                        let name_copy = name.clone();
                        let ent_c = ent_icon.clone();
                        div()
                            .id(SharedString::from(format!("icon-tile-{name}")))
                            .w(px(116.0))
                            .px_2()
                            .py_2()
                            .rounded_md()
                            .border_1()
                            .border_color(c.border_subtle)
                            .bg(c.bg_primary)
                            .hover(move |s| s.bg(hover_bg))
                            .cursor_pointer()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_1p5()
                            .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(name_copy.clone()));
                                let copied = name_copy.clone();
                                ent_c.update(cx, |this, cx| {
                                    this.copied_icon = Some(copied);
                                    cx.notify();
                                });
                            })
                            .child(icon(&name, 16.0, c.text_primary))
                            .child(
                                div()
                                    .w_full()
                                    .truncate()
                                    .text_center()
                                    .text_xs()
                                    .text_color(c.text_muted)
                                    .child(name),
                            )
                    })),
            );

        let data_table_demo = div().flex().flex_col().child(self.data_table.clone());

        let tree_expanded = self.tree_expanded;
        let tree_selected = self.tree_selected.clone();
        let ent_tree_tog = cx.entity().clone();
        let mut tree_demo = div().flex().flex_col().gap_0p5().child(
            TreeNode::new("tree-db", "prod-postgres")
                .depth(0)
                .icon("database")
                .expandable(true)
                .expanded(tree_expanded)
                .badge("pg17")
                .on_toggle(move |_, cx| {
                    ent_tree_tog.update(cx, |this, cx| {
                        this.tree_expanded = !this.tree_expanded;
                        cx.notify();
                    });
                }),
        );
        if tree_expanded {
            tree_demo = tree_demo
                .child(
                    TreeNode::new("tree-schema", "public")
                        .depth(1)
                        .icon("folder-open")
                        .expandable(true)
                        .expanded(true),
                )
                .children(["users", "orders", "sessions"].into_iter().map(|tbl| {
                    let tbl_id = tbl.to_string();
                    let is_sel = tree_selected == tbl;
                    let ent_sel = cx.entity().clone();
                    TreeNode::new(SharedString::from(format!("tree-tbl-{tbl}")), tbl)
                        .depth(2)
                        .icon("layers")
                        .selected(is_sel)
                        .on_click(move |_, cx| {
                            let sel = tbl_id.clone();
                            ent_sel.update(cx, |this, cx| {
                                this.tree_selected = sel;
                                cx.notify();
                            });
                        })
                }));
        }

        let mut root = div()
            .id("showcase-root")
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_y_scroll()
            .bg(c.bg_primary);
        if let Some(ui_font) = theme.ui_font_family() {
            root = root.font_family(ui_font.clone());
        }
        let body = root
            .p_6()
            .flex()
            .flex_col()
            .gap_4()
            .child(header)
            .child(Self::section_card(
                "Tabs (Underline, Pill, Vertical) & Settings Card",
                &theme,
                tabs_demo,
            ))
            .child(Self::section_card(
                "Buttons — Variants",
                &theme,
                button_variants,
            ))
            .child(Self::section_card(
                "Buttons — ControlSize Scale",
                &theme,
                button_sizes,
            ))
            .child(Self::section_card(
                "Aligned Input + Button Rows",
                &theme,
                aligned_rows,
            ))
            .child(Self::section_card(
                "ProgressBar",
                &theme,
                progress_demo,
            ))
            .child(Self::section_card(
                "KeyValueTable",
                &theme,
                self.kv_table.clone(),
            ))
            .child(Self::section_card(
                "ListRow & Kbd",
                &theme,
                list_and_kbd_demo,
            ))
            .child(Self::section_card(
                "Badges, Form Controls & Alert",
                &theme,
                badges_and_forms,
            ))
            .child(Self::section_card(
                "DataTable & Pagination (right-click row to copy TSV/JSON)",
                &theme,
                data_table_demo,
            ))
            .child(Self::section_card(
                "TreeView (DB Schema / Mail Folders)",
                &theme,
                tree_demo,
            ))
            .child(Self::section_card(
                "Select & EmptyState",
                &theme,
                select_and_empty_demo,
            ))
            .child(Self::section_card(
                "Bundled Icons (UiKitAssets)",
                &theme,
                icons_gallery,
            ));

        let status_bar = StatusBar::new()
            .left(
                StatusBarItem::new("Connected")
                    .dot(gpui::rgb(0x10b981))
                    .accent(),
            )
            .left(StatusBarItem::new("klpod221-kit v0.4.0").icon("layers"))
            .right(StatusBarItem::new("10,000 rows (lazy)").icon("database"))
            .right(StatusBarItem::new(if self.is_light { "Light" } else { "Dark" }));

        div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .child(body)
            .child(status_bar)
            .children(render_context_menu_overlay(window, cx))
    }
}

fn main() {
    gpui_platform::application()
        .with_assets(UiKitAssets)
        .run(|cx: &mut App| {
        cx.set_global(
            Theme::dark()
                .with_accent(ACCENTS[0].1)
                .with_resolved_ui_font(cx),
        );
        let bounds = Bounds::centered(None, size(px(960.0), px(720.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(gpui::TitlebarOptions {
                    title: Some("klpod221-ui Showcase".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |_, cx| cx.new(Showcase::new),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
