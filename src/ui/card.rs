// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: MIT

use crate::theme::Theme;
use crate::ui::icon::icon;
use gpui::prelude::FluentBuilder;
use gpui::{div, px, AnyElement, App, Div, FontWeight, IntoElement, ParentElement, Styled, Window};

/// Horizontal 1px themed hairline divider.
pub fn divider(cx: &App) -> Div {
    let c = Theme::active(cx).colors;
    div().h(px(1.0)).w_full().bg(c.border_subtle)
}

/// Vertical 1px themed hairline divider.
pub fn vertical_divider(cx: &App) -> Div {
    let c = Theme::active(cx).colors;
    div().w(px(1.0)).h_full().bg(c.border_subtle)
}

/// Page/section header with optional leading icon and subtitle description.
#[derive(IntoElement)]
pub struct SectionHeader {
    title: String,
    icon_name: Option<&'static str>,
    description: Option<String>,
}

impl SectionHeader {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            icon_name: None,
            description: None,
        }
    }

    pub fn icon(mut self, icon_name: &'static str) -> Self {
        self.icon_name = Some(icon_name);
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

impl gpui::RenderOnce for SectionHeader {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::active(cx).colors;
        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_0p5()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .when_some(self.icon_name, |el, name| {
                        el.child(icon(name, 15.0, c.accent))
                    })
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(c.text_primary)
                            .child(self.title),
                    ),
            )
            .when_some(self.description, |el, desc| {
                el.child(div().text_xs().text_color(c.text_dim).child(desc))
            })
    }
}

/// Elevated themed container card for grouping related controls or settings.
#[derive(IntoElement)]
pub struct Card {
    title: Option<String>,
    description: Option<String>,
    compact: bool,
    children: Vec<AnyElement>,
}

impl Default for Card {
    fn default() -> Self {
        Self::new()
    }
}

impl Card {
    pub fn new() -> Self {
        Self {
            title: None,
            description: None,
            compact: false,
            children: Vec::new(),
        }
    }

    pub fn compact(mut self) -> Self {
        self.compact = true;
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = impl IntoElement>) -> Self {
        for child in children {
            self.children.push(child.into_any_element());
        }
        self
    }
}

impl gpui::RenderOnce for Card {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::active(cx).colors;
        let has_header = self.title.is_some() || self.description.is_some();

        let mut container = div()
            .w_full()
            .min_w_0()
            .rounded_lg()
            .bg(c.bg_secondary)
            .border_1()
            .border_color(c.border_subtle)
            .flex()
            .flex_col()
            .gap_3();

        container = if self.compact {
            container.p_2p5()
        } else {
            container.p_3p5()
        };

        if has_header {
            container = container.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_0p5()
                    .when_some(self.title, |el, title| {
                        el.child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(c.text_muted)
                                .child(title),
                        )
                    })
                    .when_some(self.description, |el, desc| {
                        el.child(div().text_xs().text_color(c.text_dim).child(desc))
                    }),
            );
        }

        container.children(self.children)
    }
}

/// Horizontal setting row with label/description on the left and a control on the right.
#[derive(IntoElement)]
pub struct SettingRow {
    title: String,
    description: Option<String>,
    control: Option<AnyElement>,
}

impl SettingRow {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            description: None,
            control: None,
        }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn control(mut self, control: impl IntoElement) -> Self {
        self.control = Some(control.into_any_element());
        self
    }
}

impl gpui::RenderOnce for SettingRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::active(cx).colors;
        div()
            .w_full()
            .min_w_0()
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(c.text_primary)
                            .child(self.title),
                    )
                    .when_some(self.description, |el, desc| {
                        el.child(div().text_xs().text_color(c.text_dim).child(desc))
                    }),
            )
            .when_some(self.control, |el, ctrl| el.child(ctrl))
    }
}
