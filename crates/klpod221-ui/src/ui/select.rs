// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: MIT

use crate::theme::Theme;
use crate::ui::context_menu::{context_menu_store, ContextMenuItem};
use crate::ui::icon::icon;
use crate::ui::size::ControlSize;
use gpui::prelude::FluentBuilder;
use gpui::{
    div, px, App, InteractiveElement, IntoElement, MouseButton, ParentElement, SharedString,
    Styled, Window,
};
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct SelectOption {
    pub value: String,
    pub label: String,
}

impl SelectOption {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
        }
    }
}

type SelectHandler = Arc<dyn Fn(String, &mut Window, &mut App) + 'static>;

#[derive(IntoElement)]
struct SelectField {
    id: SharedString,
    options: Vec<SelectOption>,
    selected_value: Option<String>,
    placeholder: String,
    left_icon: Option<&'static str>,
    size: ControlSize,
    on_select: SelectHandler,
}

impl gpui::RenderOnce for SelectField {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::active(cx).colors;
        let selected_label = self
            .selected_value
            .as_deref()
            .and_then(|v| self.options.iter().find(|o| o.value == v))
            .map(|o| o.label.clone());
        let has_value = selected_label.is_some();
        let display_text = selected_label.unwrap_or(self.placeholder);
        let icon_size = self.size.icon_size_px();
        let border_hover = c.border_input_hover;
        let options = self.options;
        let selected_value = self.selected_value;
        let on_select = self.on_select;

        div()
            .id(self.id)
            .w_full()
            .h(px(self.size.height_px()))
            .px(px(self.size.padding_x_px()))
            .rounded(px(self.size.radius_px()))
            .text_size(px(self.size.font_size_px()))
            .line_height(px(self.size.line_height_px()))
            .bg(c.bg_input)
            .border_1()
            .border_color(c.border_input)
            .hover(move |s| s.border_color(border_hover))
            .cursor_pointer()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(self.size.gap_px()))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap(px(self.size.gap_px()))
                    .when_some(self.left_icon, |el, name| {
                        el.child(icon(name, icon_size, c.text_muted))
                    })
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_color(if has_value {
                                c.text_primary
                            } else {
                                c.text_muted
                            })
                            .child(display_text),
                    ),
            )
            .child(icon("chevron-down", 13.0, c.text_muted))
            .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                let pos = event.position;
                let items: Vec<ContextMenuItem> = options
                    .iter()
                    .enumerate()
                    .map(|(i, opt)| {
                        let is_sel = selected_value.as_deref() == Some(opt.value.as_str());
                        let val = opt.value.clone();
                        let cb = on_select.clone();
                        let mut item = ContextMenuItem::new(
                            format!("sel-opt-{i}-{}", opt.value),
                            opt.label.clone(),
                            move |window, cx| {
                                cb(val.clone(), window, cx);
                            },
                        );
                        if is_sel {
                            item = item.icon("check");
                        }
                        item
                    })
                    .collect();
                context_menu_store(cx).update(cx, |m, cx| m.show(pos, items, cx));
                cx.stop_propagation();
            })
    }
}

pub fn select_field(
    id: impl Into<SharedString>,
    options: Vec<SelectOption>,
    selected_value: Option<String>,
    placeholder: impl Into<String>,
    left_icon: Option<&'static str>,
    compact: bool,
    on_select: impl Fn(String, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    let size = if compact {
        ControlSize::Sm
    } else {
        ControlSize::Md
    };
    select_field_sized(
        id,
        options,
        selected_value,
        placeholder,
        left_icon,
        size,
        on_select,
    )
}

pub fn select_field_sized(
    id: impl Into<SharedString>,
    options: Vec<SelectOption>,
    selected_value: Option<String>,
    placeholder: impl Into<String>,
    left_icon: Option<&'static str>,
    size: ControlSize,
    on_select: impl Fn(String, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    SelectField {
        id: id.into(),
        options,
        selected_value,
        placeholder: placeholder.into(),
        left_icon,
        size,
        on_select: Arc::new(on_select),
    }
}
