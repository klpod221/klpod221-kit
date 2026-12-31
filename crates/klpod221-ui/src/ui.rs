// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: MIT

pub mod badge;
pub mod button;
pub mod card;
#[cfg(feature = "code-editor")]
pub mod code_editor;
#[cfg(feature = "color-picker")]
pub mod color_picker;
pub mod context_menu;
pub mod data_table;
pub mod drawer;
#[cfg(feature = "env-var-editor")]
pub mod env_var_editor;
pub mod form;
pub mod icon;
pub mod kbd;
pub mod key_value_table;
pub mod list_row;
#[cfg(feature = "markdown")]
pub mod markdown;
pub mod modal;
pub mod pagination;
pub mod progress;
pub mod resize_handle;
pub mod select;
pub mod size;
pub mod status_bar;
pub mod tabs;
pub mod text_input;
pub mod toast;
pub mod tooltip;
pub mod tree_view;

pub use badge::Badge;
pub use button::Button;
pub use card::{divider, vertical_divider, Card, SectionHeader, SettingRow};
#[cfg(feature = "code-editor")]
pub use code_editor::{
    CodeEditor, CompletionContext, CompletionItem, CompletionKind, CompletionProvider,
    CompletionRange, CompletionResult,
};
#[cfg(feature = "color-picker")]
pub use color_picker::{parse_hex_color, ColorPicker};
pub use context_menu::{
    context_menu_store, render_context_menu_overlay, try_context_menu_store, ContextMenuItem,
    ContextMenuStore, ContextMenuStoreHandle,
};
pub use data_table::{
    compare_cells, format_row_csv, format_row_json, format_row_sql_insert, format_row_tsv,
    row_matches_filter, CellEdit, ColumnKeyKind, DataCell, DataColumn, DataSourceMode, DataTable,
    DataTableAction, SortDirection, SortState, TableQuery,
};
pub use drawer::{Drawer, DrawerPosition};
#[cfg(feature = "env-var-editor")]
pub use env_var_editor::EnvVarEditor;
pub use form::{
    alert_box, checkbox, chip, confirm_delete_button, empty_state, field_label, form_field,
    toggle_switch, AlertKind,
};
pub use icon::icon;
pub use kbd::Kbd;
pub use key_value_table::{KeyValueEntry, KeyValueTable};
pub use list_row::ListRow;
#[cfg(feature = "markdown")]
pub use markdown::{parse_inline_markdown, render_markdown, InlineSpan};
pub use modal::Modal;
pub use pagination::{page_item_range, Pagination};
pub use progress::{ProgressBar, ProgressTone};
pub use resize_handle::{ResizeAxis, ResizeHandle};
pub use select::{select_field, select_field_sized, SelectOption};
pub use size::ControlSize;
pub use status_bar::{StatusBar, StatusBarItem};
pub use tabs::{TabItem, TabVariant, Tabs};
pub use text_input::{TextInput, TextInputAction};
pub use toast::{render_toast_stack, ToastKind, ToastMessage};
pub use tooltip::{tooltip_view, with_tooltip, StatusPill, StatusPillTone};
pub use tree_view::TreeNode;
