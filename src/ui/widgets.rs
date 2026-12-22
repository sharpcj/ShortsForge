//! 通用小部件：按钮、图标按钮、键帽、徽标、分段控件、开关、焦点环、图片与分隔线。

use std::time::Duration;

use iced::advanced::text::IntoFragment;
use iced::font::Weight;
use iced::widget::{button, container, svg, tooltip, Space, Text};
use iced::{
    alignment, Alignment, Background, Border, Color, ContentFit, Element, Fill, Length,
    Padding, Shadow, Theme,
};

use crate::assets;
use crate::icons;
use crate::message::Message;
use crate::style::{self, Btn};
use crate::theme::{cjk, mix, mono, radius, ui, Palette, on_media};

pub type El<'a> = Element<'a, Message>;

// ---------------------------------------------------------------------------
// 文本
// ---------------------------------------------------------------------------

/// 中文 / 混排文本（Noto Sans SC），行高 1.5。
pub fn t<'a>(s: impl IntoFragment<'a>, size: f32, weight: Weight, color: Color) -> Text<'a> {
    Text::new(s).size(size).font(cjk(weight)).color(color).line_height(1.5)
}

/// 紧凑单行文本（按钮、行内标签），行高 1.25。
pub fn t_tight<'a>(
    s: impl IntoFragment<'a>,
    size: f32,
    weight: Weight,
    color: Color,
) -> Text<'a> {
    Text::new(s).size(size).font(cjk(weight)).color(color).line_height(1.25)
}

/// 拉丁标题文本（IBM Plex Sans）。
pub fn t_ui<'a>(s: impl IntoFragment<'a>, size: f32, weight: Weight, color: Color) -> Text<'a> {
    Text::new(s).size(size).font(ui(weight)).color(color).line_height(1.3)
}

/// 等宽数据文本（IBM Plex Mono）。
pub fn t_mono<'a>(s: impl IntoFragment<'a>, size: f32, weight: Weight, color: Color) -> Text<'a> {
    Text::new(s).size(size).font(mono(weight)).color(color).line_height(1.5)
}

/// 像素长度：允许整数与浮点字面量混用（`hgap(8)` / `hgap(8.0)`）。
pub trait Px {
    fn px(self) -> f32;
}

macro_rules! impl_px {
    ($($t:ty),* $(,)?) => {
        $(
            impl Px for $t {
                #[inline]
                fn px(self) -> f32 {
                    self as f32
                }
            }
        )*
    };
}

impl_px!(f32, f64, i8, i16, i32, i64, isize, u8, u16, u32, u64, usize);

/// 水平占位。
pub fn hgap<'a>(w: impl Px) -> El<'a> {
    Space::new().width(w.px()).into()
}

/// 垂直占位。
pub fn vgap<'a>(h: impl Px) -> El<'a> {
    Space::new().height(h.px()).into()
}

/// 撑满剩余空间的水平弹簧。
pub fn hspring<'a>() -> El<'a> {
    Space::new().width(Fill).into()
}

/// 撑满剩余空间的垂直弹簧。
pub fn vspring<'a>() -> El<'a> {
    Space::new().height(Fill).into()
}

// ---------------------------------------------------------------------------
// 焦点环
// ---------------------------------------------------------------------------

/// 在控件外围包一圈「2px focus ring + 2px 透明偏移」；未聚焦时完全透明，不改变布局。
pub fn focus_frame<'a>(
    content: impl Into<El<'a>>,
    focused: bool,
    pal: Palette,
    r: f32,
    fill: bool,
) -> El<'a> {
    let mut c = container(content).padding(2);
    if fill {
        c = c.width(Fill);
    }
    c.style(move |_| container::Style {
        background: None,
        border: Border {
            color: if focused { pal.focus_ring } else { Color::TRANSPARENT },
            width: 2.0,
            radius: (r + 2.0).into(),
        },
        ..container::Style::default()
    })
    .into()
}

// ---------------------------------------------------------------------------
// 按钮
// ---------------------------------------------------------------------------

fn btn_fg(pal: Palette, kind: Btn, enabled: bool) -> Color {
    if !enabled {
        return pal.text_disabled;
    }
    match kind {
        Btn::Primary => pal.on_accent,
        Btn::Secondary | Btn::Subtle => pal.text_primary,
        Btn::Ghost => pal.text_secondary,
        Btn::Danger => pal.danger,
        Btn::DangerSolid => pal.on_danger,
    }
}

/// 标准文本按钮（自动带焦点环）。`msg = None` 时为禁用态。
#[allow(clippy::too_many_arguments)]
pub fn w_button<'a>(
    pal: Palette,
    kind: Btn,
    label: impl IntoFragment<'a>,
    msg: Option<Message>,
    focused: bool,
    height: f32,
    pad_x: f32,
    size: f32,
    fill: bool,
) -> El<'a> {
    let enabled = msg.is_some();
    let fg = btn_fg(pal, kind, enabled);
    let font_weight = if kind == Btn::Primary || kind == Btn::DangerSolid {
        Weight::Medium
    } else {
        Weight::Medium
    };
    let content = container(t_tight(label, size, font_weight, fg))
        .height(Length::Fixed((height - 2.0).max(12.0)))
        .align_y(alignment::Vertical::Center);
    let mut b = button(content)
        .style(move |_, status| style::btn_style(pal, kind, status))
        .height(Length::Fixed(height))
        .padding(Padding { top: 0.0, bottom: 0.0, left: pad_x, right: pad_x });
    if fill {
        b = b.width(Fill);
    }
    if let Some(m) = msg {
        b = b.on_press(m);
    }
    focus_frame(b, focused, pal, radius::SM, fill)
}

/// 图标按钮（Ghost / Secondary 等），可选 Tooltip 文案。
#[allow(clippy::too_many_arguments)]
pub fn w_icon_button<'a>(
    pal: Palette,
    kind: Btn,
    icon_name: &'static str,
    tip: Option<&'a str>,
    msg: Option<Message>,
    focused: bool,
    size: f32,
    icon_size: f32,
) -> El<'a> {
    let enabled = msg.is_some();
    let fg = btn_fg(pal, kind, enabled);
    let inner = container(icons::icon(icon_name, icon_size, fg))
        .width(Length::Fixed((size - 2.0).max(12.0)))
        .height(Length::Fixed((size - 2.0).max(12.0)))
        .align_x(alignment::Horizontal::Center)
        .align_y(alignment::Vertical::Center);
    let mut b = button(inner)
        .style(move |_, status| style::btn_style(pal, kind, status))
        .padding(0)
        .width(Length::Fixed(size))
        .height(Length::Fixed(size));
    if let Some(m) = msg {
        b = b.on_press(m);
    }
    let framed = focus_frame(b, focused, pal, radius::SM, false);
    match tip {
        Some(label) => w_tip(framed, label, pal, tooltip::Position::Bottom),
        None => framed,
    }
}

/// 文本 + 图标的组合按钮。
#[allow(clippy::too_many_arguments)]
pub fn w_button_icon<'a>(
    pal: Palette,
    kind: Btn,
    icon_name: &'static str,
    label: impl IntoFragment<'a>,
    msg: Option<Message>,
    focused: bool,
    height: f32,
    pad_x: f32,
    size: f32,
    fill: bool,
) -> El<'a> {
    let enabled = msg.is_some();
    let fg = btn_fg(pal, kind, enabled);
    let content = container(
        iced::widget::row![
            icons::icon(icon_name, 16.0, fg),
            hgap(6),
            t_tight(label, size, Weight::Medium, fg),
        ]
        .align_y(Alignment::Center),
    )
    .height(Length::Fixed((height - 2.0).max(12.0)))
    .align_y(alignment::Vertical::Center);
    let mut b = button(content)
        .style(move |_, status| style::btn_style(pal, kind, status))
        .height(Length::Fixed(height))
        .padding(Padding { top: 0.0, bottom: 0.0, left: pad_x, right: pad_x });
    if fill {
        b = b.width(Fill);
    }
    if let Some(m) = msg {
        b = b.on_press(m);
    }
    focus_frame(b, focused, pal, radius::SM, fill)
}

/// 提示文本浮层（350ms 延迟、`bg.overlay` + 强边框）。
pub fn w_tip<'a>(
    content: impl Into<El<'a>>,
    label: impl IntoFragment<'a>,
    pal: Palette,
    pos: tooltip::Position,
) -> El<'a> {
    let tip = t(label, 12.0, Weight::Medium, pal.text_primary).line_height(1.35);
    tooltip(content, tip, pos)
        .gap(6.0)
        .padding(6.0)
        .delay(Duration::from_millis(350))
        .snap_within_viewport(true)
        .style(move |_| container::Style {
            background: Some(style::solid(pal.bg_overlay)),
            border: style::bd(pal.border_strong, 1.0, radius::MD),
            shadow: pal.popover_shadow(),
            ..container::Style::default()
        })
        .into()
}

/// 快捷场景 / 过滤用的可点击 Chip（高 22，圆角 2，非 pill）。
pub fn w_chip<'a>(
    pal: Palette,
    label: impl IntoFragment<'a>,
    active: bool,
    msg: Message,
    focused: bool,
) -> El<'a> {
    let fg = if active { pal.accent } else { pal.text_secondary };
    let content = container(t_tight(label, 12.0, Weight::Medium, fg))
        .height(Length::Fixed(20.0))
        .align_y(alignment::Vertical::Center);
    let b = button(content)
        .on_press(msg)
        .height(Length::Fixed(22.0))
        .padding(Padding { top: 0.0, bottom: 0.0, left: 8.0, right: 8.0 })
        .style(move |_, status| {
            use button::Status::*;
            let (bg, bd_color) = match status {
                Active => (
                    if active { pal.accent_subtle } else { pal.bg_raised },
                    if active { pal.accent_border } else { pal.border_default },
                ),
                Hovered => (
                    if active { mix(pal.accent_subtle, pal.accent, 0.10) } else { pal.bg_hover },
                    if active { pal.accent } else { pal.border_strong },
                ),
                Pressed => (pal.bg_active, pal.border_strong),
                Disabled => (pal.bg_surface, pal.border_subtle),
            };
            button::Style {
                background: Some(style::solid(bg)),
                text_color: fg,
                border: Border { color: bd_color, width: 1.0, radius: radius::XS.into() },
                shadow: Shadow::default(),
                snap: true,
            }
        });
    focus_frame(b, focused, pal, radius::XS, false)
}

/// 分段控件选项（高 28/32，选中态 `bg.raised` + 边框）。
pub fn w_segment<'a>(
    pal: Palette,
    label: impl IntoFragment<'a>,
    selected: bool,
    focused: bool,
    msg: Message,
    height: f32,
    pad_x: f32,
    size: f32,
) -> El<'a> {
    let fg = if selected { pal.text_primary } else { pal.text_secondary };
    let content = container(t_tight(label, size, Weight::Medium, fg))
        .height(Length::Fixed((height - 2.0).max(12.0)))
        .align_y(alignment::Vertical::Center);
    button(content)
        .on_press(msg)
        .height(Length::Fixed(height))
        .padding(Padding { top: 0.0, bottom: 0.0, left: pad_x, right: pad_x })
        .style(move |_, status| {
            use button::Status::*;
            let hov = matches!(status, Hovered | Pressed);
            let pressed = matches!(status, Pressed);
            let bg = if selected {
                if pressed {
                    mix(pal.bg_raised, pal.accent, if pal.dark { 0.20 } else { 0.12 })
                } else if hov {
                    mix(pal.bg_raised, pal.accent, if pal.dark { 0.16 } else { 0.08 })
                } else {
                    mix(pal.bg_raised, pal.accent, if pal.dark { 0.10 } else { 0.04 })
                }
            } else if pressed {
                pal.bg_active
            } else if hov {
                pal.bg_hover
            } else {
                Color::TRANSPARENT
            };
            let border_color = if focused {
                pal.focus_ring
            } else if selected {
                pal.border_default
            } else {
                Color::TRANSPARENT
            };
            button::Style {
                background: Some(style::solid(bg)),
                text_color: fg,
                border: Border {
                    color: border_color,
                    width: if focused { 2.0 } else { 1.0 },
                    radius: (radius::SM - 1.0).into(),
                },
                shadow: Shadow::default(),
                snap: true,
            }
        })
        .into()
}

/// 分段控件外壳：`bg.sunken` 底 + 2px 内边距 + 1px `border.default`。
pub fn w_segment_bar<'a>(pal: Palette, children: Vec<El<'a>>, height: f32) -> El<'a> {
    container(
        iced::widget::row(children)
            .spacing(2)
            .align_y(Alignment::Center),
    )
    .padding(2)
    .height(Length::Fixed(height + 4.0))
    .style(move |_| container::Style {
        background: Some(style::solid(pal.bg_sunken)),
        border: style::bd(pal.border_default, 1.0, radius::SM),
        ..container::Style::default()
    })
    .into()
}

// ---------------------------------------------------------------------------
// 标签 / 键帽 / 分隔线
// ---------------------------------------------------------------------------

/// 快捷键键帽（高 20，等宽 12px，圆角 4）。
pub fn w_kbd<'a>(label: impl IntoFragment<'a>, pal: Palette) -> El<'a> {
    container(t_mono(label, 12.0, Weight::Medium, pal.text_muted).line_height(1.25))
        .padding(Padding { top: 2.0, bottom: 2.0, left: 5.0, right: 5.0 })
        .style(move |_| container::Style {
            background: Some(style::solid(pal.bg_sunken)),
            border: style::bd(pal.border_default, 1.0, radius::SM),
            ..container::Style::default()
        })
        .into()
}

/// 小徽标：高 20，圆角 2（非 pill）。`icon_name` 可选（14px）。
pub fn w_badge<'a>(
    pal: Palette,
    label: impl IntoFragment<'a>,
    fg: Color,
    bg: Color,
    icon_name: Option<&'static str>,
) -> El<'a> {
    let mut row = iced::widget::row![].spacing(4).align_y(Alignment::Center);
    if let Some(name) = icon_name {
        row = row.push(icons::icon(name, 12.0, fg));
    }
    row = row.push(t_tight(label, 12.0, Weight::Medium, fg));
    let _ = pal;
    container(row)
        .padding(Padding { top: 2.0, bottom: 2.0, left: 6.0, right: 6.0 })
        .style(move |_| container::Style {
            background: Some(style::solid(bg)),
            border: style::bd(fg, 1.0, radius::XS),
            ..container::Style::default()
        })
        .into()
}

/// 状态圆点（6px）。
pub fn w_dot<'a>(color: Color, size: f32) -> El<'a> {
    container(Space::new().width(size).height(size))
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .style(move |_| container::Style {
            background: Some(style::solid(color)),
            border: Border { color: Color::TRANSPARENT, width: 0.0, radius: radius::FULL.into() },
            ..container::Style::default()
        })
        .into()
}

/// 1px 水平分隔线。
pub fn hrule<'a>(pal: Palette) -> El<'a> {
    container(Space::new().width(Fill).height(1))
        .width(Fill)
        .height(1)
        .style(style::fill(pal.border_subtle))
        .into()
}

/// 1px 垂直分隔线。
pub fn vrule<'a>(pal: Palette) -> El<'a> {
    container(Space::new().width(1).height(Fill))
        .width(1)
        .height(Fill)
        .style(style::fill(pal.border_subtle))
        .into()
}

/// 开关（轨道 28×16，圆角 full）。
pub fn w_switch<'a>(pal: Palette, on: bool, msg: Message, focused: bool) -> El<'a> {
    let thumb = container(Space::new().width(12).height(12)).style(move |_| container::Style {
        background: Some(style::solid(if on { pal.on_accent } else { pal.text_muted })),
        border: Border { color: Color::TRANSPARENT, width: 0.0, radius: radius::FULL.into() },
        ..container::Style::default()
    });
    let track = container(thumb)
        .width(Length::Fixed(28.0))
        .height(Length::Fixed(16.0))
        .padding(2)
        .align_x(if on { alignment::Horizontal::Right } else { alignment::Horizontal::Left })
        .style(move |_| container::Style {
            background: Some(style::solid(if on { pal.accent } else { pal.bg_active })),
            border: style::bd(if on { pal.accent } else { pal.border_strong }, 1.0, radius::FULL),
            ..container::Style::default()
        });
    let b = button(track)
        .on_press(msg)
        .padding(0)
        .style(|_, _| button::Style {
            background: None,
            text_color: Color::TRANSPARENT,
            border: Border::default(),
            shadow: Shadow::default(),
            snap: true,
        });
    focus_frame(b, focused, pal, radius::FULL, false)
}

// ---------------------------------------------------------------------------
// 图片与图标
// ---------------------------------------------------------------------------

/// 渲染参考图：拖入的真实 SVG 文件优先，否则回退到内嵌 Mock 素材。
pub fn ref_art<'a>(r: &crate::app::RefImage, width: Length, height: Length, fit: ContentFit) -> El<'a> {
    match &r.file {
        Some(handle) => svg::Svg::new(handle.clone())
            .width(width)
            .height(height)
            .content_fit(fit)
            .into(),
        None => art(r.key, width, height, fit),
    }
}

/// 以指定适配方式渲染 Mock 艺术图。
pub fn art<'a>(key: &str, width: Length, height: Length, fit: ContentFit) -> El<'a> {
    match assets::handle(key) {
        Some(handle) => svg::Svg::new(handle)
            .width(width)
            .height(height)
            .content_fit(fit)
            .into(),
        None => container(Space::new())
            .width(width)
            .height(height)
            .style(style::fill(on_media::PLACEHOLDER))
            .into(),
    }
}


/// 图标占位：`visible == false` 时返回同尺寸空白（保持行内对齐，而不是画透明图标）。
pub fn icon_or_space<'a>(name: &'static str, size: f32, color: Color, visible: bool) -> El<'a> {
    if visible {
        icons::icon(name, size, color)
    } else {
        Space::new().width(size).height(size).into()
    }
}

// ---------------------------------------------------------------------------
// 空态
// ---------------------------------------------------------------------------

/// 通用空态：图标 24 + 标题 15/600 + 说明 13 + 可选动作。
pub fn w_empty<'a>(
    pal: Palette,
    icon_name: &'static str,
    title: &'a str,
    desc: &'a str,
    action: Option<El<'a>>,
) -> El<'a> {
    let mut col = iced::widget::column![
        container(icons::icon(icon_name, 24.0, pal.text_muted))
            .width(Length::Fixed(48.0))
            .height(Length::Fixed(48.0))
            .align_x(alignment::Horizontal::Center)
            .align_y(alignment::Vertical::Center)
            .style(move |_| container::Style {
                background: Some(style::solid(pal.bg_sunken)),
                border: style::bd(pal.border_default, 1.0, radius::FULL),
                ..container::Style::default()
            }),
        vgap(16),
        t(title, 15.0, Weight::Semibold, pal.text_primary).line_height(1.35),
        vgap(6),
        t(desc, 13.0, Weight::Normal, pal.text_secondary)
            .line_height(1.5)
            .align_x(alignment::Horizontal::Center),
    ]
    .spacing(0)
    .align_x(Alignment::Center)
    .max_width(360);
    if let Some(btn) = action {
        col = col.push(vgap(16)).push(btn);
    }
    container(col)
        .width(Fill)
        .height(Fill)
        .center_x(Fill)
        .center_y(Fill)
        .padding(24)
        .into()
}

/// 低对比遮罩容器（用于图片未就绪或无图区域）。
#[allow(dead_code)]
pub fn checker<'a>(pal: Palette, alpha: f32) -> impl Fn(&Theme) -> container::Style + 'a {
    move |_| container::Style {
        background: Some(Background::Color(crate::theme::alpha(pal.bg_sunken, alpha))),
        ..container::Style::default()
    }
}

/// 给可能为 `None` 的可选元素列表提供默认占位。
#[allow(dead_code)]
pub fn el_or<'a>(opt: Option<El<'a>>, fallback: El<'a>) -> El<'a> {
    opt.unwrap_or(fallback)
}
