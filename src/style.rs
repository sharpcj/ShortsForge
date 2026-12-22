//! 组件样式：把 [`Palette`] token 映射到 iced 的按钮 / 输入 / 滚动条 / 容器样式。
//!
//! 页面与组件只通过这里取样式，不直接散落颜色计算。

use iced::widget::{button, container, scrollable, text_editor, text_input};
use iced::{Background, Border, Color, Shadow, Theme};

use crate::theme::{Palette, alpha, radius};

/// 纯色背景。
pub const fn solid(c: Color) -> Background {
    Background::Color(c)
}

/// 边框简写。
pub fn bd(color: Color, width: f32, r: f32) -> Border {
    Border { color, width, radius: r.into() }
}

// ---------------------------------------------------------------------------
// 容器
// ---------------------------------------------------------------------------

/// 纯背景、可选边框的容器样式工厂。
pub fn fill<'a>(color: Color) -> impl Fn(&Theme) -> container::Style + 'a {
    move |_| container::Style {
        background: Some(solid(color)),
        ..container::Style::default()
    }
}

/// 弹层（菜单 / 弹出面板）：`bg.overlay` + 1px `border.default` + `shadow.popover`。
pub fn popover<'a>(pal: Palette, r: f32) -> impl Fn(&Theme) -> container::Style + 'a {
    move |_| container::Style {
        background: Some(solid(pal.bg_overlay)),
        border: bd(pal.border_default, 1.0, r),
        shadow: pal.popover_shadow(),
        ..container::Style::default()
    }
}

/// 对话框：`bg.overlay` + 1px `border.default` + `shadow.dialog`。
pub fn dialog<'a>(pal: Palette, r: f32) -> impl Fn(&Theme) -> container::Style + 'a {
    move |_| container::Style {
        background: Some(solid(pal.bg_overlay)),
        border: bd(pal.border_default, 1.0, r),
        shadow: pal.dialog_shadow(),
        ..container::Style::default()
    }
}


// ---------------------------------------------------------------------------
// 按钮
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Btn {
    Primary,
    Secondary,
    Ghost,
    Danger,
    DangerSolid,
    Subtle,
}

/// 按钮样式：覆盖 Active / Hovered / Pressed / Disabled。
pub fn btn_style(pal: Palette, kind: Btn, status: button::Status) -> button::Style {
    use button::Status::*;
    let (bg, fg, border_color, border_w) = match (kind, status) {
        // Primary：实心强调色，一屏唯一
        (Btn::Primary, Active) => (Some(pal.accent), pal.on_accent, Color::TRANSPARENT, 0.0),
        (Btn::Primary, Hovered) => (Some(pal.accent_hover), pal.on_accent, Color::TRANSPARENT, 0.0),
        (Btn::Primary, Pressed) => (Some(pal.accent_pressed), pal.on_accent, Color::TRANSPARENT, 0.0),
        (Btn::Primary, Disabled) => (Some(pal.bg_active), pal.text_disabled, Color::TRANSPARENT, 0.0),

        // Secondary：描边
        (Btn::Secondary, Active) => (Some(pal.bg_raised), pal.text_primary, pal.border_control, 1.0),
        (Btn::Secondary, Hovered) => (Some(pal.bg_hover), pal.text_primary, pal.border_strong, 1.0),
        (Btn::Secondary, Pressed) => (Some(pal.bg_active), pal.text_primary, pal.border_strong, 1.0),
        (Btn::Secondary, Disabled) => (Some(pal.bg_surface), pal.text_disabled, pal.border_subtle, 1.0),

        // Ghost：工具栏 / 行内
        (Btn::Ghost, Active) => (None, pal.text_secondary, Color::TRANSPARENT, 0.0),
        (Btn::Ghost, Hovered) => (Some(pal.bg_hover), pal.text_primary, Color::TRANSPARENT, 0.0),
        (Btn::Ghost, Pressed) => (Some(pal.bg_active), pal.text_primary, Color::TRANSPARENT, 0.0),
        (Btn::Ghost, Disabled) => (None, pal.text_disabled, Color::TRANSPARENT, 0.0),

        // Danger：浅底 + 危险色描边
        (Btn::Danger, Active) => (Some(pal.danger_subtle), pal.danger, pal.danger, 1.0),
        (Btn::Danger, Hovered) => (
            Some(crate::theme::mix(pal.danger_subtle, pal.danger, 0.14)),
            pal.danger_hover,
            pal.danger_hover,
            1.0,
        ),
        (Btn::Danger, Pressed) => (
            Some(crate::theme::mix(pal.danger_subtle, pal.danger, 0.24)),
            pal.danger_pressed,
            pal.danger_pressed,
            1.0,
        ),
        (Btn::Danger, Disabled) => (Some(pal.bg_surface), pal.text_disabled, pal.border_subtle, 1.0),

        // DangerSolid：仅删除确认
        (Btn::DangerSolid, Active) => (Some(pal.danger), pal.on_danger, Color::TRANSPARENT, 0.0),
        (Btn::DangerSolid, Hovered) => (Some(pal.danger_hover), pal.on_danger, Color::TRANSPARENT, 0.0),
        (Btn::DangerSolid, Pressed) => (Some(pal.danger_pressed), pal.on_danger, Color::TRANSPARENT, 0.0),
        (Btn::DangerSolid, Disabled) => (Some(pal.bg_active), pal.text_disabled, Color::TRANSPARENT, 0.0),

        // Subtle：与 Secondary 类似但更贴近表单
        (Btn::Subtle, Active) => (Some(pal.bg_raised), pal.text_secondary, pal.border_default, 1.0),
        (Btn::Subtle, Hovered) => (Some(pal.bg_hover), pal.text_primary, pal.border_strong, 1.0),
        (Btn::Subtle, Pressed) => (Some(pal.bg_active), pal.text_primary, pal.border_strong, 1.0),
        (Btn::Subtle, Disabled) => (Some(pal.bg_surface), pal.text_disabled, pal.border_subtle, 1.0),
    };

    button::Style {
        background: bg.map(Background::Color),
        text_color: fg,
        border: Border { color: border_color, width: border_w, radius: radius::SM.into() },
        shadow: Shadow::default(),
        snap: true,
    }
}

// ---------------------------------------------------------------------------
// 文本输入 / 文本域
// ---------------------------------------------------------------------------

/// 单行输入框样式。
pub fn input(pal: Palette, status: text_input::Status) -> text_input::Style {
    use text_input::Status::*;
    let (border_color, disabled) = match status {
        Active => (pal.border_control, false),
        Hovered => (pal.border_strong, false),
        Focused { .. } => (pal.accent, false),
        Disabled => (pal.border_subtle, true),
    };
    text_input::Style {
        background: solid(if disabled { pal.bg_surface } else { pal.bg_sunken }),
        border: bd(border_color, 1.0, radius::SM),
        icon: pal.text_muted,
        placeholder: pal.text_muted,
        value: if disabled { pal.text_disabled } else { pal.text_primary },
        selection: alpha(pal.accent, if pal.dark { 0.34 } else { 0.22 }),
    }
}

/// 多行文本域样式。
pub fn editor(pal: Palette, status: text_editor::Status) -> text_editor::Style {
    use text_editor::Status::*;
    let (border_color, disabled) = match status {
        Active => (pal.border_control, false),
        Hovered => (pal.border_strong, false),
        Focused { .. } => (pal.accent, false),
        Disabled => (pal.border_subtle, true),
    };
    text_editor::Style {
        background: solid(if disabled { pal.bg_surface } else { pal.bg_sunken }),
        border: bd(border_color, 1.0, radius::SM),
        placeholder: pal.text_muted,
        value: if disabled { pal.text_disabled } else { pal.text_primary },
        selection: alpha(pal.accent, if pal.dark { 0.34 } else { 0.22 }),
    }
}

// ---------------------------------------------------------------------------
// 滚动条
// ---------------------------------------------------------------------------

/// 细滚动条：6px 轨道、无底色、hover 变亮。
pub fn scroll_style(pal: Palette, status: scrollable::Status) -> scrollable::Style {
    use scrollable::Status::*;
    let (hovered, dragging) = match status {
        Active { .. } => (false, false),
        Hovered { .. } => (true, false),
        Dragged { .. } => (false, true),
    };
    let thumb = if dragging {
        pal.border_strong
    } else if hovered {
        crate::theme::mix(pal.border_default, pal.border_strong, 0.6)
    } else {
        pal.border_default
    };
    let rail = scrollable::Rail {
        background: None,
        border: Border::default(),
        scroller: scrollable::Scroller {
            background: solid(thumb),
            border: Border { color: Color::TRANSPARENT, width: 0.0, radius: radius::FULL.into() },
        },
    };
    let empty_rail = scrollable::Rail {
        background: None,
        border: Border::default(),
        scroller: scrollable::Scroller {
            background: solid(Color::TRANSPARENT),
            border: Border::default(),
        },
    };
    scrollable::Style {
        container: container::Style::default(),
        vertical_rail: rail,
        horizontal_rail: empty_rail,
        gap: None,
        auto_scroll: scrollable::AutoScroll {
            background: solid(pal.bg_overlay),
            border: bd(pal.border_default, 1.0, radius::MD),
            shadow: pal.popover_shadow(),
            icon: pal.text_muted,
        },
    }
}

/// 垂直滚动条尺寸配置（6px，两端留 2px）。
pub fn vbar() -> scrollable::Direction {
    scrollable::Direction::Vertical(
        scrollable::Scrollbar::new().width(6.0).scroller_width(6.0).margin(2.0),
    )
}

/// 水平滚动条尺寸配置。
pub fn hbar() -> scrollable::Direction {
    scrollable::Direction::Horizontal(
        scrollable::Scrollbar::new().width(6.0).scroller_width(6.0).margin(2.0),
    )
}
