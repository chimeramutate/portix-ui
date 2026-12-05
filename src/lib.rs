//! Portix's UI kit on top of portix-gpui: the theme, the workspace shell
//! (top bar, icon rail, side panel) and the small components the screens
//! share. It holds no app state and does no I/O: callers own the data and
//! attach their own click handlers to the elements returned here.
//!
//! Apps depend on this crate only; `portix_ui::gpui` is the gpui it is built on.

mod theme;

use std::borrow::Cow;

pub use gpui;
use gpui::{
    AnyView, App, Application, AssetSource, Div, ElementId, FontWeight, Hsla, SharedString,
    Stateful, Window, div, prelude::*, px, rgb, svg,
};
pub use theme::{Appearance, DARK, LIGHT, Palette, appearance, palette, palette_for, set_appearance};

/// Width of the icon rail, as in the Flutter app.
pub const RAIL_WIDTH: f32 = 48.;
/// Width of the side panel next to the rail.
pub const SIDE_PANEL_WIDTH: f32 = 240.;
/// Windows narrower than this hide the side panel, leaving room for content.
pub const SIDE_PANEL_MIN_WINDOW_WIDTH: f32 = 760.;

/// An application with the kit's icons loaded. Use it in place of
/// `Application::new()`.
pub fn application() -> Application {
    Application::new().with_assets(Assets)
}

/// Material icons (Apache-2.0), the same set the Flutter app uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    List,
    Terminal,
    Computer,
    Cable,
    Cube,
    ManageSearch,
    Server,
    Folder,
}

impl Icon {
    fn path(self) -> &'static str {
        match self {
            Icon::List => "icons/format_list_bulleted.svg",
            Icon::Terminal => "icons/terminal.svg",
            Icon::Computer => "icons/computer.svg",
            Icon::Cable => "icons/cable.svg",
            Icon::Cube => "icons/view_in_ar.svg",
            Icon::ManageSearch => "icons/manage_search.svg",
            Icon::Server => "icons/dns.svg",
            Icon::Folder => "icons/folder.svg",
        }
    }

    /// The icon at `size` px in `color`.
    pub fn render(self, size: f32, color: impl Into<Hsla>) -> gpui::Svg {
        svg().path(self.path()).size(px(size)).text_color(color)
    }
}

struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        let bytes: &'static [u8] = match path {
            "icons/format_list_bulleted.svg" => include_bytes!("../assets/icons/format_list_bulleted.svg"),
            "icons/terminal.svg" => include_bytes!("../assets/icons/terminal.svg"),
            "icons/computer.svg" => include_bytes!("../assets/icons/computer.svg"),
            "icons/cable.svg" => include_bytes!("../assets/icons/cable.svg"),
            "icons/view_in_ar.svg" => include_bytes!("../assets/icons/view_in_ar.svg"),
            "icons/manage_search.svg" => include_bytes!("../assets/icons/manage_search.svg"),
            "icons/dns.svg" => include_bytes!("../assets/icons/dns.svg"),
            "icons/folder.svg" => include_bytes!("../assets/icons/folder.svg"),
            _ => return Ok(None),
        };
        Ok(Some(Cow::Borrowed(bytes)))
    }

    fn list(&self, _path: &str) -> anyhow::Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}

/// A color at `alpha` opacity.
pub fn alpha(hex: u32, alpha: f32) -> Hsla {
    Hsla::from(rgb(hex)).opacity(alpha)
}

/// Builder for `.tooltip(...)`: a small label shown on hover.
pub fn tooltip(text: SharedString) -> impl Fn(&mut Window, &mut App) -> AnyView {
    move |_, cx| cx.new(|_| Tooltip(text.clone())).into()
}

struct Tooltip(SharedString);

impl Render for Tooltip {
    fn render(&mut self, window: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        let p = palette(window);
        div()
            .px_2()
            .py_1()
            .rounded(px(6.))
            .bg(rgb(p.surface_card))
            .border_1()
            .border_color(rgb(p.border))
            .shadow_md()
            .text_xs()
            .text_color(rgb(p.text))
            .child(self.0.clone())
    }
}

/// The 36px bar across the top of the window with the view title centered.
pub fn top_bar(p: &Palette, title: impl Into<SharedString>) -> Div {
    div()
        .h(px(36.))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .bg(rgb(p.surface_dark))
        .border_b_1()
        .border_color(rgb(p.border))
        .text_sm()
        .font_weight(FontWeight::SEMIBOLD)
        .child(title.into())
}

/// The icon-only activity rail. Add [`rail_item`]s as children.
pub fn rail(p: &Palette) -> Div {
    div()
        .w(px(RAIL_WIDTH))
        .flex_none()
        .flex()
        .flex_col()
        .pt_1()
        .bg(rgb(p.surface_dark))
        .border_r_1()
        .border_color(rgb(p.border))
}

/// One rail entry: the name lives in the tooltip, the active view gets a 2px
/// accent marker on its left edge. Disabled items are dimmed, skipped by Tab
/// and ignore clicks; enabled ones activate with click, Enter or Space.
pub fn rail_item(
    p: &Palette,
    id: impl Into<ElementId>,
    icon: Icon,
    label: impl Into<SharedString>,
    selected: bool,
    enabled: bool,
) -> Stateful<Div> {
    let id = id.into();
    let group = SharedString::from(format!("rail-{id}"));
    let color: Hsla = if selected {
        rgb(p.text).into()
    } else if enabled {
        Hsla::from(rgb(p.muted))
    } else {
        alpha(p.muted, 0.4)
    };
    let text = p.text;
    div()
        .id(id)
        .group(group.clone())
        .relative()
        .size(px(RAIL_WIDTH))
        .flex()
        .items_center()
        .justify_center()
        .tooltip(tooltip(label.into()))
        .when(selected, |item| {
            item.child(div().absolute().left_0().top_0().bottom_0().w(px(2.)).bg(rgb(p.accent)))
        })
        .child(
            div()
                .size(px(36.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(8.))
                .child(
                    icon.render(22., color)
                        .when(enabled, |i| i.group_hover(group, move |s| s.text_color(rgb(text)))),
                ),
        )
        .when(enabled, |item| {
            item.tab_index(0)
                .cursor_pointer()
                .rounded(px(8.))
                .border_2()
                .border_color(gpui::transparent_black())
                .focus(|s| s.border_color(rgb(p.accent)))
        })
}

/// The column between the rail and the content: a small-caps title, then
/// whatever children the caller adds.
pub fn side_panel(p: &Palette, title: &str) -> Div {
    div()
        .w(px(SIDE_PANEL_WIDTH))
        .flex_none()
        .flex()
        .flex_col()
        .bg(rgb(p.surface))
        .border_r_1()
        .border_color(rgb(p.border))
        .child(
            div()
                .h(px(36.))
                .flex_none()
                .flex()
                .items_center()
                .pl_4()
                .pr_2()
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(p.muted))
                .child(title.to_uppercase()),
        )
}

/// One side panel row: icon, label and an optional count badge. The selected
/// row gets the selection fill and an accent marker on its left edge.
pub fn side_panel_tile(
    p: &Palette,
    id: impl Into<ElementId>,
    icon: Icon,
    label: impl Into<SharedString>,
    count: Option<usize>,
    selected: bool,
) -> Stateful<Div> {
    let fg = if selected { p.text } else { p.muted };
    div()
        .id(id)
        .tab_index(0)
        .mx_2()
        .mb(px(2.))
        .h(px(32.))
        .px_2()
        .flex()
        .items_center()
        .gap(px(10.))
        .rounded(px(6.))
        .border_2()
        .border_color(gpui::transparent_black())
        .cursor_pointer()
        .text_sm()
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(fg))
        .relative()
        .when(selected, |t| {
            t.bg(rgb(p.selected))
                .child(div().absolute().left_0().top_0().bottom_0().w(px(2.)).bg(rgb(p.accent)))
        })
        .when(!selected, |t| t.hover(|s| s.bg(rgb(p.surface_dark))))
        .focus(|s| s.border_color(rgb(p.accent)))
        .child(icon.render(16., rgb(if selected { p.accent } else { p.muted })))
        .child(div().flex_1().truncate().child(label.into()))
        .when_some(count, |t, n| {
            t.child(
                div()
                    .min_w(px(22.))
                    .px(px(6.))
                    .rounded_full()
                    .flex()
                    .justify_center()
                    .text_xs()
                    .font_weight(FontWeight::NORMAL)
                    .bg(if selected { alpha(p.accent, 0.15) } else { rgb(p.surface_dark).into() })
                    // Accent text on the accent tint is 4.48:1 in dark mode; text color passes.
                    .text_color(rgb(if selected { p.text } else { p.muted }))
                    .child(n.to_string()),
            )
        })
}

/// A 20px rounded label, tinted with `color`.
pub fn pill(color: u32, label: impl Into<SharedString>) -> Div {
    div()
        .h(px(20.))
        .px_2()
        .flex()
        .items_center()
        .rounded_full()
        .bg(alpha(color, 0.16))
        .text_xs()
        .text_color(rgb(color))
        .child(label.into())
}

/// The square icon badge in front of a profile, tinted with `color`.
pub fn server_icon(color: u32, size: f32) -> Div {
    div()
        .size(px(size))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(8.))
        .bg(alpha(color, 0.13))
        .border_1()
        .border_color(rgb(color))
        .child(Icon::Server.render(size * 0.58, rgb(color)))
}

/// A card surface: rounded panel with a border, accent border when selected.
pub fn card(p: &Palette, id: impl Into<ElementId>, selected: bool) -> Stateful<Div> {
    div()
        .id(id)
        .rounded(px(10.))
        .border_1()
        .cursor_pointer()
        .bg(rgb(if selected { p.selected_soft } else { p.surface }))
        .border_color(rgb(if selected { p.accent } else { p.border }))
        // On a light background a border alone barely lifts a card; dark needs none.
        .when(p.bg == theme::LIGHT.bg, |d| d.shadow_sm())
}

/// Empty and error states: say what happened and what to do next.
pub fn message(p: &Palette, title: impl Into<SharedString>, detail: impl Into<SharedString>) -> Div {
    div()
        .p_4()
        .flex()
        .flex_col()
        .gap_1()
        .text_sm()
        .child(div().font_weight(FontWeight::MEDIUM).child(title.into()))
        .child(div().text_color(rgb(p.muted)).child(detail.into()))
}
