//! 覆盖层：命令面板、快捷键、主题菜单、通知面板、大图预览、保存对话框、参考图选择器与 Toast。

use iced::font::Weight;
use iced::widget::text_input;
use iced::widget::{
    button, container, mouse_area, row, scrollable, text_editor, Column, Row, Space, Stack,
};
use iced::{
    alignment, Alignment, Background, Border, Color, ContentFit, Fill, Length, Padding,
    Shadow,
};

use crate::app::*;
use crate::icons;
use crate::message::Message;
use crate::model::{self, MAX_REFS};
use crate::style::{self, Btn};
use crate::theme::{
    alpha, cjk, fmt_elapsed, fmt_thousands, mix, mod_symbol, radius, size as sz, Palette,
    ThemeMode, on_media};
use crate::ui::studio::ellipsize;
use crate::ui::widgets::*;

fn is_focus(app: &App, key: &FocusKey) -> bool {
    app.kbd_focus.as_ref() == Some(key)
}

fn borderless_input(pal: Palette, _status: text_input::Status) -> text_input::Style {
    text_input::Style {
        background: Background::Color(Color::TRANSPARENT),
        border: Border::default(),
        icon: pal.text_muted,
        placeholder: pal.text_muted,
        value: pal.text_primary,
        selection: alpha(pal.accent, if pal.dark { 0.34 } else { 0.22 }),
    }
}

/// 全屏半透明遮罩 + 居中内容；点击遮罩触发 `close_msg`，点击内容不关闭。
fn scrim_center<'a>(pal: Palette, content: El<'a>, close_msg: Message) -> El<'a> {
    let inner = mouse_area(content).on_press(Message::Noop);
    let layer = container(inner)
        .width(Fill)
        .height(Fill)
        .center_x(Fill)
        .center_y(Fill)
        .style(style::fill(pal.scrim));
    mouse_area(layer).on_press(close_msg).into()
}

/// 全屏遮罩 + 顶部居中内容（命令面板）。
fn scrim_top<'a>(pal: Palette, content: El<'a>, close_msg: Message, top: f32) -> El<'a> {
    let inner = mouse_area(content).on_press(Message::Noop);
    let layer = container(inner)
        .width(Fill)
        .height(Fill)
        .align_x(alignment::Horizontal::Center)
        .align_y(alignment::Vertical::Top)
        .padding(Padding { top, bottom: 24.0, left: 20.0, right: 20.0 })
        .style(style::fill(pal.scrim));
    mouse_area(layer).on_press(close_msg).into()
}

/// 全屏遮罩 + 右上角锚定浮层。
fn scrim_anchor<'a>(pal: Palette, content: El<'a>, close_msg: Message, right: f32) -> El<'a> {
    let inner = mouse_area(content).on_press(Message::Noop);
    let row_layer = row![hspring(), column_with_space(inner.into())].width(Fill).height(Fill);
    let layer = container(row_layer)
        .width(Fill)
        .height(Fill)
        .padding(Padding { top: sz::TOP_BAR + 6.0, bottom: 0.0, left: 0.0, right })
        .style(style::fill(pal.scrim));
    mouse_area(layer).on_press(close_msg).into()
}

fn column_with_space<'a>(content: El<'a>) -> El<'a> {
    Column::new().push(content).push(vspring()).into()
}

fn dialog_header<'a>(
    pal: Palette,
    icon_name: &'static str,
    title: &'a str,
    subtitle: Option<String>,
    close: Option<Message>,
    close_tip: &'a str,
) -> El<'a> {
    let mut r = Row::new().spacing(8).align_y(Alignment::Center);
    r = r.push(icons::icon(icon_name, 17.0, pal.accent));
    r = r.push(t(title, 14.0, Weight::Semibold, pal.text_primary).line_height(1.3));
    if let Some(sub) = subtitle {
        r = r.push(hgap(2));
        r = r.push(
            container(
                t(sub, 12.0, Weight::Normal, pal.text_muted)
                    .line_height(1.3)
                    .wrapping(iced::widget::text::Wrapping::None),
            )
            .width(Fill),
        );
    } else {
        r = r.push(hspring());
    }
    if let Some(msg) = close {
        r = r.push(w_icon_button(pal, Btn::Ghost, "x", Some(close_tip), Some(msg), false, 28.0, 15.0));
    }
    container(r.width(Fill).padding(Padding { top: 0.0, bottom: 0.0, left: 16.0, right: 10.0 }))
        .width(Fill)
        .height(Length::Fixed(48.0))
        .align_y(alignment::Vertical::Center)
        .into()
}

// ---------------------------------------------------------------------------
// 命令面板
// ---------------------------------------------------------------------------

pub fn palette<'a>(app: &'a App) -> El<'a> {
    let pal = app.pal;
    let w = (app.window_size.width - 40.0).clamp(320.0, 560.0);

    let input = text_input("输入命令或搜索…", &app.palette_query)
        .id(app.id_palette.clone())
        .on_input(Message::PaletteQuery)
        .on_submit(Message::PaletteRun(app.palette_index))
        .padding(Padding { top: 12.0, bottom: 12.0, left: 0.0, right: 0.0 })
        .size(14.0)
        .font(cjk(Weight::Normal))
        .width(Fill)
        .style(move |_, st| borderless_input(pal, st));

    let search_row = container(
        row![
            icons::icon("search", 18.0, pal.text_muted),
            hgap(10),
            input,
            hgap(8),
            w_kbd("Esc", pal),
        ]
        .align_y(Alignment::Center)
        .width(Fill),
    )
    .width(Fill)
    .height(Length::Fixed(50.0))
    .padding(Padding { top: 0.0, bottom: 0.0, left: 14.0, right: 12.0 })
    .align_y(alignment::Vertical::Center);

    let items = app.palette_items();
    let selected_idx = app.palette_index.min(items.len().saturating_sub(1));

    let body: El<'a> = if items.is_empty() {
        Column::new()
            .width(Fill)
            .align_x(Alignment::Center)
            .spacing(6)
            .padding(Padding { top: 26.0, bottom: 26.0, left: 20.0, right: 20.0 })
            .push(
                container(icons::icon("search", 20.0, pal.text_muted))
                    .width(Length::Fixed(40.0))
                    .height(Length::Fixed(40.0))
                    .center_x(Length::Fixed(40.0))
                    .center_y(Length::Fixed(40.0))
                    .style(move |_| container::Style {
                        background: Some(style::solid(pal.bg_sunken)),
                        border: style::bd(pal.border_default, 1.0, radius::FULL),
                        ..container::Style::default()
                    }),
            )
            .push(vgap(4))
            .push(
                t(
                    format!("没有匹配「{}」的命令", ellipsize(app.palette_query.trim(), 18)),
                    13.5,
                    Weight::Medium,
                    pal.text_primary,
                )
                .line_height(1.4),
            )
            .push(
                t("试试搜索「主题」「新建」「设置」或「保存」", 12.0, Weight::Normal, pal.text_muted)
                    .line_height(1.5),
            )
            .into()
    } else {
        let mut children: Vec<El<'a>> = Vec::new();
        let mut last_group: Option<&str> = None;
        for (idx, item) in items.iter().enumerate() {
            if last_group != Some(item.group) {
                last_group = Some(item.group);
                let first = idx == 0;
                children.push(
                    container(t(item.group, 12.0, Weight::Medium, pal.text_muted).line_height(1.3))
                        .width(Fill)
                        .padding(Padding {
                            top: if first { 6.0 } else { 10.0 },
                            bottom: 4.0,
                            left: 14.0,
                            right: 12.0,
                        })
                        .into(),
                );
            }
            let sel = idx == selected_idx;
            let mut content = Row::new().spacing(9).align_y(Alignment::Center);
            content = content.push(
                container(Space::new().width(2).height(20))
                    .width(2)
                    .height(Length::Fixed(20.0))
                    .style(style::fill(if sel { pal.accent } else { Color::TRANSPARENT })),
            );
            content = content.push(icons::icon(
                item.icon,
                16.0,
                if sel { pal.accent } else { pal.text_muted },
            ));
            content = content.push(
                container(
                    t(item.title.clone(), 13.0, if sel { Weight::Medium } else { Weight::Normal }, if sel { pal.text_primary } else { pal.text_secondary })
                        .line_height(1.35)
                        .wrapping(iced::widget::text::Wrapping::None),
                )
                .width(Fill),
            );
            if !item.shortcut.is_empty() {
                content = content.push(w_kbd(item.shortcut.clone(), pal));
            }

            let btn = button(content.width(Fill).height(Fill).padding(Padding { top: 0.0, bottom: 0.0, left: 8.0, right: 12.0 }))
                .on_press(Message::PaletteRun(idx))
                .width(Fill)
                .height(Length::Fixed(36.0))
                .padding(0)
                .style(move |_, status| {
                    use button::Status::*;
                    let bg = match status {
                        Hovered => Some(style::solid(pal.bg_hover)),
                        Pressed => Some(style::solid(pal.bg_active)),
                        _ => {
                            if sel {
                                Some(style::solid(pal.selection_fill))
                            } else {
                                None
                            }
                        }
                    };
                    button::Style {
                        background: bg,
                        text_color: pal.text_primary,
                        border: Border { color: Color::TRANSPARENT, width: 0.0, radius: radius::SM.into() },
                        shadow: Shadow::default(),
                        snap: true,
                    }
                });
            let hover = mouse_area(btn).on_enter(Message::PaletteHover(idx));
            children.push(container(hover).width(Fill).padding(Padding { top: 0.0, bottom: 0.0, left: 4.0, right: 4.0 }).into());
        }
        scrollable(Column::with_children(children).width(Fill).padding(Padding { top: 2.0, bottom: 6.0, left: 0.0, right: 0.0 }))
            .direction(style::vbar())
            .style(move |_, st| style::scroll_style(pal, st))
            .width(Fill)
            .height(Length::Shrink)
            .into()
    };

    let footer = container(
        row![
            w_kbd("↑", pal),
            hgap(3),
            w_kbd("↓", pal),
            hgap(5),
            t("选择", 12.0, Weight::Normal, pal.text_muted).line_height(1.3),
            hgap(10),
            w_kbd("↵", pal),
            hgap(5),
            t("执行", 12.0, Weight::Normal, pal.text_muted).line_height(1.3),
            hspring(),
            t(format!("{} 条命令", items.len()), 12.0, Weight::Normal, pal.text_disabled).line_height(1.3),
        ]
        .align_y(Alignment::Center)
        .padding(Padding { top: 0.0, bottom: 0.0, left: 12.0, right: 12.0 }),
    )
    .width(Fill)
    .height(Length::Fixed(32.0))
    .align_y(alignment::Vertical::Center)
    .style(style::fill(pal.bg_surface));

    let panel = container(
        Column::new()
            .width(Fill)
            .push(search_row)
            .push(hrule(pal))
            .push(body)
            .push(hrule(pal))
            .push(footer),
    )
    .width(Length::Fixed(w))
    .max_height((app.window_size.height - 130.0).max(220.0))
    .style(style::dialog(pal, radius::LG))
    .clip(true);

    scrim_top(pal, panel.into(), Message::OpenPalette, 78.0)
}

// ---------------------------------------------------------------------------
// 快捷键面板
// ---------------------------------------------------------------------------

fn shortcut_row<'a>(pal: Palette, label: &'a str, keys: Vec<El<'a>>) -> El<'a> {
    let mut right = Row::new().spacing(4).align_y(Alignment::Center);
    for k in keys {
        right = right.push(k);
    }
    container(
        row![
            container(t(label, 13.0, Weight::Normal, pal.text_secondary).line_height(1.35)).width(Fill),
            right,
        ]
        .align_y(Alignment::Center)
        .width(Fill),
    )
    .width(Fill)
    .padding(Padding { top: 6.0, bottom: 6.0, left: 0.0, right: 0.0 })
    .into()
}

pub fn shortcuts<'a>(app: &'a App) -> El<'a> {
    let pal = app.pal;
    let m = mod_symbol();
    let w = (app.window_size.width - 40.0).clamp(320.0, 600.0);

    let heading = |text: &'a str| -> El<'a> {
        container(t(text, 12.0, Weight::Medium, pal.text_muted).line_height(1.3))
            .width(Fill)
            .padding(Padding { top: 4.0, bottom: 2.0, left: 0.0, right: 0.0 })
            .into()
    };

    let global = vec![
        shortcut_row(pal, "打开命令面板", vec![w_kbd(format!("{m}K"), pal)]),
        shortcut_row(pal, "折叠 / 展开左侧导航", vec![w_kbd(format!("{m}B"), pal)]),
        shortcut_row(pal, "新建项目", vec![w_kbd(format!("{m}N"), pal)]),
        shortcut_row(pal, "切换到页面", vec![w_kbd(format!("{m}1–{m}6"), pal)]),
        shortcut_row(pal, "逐层关闭浮层 / 弹窗，还原焦点", vec![w_kbd("Esc", pal)]),
        shortcut_row(pal, "打开本快捷键面板", vec![w_kbd("?", pal)]),
    ];
    let studio = vec![
        shortcut_row(pal, "在可聚焦控件间移动焦点", vec![w_kbd("Tab", pal), w_kbd("Shift+Tab", pal)]),
        shortcut_row(pal, "确认 / 执行当前焦点控件", vec![w_kbd("Enter", pal)]),
        shortcut_row(pal, "参考图选择器：移动图片焦点", vec![w_kbd("←", pal), w_kbd("→", pal)]),
        shortcut_row(pal, "参考图选择器：选择 / 确认", vec![w_kbd("Enter", pal)]),
    ];
    let preview = vec![
        shortcut_row(pal, "关闭大图预览 / 生成弹窗", vec![w_kbd("Esc", pal)]),
        shortcut_row(pal, "取消名称 / 项目对话框", vec![w_kbd("Esc", pal)]),
    ];

    let mut col = Column::new().width(Fill).spacing(0);
    col = col.push(dialog_header(
        pal,
        "keyboard",
        "键盘快捷键",
        Some("所有核心流程均可脱离鼠标完成".into()),
        Some(Message::CloseShortcuts),
        "关闭",
    ));
    col = col.push(hrule(pal));

    let mut body = Column::new().width(Fill).spacing(0);
    body = body.push(heading("全局"));
    for r in global {
        body = body.push(r);
    }
    body = body.push(vgap(6)).push(hrule(pal)).push(vgap(6));
    body = body.push(heading("工作台"));
    for r in studio {
        body = body.push(r);
    }
    body = body.push(vgap(6)).push(hrule(pal)).push(vgap(6));
    body = body.push(heading("大图预览"));
    for r in preview {
        body = body.push(r);
    }

    let body_wrap = scrollable(
        container(body).width(Fill).padding(Padding { top: 10.0, bottom: 12.0, left: 18.0, right: 18.0 }),
    )
    .direction(style::vbar())
    .style(move |_, st| style::scroll_style(pal, st))
    .width(Fill)
    .height(Length::Shrink);
    col = col.push(body_wrap);

    col = col.push(hrule(pal));
    col = col.push(
        container(
            row![
                t("提示：输入框聚焦时单键快捷键不会触发，避免误操作。", 12.0, Weight::Normal, pal.text_muted).line_height(1.35),
                hspring(),
                w_button(
                    pal,
                    Btn::Secondary,
                    "知道了",
                    Some(Message::CloseShortcuts),
                    is_focus(app, &FocusKey::ShortcutsClose),
                    32.0,
                    14.0,
                    13.0,
                    false,
                ),
            ]
            .align_y(Alignment::Center)
            .width(Fill),
        )
        .width(Fill)
        .padding(Padding { top: 10.0, bottom: 10.0, left: 18.0, right: 16.0 }),
    );

    let panel = container(col)
        .width(Length::Fixed(w))
        .style(style::dialog(pal, radius::LG))
        .clip(true);
    scrim_center(pal, panel.into(), Message::CloseShortcuts)
}

// ---------------------------------------------------------------------------
// 主题菜单
// ---------------------------------------------------------------------------

pub fn theme_menu<'a>(app: &'a App) -> El<'a> {
    let pal = app.pal;
    let current = app.config.theme;
    let options = [
        (ThemeMode::System, "monitor", "跟随系统", "随 macOS 外观自动切换"),
        (ThemeMode::Light, "sun", "浅色 · Day Bench", "冷灰纸面，适合白天与强光环境"),
        (ThemeMode::Dark, "moon", "深色 · Night Bench", "深色石墨，适合夜间长时间工作"),
    ];
    let mut rows: Vec<El<'a>> = Vec::new();
    for (mode, icon_name, label, desc) in options {
        let active = current == mode;
        let focused = is_focus(app, &FocusKey::ThemeOption(mode));
        let content = row![
            icons::icon(icon_name, 16.0, if active { pal.accent } else { pal.text_muted }),
            hgap(9),
            Column::new()
                .spacing(1)
                .push(t(label, 13.0, Weight::Medium, pal.text_primary).line_height(1.3))
                .push(t(desc, 12.0, Weight::Normal, pal.text_muted).line_height(1.3)),
            hspring(),
            icon_or_space("check", 15.0, pal.accent, active),
        ]
        .align_y(Alignment::Center);
        let b = button(content.width(Fill).height(Fill).padding(Padding { top: 0.0, bottom: 0.0, left: 10.0, right: 10.0 }))
            .on_press(Message::SetThemeMode(mode))
            .width(Fill)
            .height(Length::Fixed(48.0))
            .padding(0)
            .style(move |_, status| {
                use button::Status::*;
                let bg = match status {
                    Hovered => Some(style::solid(if active { mix(pal.selection_fill, pal.accent, 0.08) } else { pal.bg_hover })),
                    Pressed => Some(style::solid(pal.bg_active)),
                    _ => {
                        if active {
                            Some(style::solid(pal.selection_fill))
                        } else {
                            None
                        }
                    }
                };
                button::Style {
                    background: bg,
                    text_color: pal.text_primary,
                    border: Border {
                        color: if focused {
                            pal.focus_ring
                        } else if active {
                            pal.accent_border
                        } else {
                            Color::TRANSPARENT
                        },
                        width: if focused { 2.0 } else { 1.0 },
                        radius: radius::SM.into(),
                    },
                    shadow: Shadow::default(),
                    snap: true,
                }
            });
        rows.push(container(b).padding(Padding { top: 0.0, bottom: 0.0, left: 5.0, right: 5.0 }).into());
    }

    let panel = container(
        Column::new()
            .width(Fill)
            .push(
                container(t("外观主题", 12.0, Weight::Medium, pal.text_muted).line_height(1.3))
                    .width(Fill)
                    .padding(Padding { top: 9.0, bottom: 4.0, left: 14.0, right: 12.0 }),
            )
            .push(Column::with_children(rows).width(Fill).spacing(2).padding(Padding { top: 0.0, bottom: 6.0, left: 0.0, right: 0.0 }))
            .push(hrule(pal))
            .push(
                container(
                    t("跟随系统会随 macOS 外观自动切换；选择会立即生效并保存到本地配置。", 12.0, Weight::Normal, pal.text_muted)
                        .line_height(1.45),
                )
                .width(Fill)
                .padding(Padding { top: 8.0, bottom: 9.0, left: 14.0, right: 12.0 }),
            ),
    )
    .width(Length::Fixed(264.0))
    .style(style::popover(pal, radius::LG))
    .clip(true);
    scrim_anchor(pal, panel.into(), Message::CloseThemeMenu, 44.0)
}

// ---------------------------------------------------------------------------
// 通知面板
// ---------------------------------------------------------------------------

pub fn bell_menu<'a>(app: &'a App) -> El<'a> {
    let pal = app.pal;
    let unread = app.unread_notifications();

    let header = container(
        row![
            icons::icon("bell", 15.0, pal.text_secondary),
            hgap(7),
            t("通知", 13.5, Weight::Semibold, pal.text_primary).line_height(1.3),
            if unread > 0 {
                w_badge(pal, format!("{unread} 条未读"), pal.accent, pal.accent_subtle, None)
            } else {
                w_badge(pal, "全部已读", pal.text_muted, pal.bg_sunken, None)
            },
            hspring(),
            {
                let msg = if unread > 0 { Some(Message::ReadAllNotifications) } else { None };
                let fg = if msg.is_some() { pal.accent } else { pal.text_disabled };
                let read_all_focused = is_focus(app, &FocusKey::BellAllRead);
                let mut b = button(t_tight("全部已读", 12.0, Weight::Medium, fg))
                    .padding(Padding { top: 3.0, bottom: 3.0, left: 6.0, right: 6.0 })
                    .style(move |_, status| {
                        use button::Status::*;
                        button::Style {
                            background: match status {
                                Hovered => Some(style::solid(alpha(pal.accent, 0.10))),
                                Pressed => Some(style::solid(alpha(pal.accent, 0.16))),
                                _ => None,
                            },
                            text_color: fg,
                            border: Border {
                                color: if read_all_focused { pal.focus_ring } else { Color::TRANSPARENT },
                                width: if read_all_focused { 2.0 } else { 0.0 },
                                radius: radius::XS.into(),
                            },
                            shadow: Shadow::default(),
                            snap: true,
                        }
                    });
                if let Some(m) = msg {
                    b = b.on_press(m);
                }
                let el: El<'a> = b.into();
                el
            },
        ]
        .align_y(Alignment::Center)
        .width(Fill)
        .padding(Padding { top: 0.0, bottom: 0.0, left: 12.0, right: 8.0 }),
    )
    .width(Fill)
    .height(Length::Fixed(42.0))
    .align_y(alignment::Vertical::Center);

    let body: El<'a> = if app.notifications.is_empty() {
        Column::new()
            .width(Fill)
            .align_x(Alignment::Center)
            .spacing(4)
            .padding(Padding { top: 26.0, bottom: 26.0, left: 20.0, right: 20.0 })
            .push(icons::icon("bell", 22.0, pal.text_muted))
            .push(vgap(4))
            .push(t("暂无通知", 13.0, Weight::Medium, pal.text_primary).line_height(1.4))
            .push(t("生成完成、失败与入库结果会出现在这里。", 12.0, Weight::Normal, pal.text_muted).line_height(1.5))
            .into()
    } else {
        let mut rows: Vec<El<'a>> = Vec::new();
        for n in &app.notifications {
            let nid = n.id;
            let row_focused = is_focus(app, &FocusKey::BellItem(nid));
            let (tone_color, tone_bg) = match n.tone {
                ToastKind::Success => (pal.success, pal.success_subtle),
                ToastKind::Warning => (pal.warning, pal.warning_subtle),
                ToastKind::Error => (pal.danger, pal.danger_subtle),
                ToastKind::Info => (pal.info, pal.info_subtle),
            };
            let mut r = Row::new().spacing(9).align_y(Alignment::Start);
            r = r.push(
                container(Space::new().width(2).height(Fill))
                    .width(2)
                    .height(Fill)
                    .style(style::fill(if n.read { Color::TRANSPARENT } else { pal.accent })),
            );
            r = r.push(
                container(icons::icon(n.icon, 15.0, tone_color))
                    .width(Length::Fixed(28.0))
                    .height(Length::Fixed(28.0))
                    .center_x(Length::Fixed(28.0))
                    .center_y(Length::Fixed(28.0))
                    .style(move |_| container::Style {
                        background: Some(style::solid(tone_bg)),
                        border: style::bd(mix(tone_bg, tone_color, 0.4), 1.0, radius::SM),
                        ..container::Style::default()
                    }),
            );
            r = r.push(
                Column::new()
                    .width(Fill)
                    .spacing(2)
                    .push(t(&n.title, 12.5, if n.read { Weight::Normal } else { Weight::Medium }, pal.text_primary).line_height(1.4))
                    .push(t(&n.body, 12.0, Weight::Normal, pal.text_secondary).line_height(1.45))
                    .push(t(n.time, 12.0, Weight::Normal, pal.text_disabled).line_height(1.3)),
            );
            r = r.push(if n.read {
                icons::icon("check", 13.0, pal.text_disabled)
            } else {
                w_dot(pal.accent, 6.0)
            });
            let content = r.padding(Padding { top: 8.0, bottom: 8.0, left: 8.0, right: 10.0 }).width(Fill).height(Fill);
            let btn = button(content)
                .on_press(Message::ReadNotification(nid))
                .width(Fill)
                .padding(0)
                .style(move |_, status| {
                    use button::Status::*;
                    let bg = match status {
                        Hovered => Some(style::solid(if n.read { pal.bg_hover } else { mix(pal.selection_fill, pal.accent, 0.06) })),
                        Pressed => Some(style::solid(pal.bg_active)),
                        _ => {
                            if n.read {
                                None
                            } else {
                                Some(style::solid(alpha(pal.accent, if pal.dark { 0.07 } else { 0.05 })))
                            }
                        }
                    };
                    button::Style {
                        background: bg,
                        text_color: pal.text_primary,
                        border: if row_focused {
                            style::bd(pal.focus_ring, 2.0, radius::SM)
                        } else {
                            Border::default()
                        },
                        shadow: Shadow::default(),
                        snap: true,
                    }
                });
            rows.push(btn.into());
            rows.push(hrule(pal));
        }
        // 去掉最后一条后的分隔线
        rows.pop();
        scrollable(Column::with_children(rows).width(Fill))
            .direction(style::vbar())
            .style(move |_, st| style::scroll_style(pal, st))
            .width(Fill)
            .height(Length::Shrink)
            .into()
    };

    let jobs_focused = is_focus(app, &FocusKey::BellJobs);
    let footer = container(
        row![
            button(
                row![
                    icons::icon("list-tasks", 14.0, pal.text_secondary),
                    hgap(6),
                    t("查看任务中心", 12.5, Weight::Medium, pal.text_secondary).line_height(1.3),
                ]
                .align_y(Alignment::Center),
            )
            .on_press(Message::Nav(Page::Jobs))
            .width(Fill)
            .height(Length::Fixed(32.0))
            .padding(Padding { top: 0.0, bottom: 0.0, left: 8.0, right: 8.0 })
            .style(move |_, status| {
                use button::Status::*;
                button::Style {
                    background: match status {
                        Hovered => Some(style::solid(pal.bg_hover)),
                        Pressed => Some(style::solid(pal.bg_active)),
                        _ => None,
                    },
                    text_color: pal.text_secondary,
                    border: Border {
                        color: if jobs_focused { pal.focus_ring } else { Color::TRANSPARENT },
                        width: if jobs_focused { 2.0 } else { 0.0 },
                        radius: radius::SM.into(),
                    },
                    shadow: Shadow::default(),
                    snap: true,
                }
            })
        ]
        .width(Fill)
        .padding(Padding { top: 4.0, bottom: 4.0, left: 6.0, right: 6.0 }),
    )
    .width(Fill);

    let panel = container(
        Column::new()
            .width(Fill)
            .push(header)
            .push(hrule(pal))
            .push(body)
            .push(hrule(pal))
            .push(footer),
    )
    .width(Length::Fixed(360.0))
    .max_height((app.window_size.height - 120.0).max(240.0))
    .style(style::popover(pal, radius::LG))
    .clip(true);
    scrim_anchor(pal, panel.into(), Message::CloseBellMenu, 10.0)
}

// ---------------------------------------------------------------------------
// Toast
// ---------------------------------------------------------------------------

pub fn toasts<'a>(app: &'a App) -> El<'a> {
    let pal = app.pal;
    if app.toasts.is_empty() {
        return Space::new().width(Fill).height(Fill).into();
    }
    let mut items: Vec<El<'a>> = Vec::new();
    for toast in &app.toasts {
        let (fg, bg, icon_name) = match toast.kind {
            ToastKind::Success => (pal.success, pal.success_subtle, "check-circle"),
            ToastKind::Warning => (pal.warning, pal.warning_subtle, "alert-triangle"),
            ToastKind::Info => (pal.info, pal.info_subtle, "info"),
            ToastKind::Error => (pal.danger, pal.danger_subtle, "alert-triangle"),
        };
        let mut r = Row::new().spacing(8).align_y(Alignment::Center);
        r = r.push(
            container(Space::new().width(3).height(Fill))
                .width(3)
                .height(Length::Fixed(28.0))
                .style(style::fill(fg)),
        );
        r = r.push(
            container(icons::icon(icon_name, 15.0, fg))
                .width(Length::Fixed(24.0))
                .height(Length::Fixed(24.0))
                .center_x(Length::Fixed(24.0))
                .center_y(Length::Fixed(24.0)),
        );
        r = r.push(
            container(t(&toast.text, 12.5, Weight::Normal, pal.text_primary).line_height(1.45))
                .max_width(360.0),
        );
        let tid = toast.id;
        if let Some(action) = toast.action {
            let label = match action {
                ToastAction::ViewGroup { .. } => "查看分组",
            };
            let mut ab = button(t_tight(label, 12.0, Weight::Medium, pal.accent))
                .padding(Padding { top: 3.0, bottom: 3.0, left: 6.0, right: 6.0 })
                .style(move |_, status| {
                    use button::Status::*;
                    button::Style {
                        background: match status {
                            Hovered => Some(style::solid(alpha(pal.accent, 0.12))),
                            Pressed => Some(style::solid(alpha(pal.accent, 0.20))),
                            _ => None,
                        },
                        text_color: pal.accent,
                        border: style::bd(alpha(pal.accent, 0.45), 1.0, radius::XS),
                        shadow: Shadow::default(),
                        snap: true,
                    }
                });
            ab = ab.on_press(Message::ToastAction(action));
            r = r.push(ab);
        }
        let close_btn = button(
            container(icons::icon("x", 12.0, pal.text_muted))
                .width(Length::Fixed(22.0))
                .height(Length::Fixed(22.0))
                .center_x(Length::Fixed(22.0))
                .center_y(Length::Fixed(22.0)),
        )
        .on_press(Message::ToastDismiss(tid))
        .padding(0)
        .style(move |_, status| {
            use button::Status::*;
            button::Style {
                background: match status {
                    Hovered | Pressed => Some(style::solid(pal.bg_hover)),
                    _ => None,
                },
                text_color: pal.text_muted,
                border: Border { color: Color::TRANSPARENT, width: 0.0, radius: radius::XS.into() },
                shadow: Shadow::default(),
                snap: true,
            }
        });
        r = r.push(close_btn);

        let card = container(r.padding(Padding { top: 8.0, bottom: 8.0, left: 4.0, right: 6.0 }))
            .width(Length::Shrink)
            .style(move |_| container::Style {
                background: Some(style::solid(pal.bg_overlay)),
                border: style::bd(pal.border_default, 1.0, radius::MD),
                shadow: pal.popover_shadow(),
                ..container::Style::default()
            })
            .clip(true);
        let _ = bg;
        items.push(card.into());
    }

    container(
        container(Column::with_children(items).spacing(8).align_x(Alignment::Center))
            .width(Fill)
            .align_x(alignment::Horizontal::Center),
    )
    .width(Fill)
    .height(Fill)
    .align_x(alignment::Horizontal::Center)
    .align_y(alignment::Vertical::Bottom)
    .padding(Padding { top: 0.0, bottom: 42.0, left: 20.0, right: 20.0 })
    .into()
}

// ---------------------------------------------------------------------------
// 大图预览
// ---------------------------------------------------------------------------

fn meta_pair<'a>(pal: Palette, label: &'a str, value: String) -> El<'a> {
    container(
        row![
            container(t(label, 12.0, Weight::Normal, pal.text_muted).line_height(1.4)).width(Length::Fixed(64.0)),
            container(
                t_mono(value, 12.0, Weight::Normal, pal.text_primary)
                    .line_height(1.45)
                    .wrapping(iced::widget::text::Wrapping::None),
            )
            .width(Fill),
        ]
        .align_y(Alignment::Start)
        .width(Fill),
    )
    .width(Fill)
    .padding(Padding { top: 3.0, bottom: 3.0, left: 0.0, right: 0.0 })
    .into()
}

pub fn preview<'a>(app: &'a App) -> El<'a> {
    let pal = app.pal;
    let Some(pv) = app.preview.as_ref() else {
        return Space::new().width(Fill).height(Fill).into();
    };
    let Some(session) = app.active_session() else {
        return Space::new().width(Fill).height(Fill).into();
    };
    let Some(tile) = session.tile(pv.tile_id) else {
        return Space::new().width(Fill).height(Fill).into();
    };
    let Some(done) = tile.done() else {
        return Space::new().width(Fill).height(Fill).into();
    };

    let ids: Vec<TileId> = app
        .visible_tile_ids(session)
        .into_iter()
        .filter(|id| session.tile(*id).map(|t| t.state.is_done()).unwrap_or(false))
        .collect();
    let pos = ids.iter().position(|x| *x == pv.tile_id).unwrap_or(0);
    let total = ids.len().max(1);

    let win_w = app.window_size.width;
    let win_h = app.window_size.height;
    let panel_w = (win_w - 48.0).clamp(320.0, 1360.0);
    let panel_h = (win_h - 44.0).clamp(280.0, 940.0);
    let info_w = if panel_w < 760.0 { 232.0 } else { 296.0 };

    // ---- 顶栏 ----
    let top = container(
        row![
            icons::icon("eye", 16.0, pal.text_secondary),
            hgap(8),
            container(
                t(&session.title, 13.5, Weight::Medium, pal.text_primary)
                    .line_height(1.35)
                    .wrapping(iced::widget::text::Wrapping::None),
            )
            .width(Fill),
            t_mono(format!("第 {} / {} 张", pos + 1, total), 12.0, Weight::Medium, pal.text_secondary)
                .line_height(1.3),
            hgap(8),
            w_icon_button(
                pal,
                Btn::Ghost,
                "x",
                Some("关闭预览 (Esc)"),
                Some(Message::PreviewClose),
                false,
                30.0,
                16.0,
            ),
        ]
        .align_y(Alignment::Center)
        .width(Fill)
        .padding(Padding { top: 0.0, bottom: 0.0, left: 14.0, right: 8.0 }),
    )
    .width(Fill)
    .height(Length::Fixed(44.0))
    .align_y(alignment::Vertical::Center);

    // ---- 图片区 ----
    let (dw, dh) = crate::assets::dims(done.asset);
    let aspect = (dw as f32 / dh.max(1) as f32).clamp(0.2, 5.0);
    let stage_w = (panel_w - info_w - 2.0).max(200.0);
    let stage_h = (panel_h - 44.0 - 50.0).max(160.0);
    let _ = aspect;

    let img_area: El<'a> = if pv.zoomed {
        let zoom_h = stage_h * 1.7;
        let zoom_w = (stage_w * 1.25).max(420.0);
        let big = container(art(done.asset, Length::Fixed(zoom_w), Length::Fixed(zoom_h), ContentFit::Contain))
            .width(Fill)
            .center_x(Fill)
            .padding(18);
        scrollable(big)
            .direction(style::vbar())
            .style(move |_, st| style::scroll_style(pal, st))
            .width(Fill)
            .height(Fill)
            .into()
    } else {
        container(
            container(art(done.asset, Fill, Fill, ContentFit::Contain))
                .width(Fill)
                .height(Fill)
                .padding(22),
        )
        .width(Fill)
        .height(Fill)
        .style(style::fill(pal.bg_sunken))
        .into()
    };

    let prev_btn: El<'a> = w_icon_button(
        pal,
        Btn::Secondary,
        "chevron-left",
        Some("上一张 (←)"),
        Some(Message::PreviewPrev),
        false,
        38.0,
        19.0,
    );
    let next_btn: El<'a> = w_icon_button(
        pal,
        Btn::Secondary,
        "chevron-right",
        Some("下一张 (→)"),
        Some(Message::PreviewNext),
        false,
        38.0,
        19.0,
    );
    let prev_layer: El<'a> = container(prev_btn)
        .width(Fill)
        .height(Fill)
        .padding(12)
        .align_x(alignment::Horizontal::Left)
        .align_y(alignment::Vertical::Center)
        .into();
    let next_layer: El<'a> = container(next_btn)
        .width(Fill)
        .height(Fill)
        .padding(12)
        .align_x(alignment::Horizontal::Right)
        .align_y(alignment::Vertical::Center)
        .into();
    let click_layer: El<'a> = mouse_area(
        container(Space::new())
            .width(Fill)
            .height(Fill),
    )
    .on_press(Message::PreviewToggleZoom)
    .interaction(iced::mouse::Interaction::ZoomIn)
    .into();
    let zoom_badge: El<'a> = container(
        container(
            t(
                if pv.zoomed { "已放大 · 点击图片或按 Space 还原" } else { "点击图片或按 Space 放大" },
                12.0,
                Weight::Normal,
                pal.text_muted,
            )
            .line_height(1.3),
        )
        .padding(Padding { top: 3.0, bottom: 3.0, left: 8.0, right: 8.0 })
        .style(move |_| container::Style {
            background: Some(style::solid(pal.bg_overlay)),
            border: style::bd(pal.border_subtle, 1.0, radius::SM),
            ..container::Style::default()
        }),
    )
    .width(Fill)
    .height(Fill)
    .padding(12)
    .align_x(alignment::Horizontal::Center)
    .align_y(alignment::Vertical::Bottom)
    .into();

    let stage = Stack::with_children(vec![img_area, click_layer, prev_layer, next_layer, zoom_badge])
        .width(Fill)
        .height(Fill);

    // ---- 右侧信息栏 ----
    let archived_text = done.archived.as_ref().map(|a| format!("{} / {}", a.character_name, a.group_name));
    let mut info = Column::new().width(Fill).spacing(0);
    info = info.push(
        container(
            Row::new().spacing(6).align_y(Alignment::Center).push(
                if let Some(ref ar) = done.archived {
                    w_badge(pal, format!("已入库 · {} / {}", ar.character_name, ar.group_name), pal.success, pal.success_subtle, Some("archive"))
                } else {
                    w_badge(pal, "未入库", pal.text_secondary, pal.bg_sunken, None)
                },
            ),
        )
        .width(Fill)
        .padding(Padding { top: 12.0, bottom: 8.0, left: 14.0, right: 14.0 }),
    );
    info = info.push(
        container(
            Column::new()
                .width(Fill)
                .spacing(0)
                .push(meta_pair(pal, "输出尺寸", done.target_size.to_string()))
                .push(meta_pair(pal, "原始画幅", format!("{} × {}", dw, dh)))
                .push(meta_pair(pal, "种子", fmt_thousands(done.seed)))
                .push(meta_pair(pal, "请求 ID", format!("req-{:06x}", done.seed & 0xFF_FFFF)))
                .push(meta_pair(pal, "耗时", fmt_elapsed(done.elapsed_ms as u128)))
                .push(meta_pair(pal, "创建时间", done.created.to_string()))
                .push(meta_pair(
                    pal,
                    "目标角色",
                    session
                        .character_id
                        .and_then(|cid| app.character(cid))
                        .map(|c| c.name.clone())
                        .unwrap_or_else(|| "未指定角色".into()),
                ))
                .push(meta_pair(
                    pal,
                    "目标分组",
                    archived_text.clone().unwrap_or_else(|| "尚未入库".into()),
                )),
        )
        .width(Fill)
        .padding(Padding { top: 0.0, bottom: 8.0, left: 14.0, right: 14.0 }),
    );
    if !session.refs.is_empty() {
        let mut ref_row = Row::new().spacing(6).align_y(Alignment::Center);
        for (i, r) in session.refs.iter().enumerate() {
            let thumb: El<'a> = container(ref_art(r, Fill, Fill, ContentFit::Cover))
                .width(Length::Fixed(42.0))
                .height(Length::Fixed(42.0))
                .clip(true)
                .style(move |_| container::Style {
                    background: Some(style::solid(pal.bg_sunken)),
                    border: style::bd(pal.border_default, 1.0, radius::SM),
                    ..container::Style::default()
                })
                .into();
            ref_row = ref_row.push(w_tip(
                thumb,
                format!("参考图 {} · {}", i + 1, ellipsize(&r.title, 16)),
                pal,
                iced::widget::tooltip::Position::Top,
            ));
        }
        info = info.push(
            container(
                Column::new()
                    .width(Fill)
                    .spacing(6)
                    .push(t(format!("参考图 · {}", session.refs.len()), 12.0, Weight::Medium, pal.text_muted).line_height(1.3))
                    .push(ref_row),
            )
            .width(Fill)
            .padding(Padding { top: 10.0, bottom: 10.0, left: 14.0, right: 14.0 }),
        );
    }
    info = info.push(hrule(pal));
    info = info.push(
        container(
            Column::new()
                .width(Fill)
                .spacing(5)
                .push(t("画面描述", 12.0, Weight::Medium, pal.text_muted).line_height(1.3))
                .push(
                    t(session.brief_text(), 12.0, Weight::Normal, pal.text_secondary).line_height(1.55),
                )
                .push(vgap(4))
                .push(t("最终提示词", 12.0, Weight::Medium, pal.text_muted).line_height(1.3))
                .push(
                    if done.archived.is_some() {
                        t("—", 12.0, Weight::Normal, pal.text_disabled)
                    } else {
                        t(
                            if session.prompt_text().trim().is_empty() {
                                session.brief_text()
                            } else {
                                session.prompt_text()
                            },
                            12.0,
                            Weight::Normal,
                            pal.text_secondary,
                        )
                    }
                    .line_height(1.55),
                ),
        )
        .width(Fill)
        .padding(Padding { top: 10.0, bottom: 12.0, left: 14.0, right: 14.0 }),
    );
    let info_scroll = scrollable(info)
        .direction(style::vbar())
        .style(move |_, st| style::scroll_style(pal, st))
        .width(Length::Fixed(info_w))
        .height(Fill);

    let middle = Row::new()
        .width(Fill)
        .height(Fill)
        .push(container(stage).width(Fill).height(Fill).style(style::fill(pal.bg_sunken)))
        .push(vrule(pal))
        .push(container(info_scroll).width(Length::Fixed(info_w)).height(Fill).style(style::fill(pal.bg_surface)));

    // ---- 底部操作条 ----
    let fav_label = if done.favorite { "已收藏" } else { "收藏" };
    let fav_btn = w_button_icon(
        pal,
        if done.favorite { Btn::Secondary } else { Btn::Ghost },
        "star",
        fav_label,
        Some(Message::PreviewFavorite),
        is_focus(app, &FocusKey::PreviewFavorite),
        32.0,
        12.0,
        12.5,
        false,
    );
    let save_btn: El<'a> = if let Some(ref ar) = done.archived {
        w_button_icon(
            pal,
            Btn::Secondary,
            "archive",
            format!("已入库 · {} / {}", ar.character_name, ar.group_name),
            None,
            false,
            32.0,
            12.0,
            12.5,
            false,
        )
    } else {
        w_button_icon(
            pal,
            Btn::Primary,
            "archive",
            "保存所选",
            Some(Message::PreviewSave),
            is_focus(app, &FocusKey::PreviewSave),
            32.0,
            12.0,
            12.5,
            false,
        )
    };

    let hint_keys = |keys: &[(&'static str, &'static str)]| -> Row<'a, Message> {
        let mut r = Row::new().spacing(5).align_y(Alignment::Center);
        for (k, label) in keys {
            r = r.push(w_kbd(*k, pal));
            r = r.push(t(*label, 12.0, Weight::Normal, pal.text_muted).line_height(1.3));
            r = r.push(hgap(5));
        }
        r
    };

    let bottom = container(
        Row::new()
            .width(Fill)
            .align_y(Alignment::Center)
            .push(hint_keys(&[("←", "上一张"), ("→", "下一张"), ("Space", "放大"), ("B", "收藏"), ("Esc", "关闭")]))
            .push(hspring())
            .push(fav_btn)
            .push(hgap(8))
            .push(save_btn)
            .padding(Padding { top: 0.0, bottom: 0.0, left: 14.0, right: 12.0 }),
    )
    .width(Fill)
    .height(Length::Fixed(50.0))
    .align_y(alignment::Vertical::Center)
    .style(style::fill(pal.bg_surface));

    let panel = container(
        Column::new()
            .width(Fill)
            .height(Fill)
            .push(top.style(style::fill(pal.bg_surface)))
            .push(hrule(pal))
            .push(middle)
            .push(hrule(pal))
            .push(bottom),
    )
    .width(Length::Fixed(panel_w))
    .height(Length::Fixed(panel_h))
    .style(style::dialog(pal, radius::LG))
    .clip(true);

    let center = mouse_area(panel).on_press(Message::Noop);
    let layer = container(center)
        .width(Fill)
        .height(Fill)
        .center_x(Fill)
        .center_y(Fill)
        .style(style::fill(pal.scrim));
    mouse_area(layer).on_press(Message::PreviewClose).into()
}

// ---------------------------------------------------------------------------
// 参考图选择器
// ---------------------------------------------------------------------------

pub fn ref_picker<'a>(app: &'a App) -> El<'a> {
    let pal = app.pal;
    let Some(p) = app.picker.as_ref() else {
        return Space::new().width(Fill).height(Fill).into();
    };
    let Some(cur_char) = app.character(p.char_id).or_else(|| app.characters.first()) else {
        return Space::new().width(Fill).height(Fill).into();
    };

    let (refs_len, base) = if p.for_gen {
        let uploaded = app
            .image_gen
            .as_ref()
            .map(|g| g.refs.iter().filter(|r| r.uploaded).count())
            .unwrap_or(0);
        (uploaded, uploaded)
    } else {
        let refs_len = app.active_session().map(|s| s.refs.len()).unwrap_or(0);
        let base = if p.replace.is_some() { refs_len.saturating_sub(1) } else { refs_len };
        (refs_len, base)
    };
    let cap = MAX_REFS.saturating_sub(base);

    let win_w = app.window_size.width;
    let win_h = app.window_size.height;
    let panel_w = (win_w - 40.0).clamp(320.0, 800.0);
    let panel_h = (win_h - 88.0).clamp(320.0, 592.0);
    let side_w = if panel_w < 700.0 { 168.0 } else { 196.0 };
    let cols: usize = if panel_w < 700.0 { 3 } else { 4 };

    // ---- 头部 ----
    let sub = if p.for_gen {
        format!("最多可选 {cap} 张参考图；已上传的本地参考图会保留")
    } else {
        format!(
            "将写入参考槽位 {}/{} · 还可选 {cap} 张",
            p.replace.map(|i| i + 1).unwrap_or(refs_len + 1),
            MAX_REFS
        )
    };
    let title_owned = if p.for_gen {
        "从图片库选择参考图".to_string()
    } else {
        match p.replace {
            Some(i) => format!("替换第 {} 张参考图", i + 1),
            None => "添加参考图".to_string(),
        }
    };
    let header_row = container(
        row![
            icons::icon("images", 17.0, pal.accent),
            hgap(8),
            t(title_owned, 14.0, Weight::Semibold, pal.text_primary).line_height(1.3),
            hgap(2),
            container(
                t(sub, 12.0, Weight::Normal, pal.text_muted)
                    .line_height(1.3)
                    .wrapping(iced::widget::text::Wrapping::None),
            )
            .width(Fill),
            w_icon_button(
                pal,
                Btn::Ghost,
                "x",
                Some("关闭 (Esc)"),
                Some(Message::PickerCancel),
                false,
                28.0,
                15.0,
            ),
        ]
        .align_y(Alignment::Center)
        .width(Fill)
        .padding(Padding { top: 0.0, bottom: 0.0, left: 16.0, right: 10.0 }),
    )
    .width(Fill)
    .height(Length::Fixed(48.0))
    .align_y(alignment::Vertical::Center);

    // ---- 左侧角色列表 ----
    let mut char_items: Vec<El<'a>> = Vec::new();
    for c in &app.characters {
        let active = c.id == cur_char.id;
        let focused = is_focus(app, &FocusKey::PickerChar(c.id));
        let thumb = c
            .groups
            .first()
            .and_then(|g| g.images.first())
            .map(|i| i.key)
            .unwrap_or("studio-1");
        let count = c.groups.iter().map(|g| g.images.len()).sum::<usize>();
        let content = row![
            container(art(thumb, Length::Fixed(28.0), Length::Fixed(28.0), ContentFit::Cover))
                .width(Length::Fixed(28.0))
                .height(Length::Fixed(28.0))
                .style(style::fill(pal.bg_active))
                .clip(true),
            hgap(8),
            Column::new()
                .width(Fill)
                .spacing(1)
                .push(
                    t(&c.name, 12.5, if active { Weight::Medium } else { Weight::Normal }, if active { pal.text_primary } else { pal.text_secondary })
                        .line_height(1.3)
                        .wrapping(iced::widget::text::Wrapping::None),
                )
                .push(
                    t(format!("{} 张素材", count), 12.0, Weight::Normal, pal.text_muted)
                        .line_height(1.25)
                        .wrapping(iced::widget::text::Wrapping::None),
                ),
        ]
        .align_y(Alignment::Center)
        .width(Fill);
        let cid = c.id;
        let btn = button(content)
            .on_press(Message::PickerChar(cid))
            .width(Fill)
            .height(Length::Fixed(46.0))
            .padding(Padding { top: 0.0, bottom: 0.0, left: 8.0, right: 8.0 })
            .style(move |_, status| {
                use button::Status::*;
                let bg = match status {
                    Hovered => Some(style::solid(if active { mix(pal.selection_fill, pal.accent, 0.08) } else { pal.bg_hover })),
                    Pressed => Some(style::solid(pal.bg_active)),
                    _ => {
                        if active {
                            Some(style::solid(pal.selection_fill))
                        } else {
                            None
                        }
                    }
                };
                button::Style {
                    background: bg,
                    text_color: pal.text_primary,
                    border: Border {
                        color: if focused {
                            pal.focus_ring
                        } else if active {
                            pal.accent_border
                        } else {
                            Color::TRANSPARENT
                        },
                        width: if focused { 2.0 } else { 1.0 },
                        radius: radius::SM.into(),
                    },
                    shadow: Shadow::default(),
                    snap: true,
                }
            });
        char_items.push(container(btn).width(Fill).padding(Padding { top: 0.0, bottom: 0.0, left: 6.0, right: 6.0 }).into());
    }
    let char_list = scrollable(
        Column::with_children(char_items)
            .width(Fill)
            .spacing(2)
            .padding(Padding { top: 8.0, bottom: 8.0, left: 4.0, right: 4.0 }),
    )
    .direction(style::vbar())
    .style(move |_, st| style::scroll_style(pal, st))
    .width(Fill)
    .height(Fill);
    let left = container(char_list)
        .width(Length::Fixed(side_w))
        .height(Fill)
        .style(style::fill(pal.bg_surface));

    // ---- 右侧：分组标签 + 搜索 + 网格 ----
    // 分组 tabs
    let mut tabs: Vec<El<'a>> = Vec::new();
    let tab_label = |label: String, selected: bool, msg: Message, focused: bool| -> El<'a> {
        let fg = if selected { pal.accent } else { pal.text_secondary };
        let b = button(
            container(t_tight(label, 12.0, Weight::Medium, fg))
                .height(Length::Fixed(26.0))
                .align_y(alignment::Vertical::Center),
        )
        .on_press(msg)
        .height(Length::Fixed(28.0))
        .padding(Padding { top: 0.0, bottom: 0.0, left: 10.0, right: 10.0 })
        .style(move |_, status| {
            use button::Status::*;
            let bg = match status {
                Hovered => Some(style::solid(if selected { mix(pal.accent_subtle, pal.accent, 0.10) } else { pal.bg_hover })),
                Pressed => Some(style::solid(pal.bg_active)),
                _ => {
                    if selected {
                        Some(style::solid(pal.accent_subtle))
                    } else {
                        None
                    }
                }
            };
            button::Style {
                background: bg,
                text_color: fg,
                border: style::bd(
                    if focused {
                        pal.focus_ring
                    } else if selected {
                        pal.accent_border
                    } else {
                        pal.border_subtle
                    },
                    if focused { 2.0 } else { 1.0 },
                    radius::XS,
                ),
                shadow: Shadow::default(),
                snap: true,
            }
        });
        b.into()
    };
    tabs.push(tab_label(
        "全部".to_string(),
        p.group_id == 0,
        Message::PickerGroup(0),
        is_focus(app, &FocusKey::PickerGroup(0)),
    ));
    for g in &cur_char.groups {
        tabs.push(tab_label(
            g.name.clone(),
            p.group_id == g.id,
            Message::PickerGroup(g.id),
            is_focus(app, &FocusKey::PickerGroup(g.id)),
        ));
    }
    let tabs_row = scrollable(
        Row::with_children(tabs).spacing(4).align_y(Alignment::Center).padding(Padding { top: 0.0, bottom: 0.0, left: 0.0, right: 8.0 }),
    )
    .direction(style::hbar())
    .style(move |_, st| style::scroll_style(pal, st))
    .width(Fill)
    .height(Length::Fixed(34.0));

    let search = text_input("搜索素材名称…", &p.query)
        .id(app.id_picker.clone())
        .on_input(Message::PickerQuery)
        .on_submit(Message::PickerConfirm)
        .padding(Padding { top: 7.0, bottom: 7.0, left: 8.0, right: 8.0 })
        .size(12.5)
        .font(cjk(Weight::Normal))
        .style(move |_, st| style::input(pal, st));
    let search_row = row![
        container(icons::icon("search", 15.0, pal.text_muted))
            .width(Length::Fixed(34.0))
            .height(Length::Fixed(34.0))
            .center_x(Length::Fixed(34.0))
            .center_y(Length::Fixed(34.0))
            .style(move |_| container::Style {
                background: Some(style::solid(pal.bg_sunken)),
                border: style::bd(pal.border_default, 1.0, radius::SM),
                ..container::Style::default()
            }),
        hgap(6),
        container(search).width(Fill),
    ]
    .align_y(Alignment::Center)
    .width(Fill);

    // 过滤后的素材（与 App::picker_visible 保持同一顺序，供键盘焦点索引）
    let entries = app.picker_visible();

    let item_w: f32 = if cols == 3 { 128.0 } else { 112.0 };
    let img_h: f32 = 82.0;
    let grid_body: El<'a> = if entries.is_empty() {
        container(w_empty(
            pal,
            "search",
            "没有匹配的素材",
            "换个关键词，或切换到其他分组与角色。",
            None,
        ))
        .width(Fill)
        .height(Length::Fixed(270.0))
        .into()
    } else {
        let mut rows: Vec<El<'a>> = Vec::new();
        for (row_i, chunk) in entries.chunks(cols).enumerate() {
            let mut r = Row::new().spacing(8).align_y(Alignment::Start);
            for (col_i, (key, title)) in chunk.iter().enumerate() {
                let key: &'static str = *key;
                let flat_idx = row_i * cols + col_i;
                let focused = is_focus(app, &FocusKey::PickerImage(flat_idx));
                let picked_pos = p.picked.iter().position(|k| *k == key);
                let selected = picked_pos.is_some();
                let full = p.picked.len() >= cap;
                let dimmed = !selected && full;

                let thumb: El<'a> = container(
                    container(art(key, Length::Fixed(item_w), Length::Fixed(img_h), ContentFit::Cover))
                        .width(Length::Fixed(item_w))
                        .height(Length::Fixed(img_h))
                        .clip(true),
                )
                .width(Length::Fixed(item_w))
                .height(Length::Fixed(img_h))
                .style(style::fill(pal.bg_sunken))
                .clip(true)
                .into();

                let mut layers: Vec<El<'a>> = vec![thumb];
                if dimmed {
                    layers.push(
                        container(Space::new())
                            .width(Length::Fixed(item_w))
                            .height(Length::Fixed(img_h))
                            .style(move |_| container::Style {
                                background: Some(style::solid(alpha(pal.bg_canvas, 0.62))),
                                ..container::Style::default()
                            })
                            .into(),
                    );
                }
                if let Some(posi) = picked_pos {
                    let num_badge: El<'a> = container(
                        container(t_mono(format!("{}", posi + 1), 12.0, Weight::Medium, pal.on_accent).line_height(1.2))
                            .width(Length::Fixed(20.0))
                            .height(Length::Fixed(20.0))
                            .center_x(Length::Fixed(20.0))
                            .center_y(Length::Fixed(20.0))
                            .style(move |_| container::Style {
                                background: Some(style::solid(pal.accent)),
                                border: style::bd(alpha(pal.bg_canvas, 0.5), 1.0, radius::SM),
                                ..container::Style::default()
                            }),
                    )
                    .width(Fill)
                    .height(Fill)
                    .padding(5)
                    .align_x(alignment::Horizontal::Right)
                    .align_y(alignment::Vertical::Top)
                    .into();
                    layers.push(num_badge);
                }

                let stack = Stack::with_children(layers)
                    .width(Length::Fixed(item_w))
                    .height(Length::Fixed(img_h));
                let bordered = container(stack)
                    .width(Length::Fixed(item_w + 2.0))
                    .height(Length::Fixed(img_h + 2.0))
                    .style(move |_| container::Style {
                        background: Some(style::solid(pal.bg_sunken)),
                        border: style::bd(
                            if focused {
                                pal.focus_ring
                            } else if selected {
                                pal.accent
                            } else {
                                pal.border_subtle
                            },
                            if focused || selected { 2.0 } else { 1.0 },
                            radius::SM,
                        ),
                        ..container::Style::default()
                    })
                    .clip(true);

                let card = Column::new()
                    .width(Length::Fixed(item_w + 2.0))
                    .spacing(4)
                    .push(bordered)
                    .push(
                        container(
                            t(
                                title.clone(),
                                12.0,
                                if selected { Weight::Medium } else { Weight::Normal },
                                if dimmed { pal.text_disabled } else if selected { pal.text_primary } else { pal.text_secondary },
                            )
                            .line_height(1.3)
                            .wrapping(iced::widget::text::Wrapping::None),
                        )
                        .width(Length::Fixed(item_w + 2.0))
                        .padding(Padding { top: 0.0, bottom: 0.0, left: 1.0, right: 1.0 }),
                    );
                let btn = button(
                    container(card)
                        .width(Fill)
                        .padding(Padding::new(0.0)),
                )
                .on_press(Message::PickerToggle(key))
                .width(Length::Fixed(item_w + 2.0))
                .padding(0)
                .style(move |_, _| button::Style {
                    background: None,
                    text_color: pal.text_primary,
                    border: Border::default(),
                    shadow: Shadow::default(),
                    snap: true,
                });
                let wrapped = container(btn)
                    .width(Length::Fixed(item_w + 2.0))
                    .padding(Padding { top: 4.0, bottom: 4.0, left: 0.0, right: 0.0 });
                r = r.push(wrapped);
            }
            rows.push(r.into());
            rows.push(vgap(8));
        }
        container(
            scrollable(
                container(Column::with_children(rows).width(Fill).padding(Padding { top: 8.0, bottom: 10.0, left: 0.0, right: 6.0 }))
                    .width(Fill),
            )
            .direction(style::vbar())
            .style(move |_, st| style::scroll_style(pal, st))
            .width(Fill)
            .height(Fill),
        )
        .width(Fill)
        .height(Fill)
        .padding(Padding { top: 0.0, bottom: 0.0, left: 12.0, right: 0.0 })
        .style(move |_| container::Style {
            background: None,
            ..container::Style::default()
        })
        .into()
    };
    let mut right_col = Column::new().width(Fill).height(Fill).spacing(8);
    right_col = right_col.push(container(tabs_row).padding(Padding { top: 10.0, bottom: 0.0, left: 12.0, right: 0.0 }));
    right_col = right_col.push(container(search_row).padding(Padding { top: 0.0, bottom: 0.0, left: 12.0, right: 10.0 }));
    right_col = right_col.push(grid_body);

    let body = Row::new()
        .width(Fill)
        .height(Fill)
        .push(left)
        .push(vrule(pal))
        .push(container(right_col).width(Fill).height(Fill));

    // ---- 底部操作条 ----
    let mut picked_strip = Row::new().spacing(5).align_y(Alignment::Center);
    if p.picked.is_empty() {
        picked_strip = picked_strip.push(
            t("点击缩略图，或按 Tab 聚焦后回车选择参考图；选中顺序即参考顺序。", 12.0, Weight::Normal, pal.text_muted).line_height(1.35),
        );
    } else {
        for (i, key) in p.picked.iter().enumerate() {
            let key: &'static str = key;
            picked_strip = picked_strip.push(
                container(
                    Stack::with_children(vec![
                        container(art(key, Length::Fixed(30.0), Length::Fixed(30.0), ContentFit::Cover))
                            .width(Length::Fixed(30.0))
                            .height(Length::Fixed(30.0))
                            .clip(true)
                            .into(),
                        container(
                            container(t_mono(format!("{}", i + 1), 12.0, Weight::Medium, pal.on_accent).line_height(1.1))
                                .padding(Padding { top: 0.5, bottom: 0.5, left: 3.0, right: 3.0 })
                                .style(move |_| container::Style {
                                    background: Some(style::solid(pal.accent)),
                                    ..container::Style::default()
                                }),
                        )
                        .width(Fill)
                        .height(Fill)
                        .padding(1)
                        .align_x(alignment::Horizontal::Right)
                        .align_y(alignment::Vertical::Bottom)
                        .into(),
                    ])
                    .width(Length::Fixed(30.0))
                    .height(Length::Fixed(30.0)),
                )
                .style(move |_| container::Style {
                    background: None,
                    border: style::bd(pal.accent, 1.0, radius::XS),
                    ..container::Style::default()
                })
                .clip(true),
            );
        }
    }

    let upload_enabled = p.picked.len() < cap;
    let confirm_enabled = !p.picked.is_empty();
    let confirm_icon = "check";
    let confirm_label = match p.replace {
        Some(_) => "确认替换",
        None => "确认添加",
    };
    let count_color = if p.picked.len() >= cap && cap > 0 { pal.accent } else { pal.text_secondary };
    let bottom = container(
        row![
            container(
                t_mono(format!("已选 {} / {}", p.picked.len(), cap), 12.0, Weight::Medium, count_color).line_height(1.3),
            )
            .width(Length::Fixed(76.0)),
            hgap(6),
            container(picked_strip).width(Fill),
            hgap(8),
            w_button_icon(
                pal,
                Btn::Secondary,
                "upload",
                "上传模拟图",
                if upload_enabled { Some(Message::PickerUpload) } else { None },
                is_focus(app, &FocusKey::PickerUpload),
                32.0,
                10.0,
                12.0,
                false,
            ),
            hgap(6),
            w_button(
                pal,
                Btn::Secondary,
                "取消",
                Some(Message::PickerCancel),
                is_focus(app, &FocusKey::PickerCancel),
                32.0,
                14.0,
                12.5,
                false,
            ),
            hgap(6),
            w_button_icon(
                pal,
                Btn::Primary,
                confirm_icon,
                confirm_label,
                if confirm_enabled { Some(Message::PickerConfirm) } else { None },
                is_focus(app, &FocusKey::PickerConfirm),
                32.0,
                14.0,
                12.5,
                false,
            ),
        ]
        .align_y(Alignment::Center)
        .width(Fill)
        .padding(Padding { top: 0.0, bottom: 0.0, left: 14.0, right: 12.0 }),
    )
    .width(Fill)
    .height(Length::Fixed(54.0))
    .align_y(alignment::Vertical::Center)
    .style(style::fill(pal.bg_surface));

    let panel = container(
        Column::new()
            .width(Fill)
            .height(Fill)
            .push(header_row)
            .push(hrule(pal))
            .push(body)
            .push(hrule(pal))
            .push(bottom),
    )
    .width(Length::Fixed(panel_w))
    .height(Length::Fixed(panel_h))
    .style(style::dialog(pal, radius::LG))
    .clip(true);

    scrim_center(pal, panel.into(), Message::PickerCancel)
}

/// 名称输入对话框：新建分组 / 重命名分组 / 重命名角色。
pub fn name_dialog<'a>(app: &'a App) -> El<'a> {
    let pal = app.pal;
    let Some(d) = app.name_dialog.as_ref() else {
        return Space::new().width(Fill).height(Fill).into();
    };
    let chars = d.value.chars().count();
    let input = text_input(d.placeholder, &d.value)
        .id(app.id_name.clone())
        .on_input(Message::NameInput)
        .on_submit(Message::NameConfirm)
        .padding(Padding { top: 8.0, bottom: 8.0, left: 10.0, right: 10.0 })
        .size(13.5)
        .font(cjk(Weight::Normal))
        .style(move |_, st| style::input(pal, st));

    let header = container(
        row![
            icons::icon(d.icon, 17.0, pal.accent),
            hgap(8),
            t(d.title.clone(), 14.0, Weight::Semibold, pal.text_primary).line_height(1.3),
            hspring(),
            w_icon_button(
                pal,
                Btn::Ghost,
                "x",
                Some("取消 (Esc)"),
                Some(Message::NameCancel),
                false,
                28.0,
                15.0,
            ),
        ]
        .align_y(Alignment::Center)
        .width(Fill)
        .padding(Padding { top: 0.0, bottom: 0.0, left: 16.0, right: 10.0 }),
    )
    .width(Fill)
    .height(Length::Fixed(48.0))
    .align_y(alignment::Vertical::Center);

    let body = container(
        Column::new()
            .width(Fill)
            .spacing(6)
            .push(t("名称", 12.0, Weight::Medium, pal.text_secondary).line_height(1.3))
            .push(input)
            .push(
                t(
                    format!("最多 30 个字符 · 当前 {chars} 个"),
                    12.0,
                    Weight::Normal,
                    if chars >= 30 { pal.warning } else { pal.text_muted },
                )
                .line_height(1.35),
            ),
    )
    .width(Fill)
    .padding(Padding { top: 14.0, bottom: 14.0, left: 16.0, right: 16.0 });

    let footer = container(
        row![
            t("Enter 确认 · Esc 取消", 12.0, Weight::Normal, pal.text_muted).line_height(1.3),
            hspring(),
            w_button(pal, Btn::Secondary, "取消", Some(Message::NameCancel), false, 32.0, 14.0, 12.5, false),
            hgap(8),
            w_button(pal, Btn::Primary, "确定", Some(Message::NameConfirm), false, 32.0, 16.0, 12.5, false),
        ]
        .align_y(Alignment::Center)
        .width(Fill)
        .padding(Padding { top: 0.0, bottom: 0.0, left: 16.0, right: 12.0 }),
    )
    .width(Fill)
    .height(Length::Fixed(52.0))
    .align_y(alignment::Vertical::Center);

    let panel = container(
        Column::new()
            .width(Fill)
            .push(header)
            .push(hrule(pal))
            .push(body)
            .push(hrule(pal))
            .push(footer),
    )
    .width(Length::Fixed(420.0))
    .style(style::dialog(pal, radius::LG))
    .clip(true);
    scrim_center(pal, panel.into(), Message::NameCancel)
}

// ---------------------------------------------------------------------------
// 保存所选对话框
// ---------------------------------------------------------------------------

pub fn save_dialog<'a>(app: &'a App) -> El<'a> {
    let pal = app.pal;
    let Some(save) = app.save.as_ref() else {
        return Space::new().width(Fill).height(Fill).into();
    };
    let saving = save.status == SaveStatus::Saving;
    let picked_n = save.picked.len();

    let win_w = app.window_size.width;
    let win_h = app.window_size.height;
    let panel_w = (win_w - 40.0).clamp(340.0, 600.0);

    // ---- 头部 ----
    let header = container(
        row![
            icons::icon("archive", 17.0, pal.accent),
            hgap(8),
            t("保存所选图片", 14.0, Weight::Semibold, pal.text_primary).line_height(1.3),
            hgap(2),
            container(
                t(
                    format!("{picked_n} 张 · 写入目标角色的保存分组"),
                    12.0,
                    Weight::Normal,
                    pal.text_muted,
                )
                .line_height(1.3)
                .wrapping(iced::widget::text::Wrapping::None),
            )
            .width(Fill),
            w_icon_button(
                pal,
                Btn::Ghost,
                "x",
                Some("取消保存 (Esc)"),
                if saving { None } else { Some(Message::SaveCancel) },
                false,
                28.0,
                15.0,
            ),
        ]
        .align_y(Alignment::Center)
        .width(Fill)
        .padding(Padding { top: 0.0, bottom: 0.0, left: 16.0, right: 10.0 }),
    )
    .width(Fill)
    .height(Length::Fixed(48.0))
    .align_y(alignment::Vertical::Center);

    // ---- 已选缩略图 ----
    let mut thumbs: Vec<El<'a>> = Vec::new();
    for tid in &save.picked {
        let Some(done) = app
            .active_session()
            .and_then(|s| s.tile(*tid))
            .and_then(|t| t.done())
        else {
            continue;
        };
        let asset = done.asset;
        let seed = done.seed;
        let tid_val = *tid;

        let img: El<'a> = container(art(asset, Length::Fixed(60.0), Length::Fixed(60.0), ContentFit::Cover))
            .width(Length::Fixed(60.0))
            .height(Length::Fixed(60.0))
            .style(style::fill(pal.bg_sunken))
            .clip(true)
            .into();

        let remove_btn: El<'a> = {
            let b = button(
                container(icons::icon("x", 10.0, on_media::TEXT))
                    .width(Length::Fixed(17.0))
                    .height(Length::Fixed(17.0))
                    .center_x(Length::Fixed(17.0))
                    .center_y(Length::Fixed(17.0)),
            )
            .padding(0)
            .style(move |_, status| {
                use button::Status::*;
                let bg = match status {
                    Hovered | Pressed => Some(style::solid(on_media::DANGER_BG)),
                    _ => Some(style::solid(on_media::SCRIM_BADGE)),
                };
                button::Style {
                    background: bg,
                    text_color: on_media::TEXT,
                    border: style::bd(on_media::WHITE_42, 1.0, radius::FULL),
                    shadow: Shadow::default(),
                    snap: true,
                }
            });
            let b = if saving { b } else { b.on_press(Message::SaveRemove(tid_val)) };
            let top_right: El<'a> = container(b)
                .width(Fill)
                .height(Fill)
                .padding(3)
                .align_x(alignment::Horizontal::Right)
                .align_y(alignment::Vertical::Top)
                .into();
            top_right
        };

        let item = Stack::with_children(vec![img, remove_btn])
            .width(Length::Fixed(62.0))
            .height(Length::Fixed(62.0));
        let framed = container(item)
            .width(Length::Fixed(64.0))
            .height(Length::Fixed(64.0))
            .style(move |_| container::Style {
                background: Some(style::solid(pal.bg_sunken)),
                border: style::bd(pal.border_default, 1.0, radius::SM),
                ..container::Style::default()
            })
            .clip(true);
        let cell = Column::new()
            .width(Length::Fixed(64.0))
            .spacing(3)
            .align_x(Alignment::Center)
            .push(framed)
            .push(
                t_mono(format!("{}", fmt_thousands(seed)), 12.0, Weight::Normal, pal.text_muted)
                    .line_height(1.25),
            );
        thumbs.push(cell.into());
    }

    let thumbs_block: El<'a> = if thumbs.is_empty() {
        container(
            t(
                "已选列表为空。请取消本次保存，回到画布重新选择要保存的图片。",
                12.5,
                Weight::Normal,
                pal.text_muted,
            )
            .line_height(1.45),
        )
        .width(Fill)
        .padding(Padding { top: 10.0, bottom: 10.0, left: 10.0, right: 10.0 })
        .style(move |_| container::Style {
            background: Some(style::solid(pal.bg_sunken)),
            border: style::bd(pal.border_default, 1.0, radius::SM),
            ..container::Style::default()
        })
        .into()
    } else {
        scrollable(
            Row::with_children(thumbs)
                .spacing(8)
                .align_y(Alignment::Start)
                .padding(Padding::new(2.0)),
        )
        .direction(style::hbar())
        .style(move |_, st| style::scroll_style(pal, st))
        .width(Fill)
        .height(Length::Fixed(90.0))
        .into()
    };

    // ---- 目标角色 / 分组 ----
    let current_char = save
        .char_id
        .and_then(|c| app.character(c))
        .or_else(|| app.characters.first());

    let mut char_rows: Vec<El<'a>> = Vec::new();
    for c in &app.characters {
        let active = save.char_id == Some(c.id) || (save.char_id.is_none() && current_char.map(|x| x.id) == Some(c.id));
        let focused = is_focus(app, &FocusKey::SaveChar(c.id));
        let thumb = c
            .groups
            .first()
            .and_then(|g| g.images.first())
            .map(|i| i.key)
            .unwrap_or("studio-1");
        let content = row![
            container(art(thumb, Length::Fixed(22.0), Length::Fixed(22.0), ContentFit::Cover))
                .width(Length::Fixed(22.0))
                .height(Length::Fixed(22.0))
                .style(style::fill(pal.bg_active))
                .clip(true),
            hgap(7),
            container(
                t(&c.name, 12.5, if active { Weight::Medium } else { Weight::Normal }, if active { pal.text_primary } else { pal.text_secondary })
                    .line_height(1.3)
                    .wrapping(iced::widget::text::Wrapping::None),
            )
            .width(Fill),
            icon_or_space("check", 13.0, pal.accent, active),
        ]
        .align_y(Alignment::Center)
        .width(Fill);
        let cid = c.id;
        let btn = button(content)
            .on_press(Message::SaveChar(cid))
            .width(Fill)
            .height(Length::Fixed(34.0))
            .padding(Padding { top: 0.0, bottom: 0.0, left: 6.0, right: 6.0 })
            .style(move |_, status| {
                use button::Status::*;
                let bg = match status {
                    Hovered => Some(style::solid(if active { mix(pal.selection_fill, pal.accent, 0.08) } else { pal.bg_hover })),
                    Pressed => Some(style::solid(pal.bg_active)),
                    _ => {
                        if active {
                            Some(style::solid(pal.selection_fill))
                        } else {
                            None
                        }
                    }
                };
                button::Style {
                    background: bg,
                    text_color: pal.text_primary,
                    border: Border {
                        color: if focused {
                            pal.focus_ring
                        } else if active {
                            pal.accent_border
                        } else {
                            Color::TRANSPARENT
                        },
                        width: if focused { 2.0 } else { 1.0 },
                        radius: radius::XS.into(),
                    },
                    shadow: Shadow::default(),
                    snap: true,
                }
            });
        let b: El<'a> = if saving { btn.into() } else { btn.on_press(Message::SaveChar(cid)).into() };
        char_rows.push(b);
    }
    let char_list = container(
        scrollable(
            Column::with_children(char_rows)
                .width(Fill)
                .spacing(1)
                .padding(Padding::new(3.0)),
        )
        .direction(style::vbar())
        .style(move |_, st| style::scroll_style(pal, st))
        .width(Fill)
        .height(Length::Fixed(140.0)),
    )
    .width(Fill)
    .style(move |_| container::Style {
        background: Some(style::solid(pal.bg_sunken)),
        border: style::bd(pal.border_default, 1.0, radius::SM),
        ..container::Style::default()
    });

    let mut group_rows: Vec<El<'a>> = Vec::new();
    if let Some(c) = current_char {
        for g in &c.groups {
            let active = save.group_id == Some(g.id) || (save.group_id.is_none() && c.groups.first().map(|x| x.id) == Some(g.id));
            let focused = is_focus(app, &FocusKey::SaveGroup(g.id));
            let content = row![
                icons::icon("folder", 14.0, if active { pal.accent } else { pal.text_muted }),
                hgap(7),
                container(
                    t(&g.name, 12.5, if active { Weight::Medium } else { Weight::Normal }, if active { pal.text_primary } else { pal.text_secondary })
                        .line_height(1.3)
                        .wrapping(iced::widget::text::Wrapping::None),
                )
                .width(Fill),
                t_mono(format!("{} 张", g.images.len()), 12.0, Weight::Normal, pal.text_muted).line_height(1.3),
                hgap(6),
                icon_or_space("check", 13.0, pal.accent, active),
            ]
            .align_y(Alignment::Center)
            .width(Fill);
            let gid = g.id;
            let mut btn = button(content)
                .width(Fill)
                .height(Length::Fixed(34.0))
                .padding(Padding { top: 0.0, bottom: 0.0, left: 6.0, right: 6.0 })
                .style(move |_, status| {
                    use button::Status::*;
                    let bg = match status {
                        Hovered => Some(style::solid(if active { mix(pal.selection_fill, pal.accent, 0.08) } else { pal.bg_hover })),
                        Pressed => Some(style::solid(pal.bg_active)),
                        _ => {
                            if active {
                                Some(style::solid(pal.selection_fill))
                            } else {
                                None
                            }
                        }
                    };
                    button::Style {
                        background: bg,
                        text_color: pal.text_primary,
                        border: Border {
                            color: if focused {
                                pal.focus_ring
                            } else if active {
                                pal.accent_border
                            } else {
                                Color::TRANSPARENT
                            },
                            width: if focused { 2.0 } else { 1.0 },
                            radius: radius::XS.into(),
                        },
                        shadow: Shadow::default(),
                        snap: true,
                    }
                });
            if !saving {
                btn = btn.on_press(Message::SaveGroup(gid));
            }
            group_rows.push(btn.into());
        }
    }
    let group_list = container(
        scrollable(
            Column::with_children(group_rows)
                .width(Fill)
                .spacing(1)
                .padding(Padding::new(3.0)),
        )
        .direction(style::vbar())
        .style(move |_, st| style::scroll_style(pal, st))
        .width(Fill)
        .height(Length::Fixed(140.0)),
    )
    .width(Fill)
    .style(move |_| container::Style {
        background: Some(style::solid(pal.bg_sunken)),
        border: style::bd(pal.border_default, 1.0, radius::SM),
        ..container::Style::default()
    });

    let sec_label = |text: &'a str, right: Option<El<'a>>| -> El<'a> {
        let mut r = Row::new()
            .spacing(6)
            .align_y(Alignment::Center)
            .push(t(text, 12.0, Weight::Medium, pal.text_secondary).line_height(1.3));
        if let Some(el) = right {
            r = r.push(hspring()).push(el);
        }
        r.width(Fill).into()
    };

    let dest_text = match current_char {
        Some(c) => format!("{} / {}", c.name, app.group_name(Some(c.id), save.group_id)),
        None => "未分组".into(),
    };

    // ---- 错误条 ----
    let error_bar: Option<El<'a>> = save.error.as_ref().map(|err| {
        container(
            row![
                icons::icon("alert-triangle", 14.0, pal.danger),
                hgap(7),
                container(
                    t(err.as_str(), 12.0, Weight::Normal, pal.text_primary).line_height(1.45),
                )
                .width(Fill),
                w_button(
                    pal,
                    Btn::Secondary,
                    "重试",
                    if saving { None } else { Some(Message::SaveConfirm) },
                    false,
                    26.0,
                    9.0,
                    12.0,
                    false,
                ),
            ]
            .align_y(Alignment::Center)
            .width(Fill),
        )
        .width(Fill)
        .padding(Padding { top: 7.0, bottom: 7.0, left: 9.0, right: 8.0 })
        .style(move |_| container::Style {
            background: Some(style::solid(pal.danger_subtle)),
            border: style::bd(mix(pal.danger_subtle, pal.danger, 0.55), 1.0, radius::SM),
            ..container::Style::default()
        })
        .into()
    });

    // ---- 主体 ----
    let mut body = Column::new().width(Fill).spacing(12).padding(Padding {
        top: 12.0,
        bottom: 12.0,
        left: 16.0,
        right: 16.0,
    });
    body = body.push(sec_label(
        "已选图片",
        Some(
            t_mono(format!("{} 张", picked_n), 12.0, Weight::Normal, pal.text_muted)
                .line_height(1.3)
                .into(),
        ),
    ));
    body = body.push(thumbs_block);
    body = body.push(
        container(
            row![
                icons::icon("folder-open", 13.0, pal.text_muted),
                hgap(6),
                t("目标位置", 12.0, Weight::Normal, pal.text_disabled).line_height(1.3),
                hgap(2),
                container(
                    t(dest_text.clone(), 12.0, Weight::Medium, pal.text_primary)
                        .line_height(1.3)
                        .wrapping(iced::widget::text::Wrapping::None),
                )
                .width(Fill),
            ]
            .align_y(Alignment::Center)
            .width(Fill),
        )
        .width(Fill),
    );
    body = body.push(
        Row::new()
            .spacing(10)
            .align_y(Alignment::Start)
            .push(
                Column::new()
                    .width(Fill)
                    .spacing(5)
                    .push(sec_label("目标角色", None))
                    .push(char_list),
            )
            .push(
                Column::new()
                    .width(Fill)
                    .spacing(5)
                    .push(sec_label(
                        "保存分组",
                        Some(
                            t("仅影响保存位置", 12.0, Weight::Normal, pal.text_disabled)
                                .line_height(1.3)
                                .into(),
                        ),
                    ))
                    .push(group_list),
            ),
    );
    if let Some(bar) = error_bar {
        body = body.push(bar);
    }

    let body_scroll = scrollable(body)
        .direction(style::vbar())
        .style(move |_, st| style::scroll_style(pal, st))
        .width(Fill)
        .height(Length::Shrink);

    // ---- 底部操作条 ----
    let can_confirm = !saving && picked_n > 0 && current_char.is_some();
    let primary_label: String = if saving {
        "保存中…".into()
    } else if picked_n == 0 {
        "保存所选".into()
    } else {
        format!("保存所选（{picked_n} 张）")
    };
    let left_hint: El<'a> = if saving {
        row![
            icons::icon("refresh-cw", 13.0, pal.accent),
            hgap(6),
            t("正在写入素材库，请稍候…", 12.0, Weight::Normal, pal.text_secondary).line_height(1.35),
        ]
        .align_y(Alignment::Center)
        .into()
    } else {
        t("保存后会立即出现在图片素材中，瓦片将标记「已入库」。", 12.0, Weight::Normal, pal.text_muted)
            .line_height(1.4)
            .into()
    };

    let footer = container(
        row![
            container(left_hint).width(Fill),
            hgap(10),
            w_button(
                pal,
                Btn::Secondary,
                "取消",
                if saving { None } else { Some(Message::SaveCancel) },
                is_focus(app, &FocusKey::SaveCancel) && !saving,
                34.0,
                14.0,
                12.5,
                false,
            ),
            hgap(8),
            w_button_icon(
                pal,
                Btn::Primary,
                if saving { "refresh-cw" } else { "archive" },
                primary_label,
                if can_confirm { Some(Message::SaveConfirm) } else { None },
                is_focus(app, &FocusKey::SaveConfirm) && can_confirm,
                34.0,
                14.0,
                12.5,
                false,
            ),
        ]
        .align_y(Alignment::Center)
        .width(Fill)
        .padding(Padding { top: 0.0, bottom: 0.0, left: 16.0, right: 14.0 }),
    )
    .width(Fill)
    .height(Length::Fixed(54.0))
    .align_y(alignment::Vertical::Center)
    .style(style::fill(pal.bg_surface));

    let panel = container(
        Column::new()
            .width(Fill)
            .push(header)
            .push(hrule(pal))
            .push(body_scroll)
            .push(hrule(pal))
            .push(footer),
    )
    .width(Length::Fixed(panel_w))
    .max_height((win_h - 64.0).max(300.0))
    .style(style::dialog(pal, radius::LG))
    .clip(true);

    let close_msg = if saving { Message::Noop } else { Message::SaveCancel };
    scrim_center(pal, panel.into(), close_msg)
}

// __PART5__

// ---------------------------------------------------------------------------
// H3-Maker 对齐：新建 / 更换封面项目对话框
// ---------------------------------------------------------------------------

fn modal_field_label<'a>(pal: Palette, label: &'a str, required: bool) -> El<'a> {
    row![
        t(label, 12.0, Weight::Medium, pal.text_secondary).line_height(1.3),
        if required {
            t(" *", 12.0, Weight::Medium, pal.danger).line_height(1.3)
        } else {
            t("", 12.0, Weight::Normal, pal.text_muted).line_height(1.3)
        }
    ]
    .align_y(Alignment::Center)
    .into()
}

pub fn project_dialog<'a>(app: &'a App) -> El<'a> {
    let pal = app.pal;
    let Some(d) = app.project_dialog.as_ref() else {
        return Space::new().width(Fill).height(Fill).into();
    };
    let creating = d.mode == ProjectDialogMode::Create;
    let title = if creating {
        "新建项目".to_string()
    } else {
        format!("更换封面 · {}", d.name)
    };
    let subtitle = if creating {
        "项目用于组织视频制作任务；封面必填。".to_string()
    } else {
        "选择新的项目封面图片。".to_string()
    };

    let header = container(
        row![
            icons::icon("folder-open", 17.0, pal.accent),
            hgap(8),
            Column::new()
                .width(Fill)
                .spacing(2)
                .push(t(title, 14.0, Weight::Semibold, pal.text_primary).line_height(1.3))
                .push(t(subtitle, 12.0, Weight::Normal, pal.text_muted).line_height(1.35)),
            w_icon_button(
                pal,
                Btn::Ghost,
                "x",
                Some("取消 (Esc)"),
                Some(Message::ProjectDialogCancel),
                false,
                28.0,
                15.0,
            ),
        ]
        .align_y(Alignment::Center)
        .width(Fill)
        .padding(Padding { top: 0.0, bottom: 0.0, left: 16.0, right: 10.0 }),
    )
    .width(Fill)
    .height(Length::Fixed(56.0))
    .align_y(alignment::Vertical::Center);

    let mut body = Column::new().width(Fill).spacing(12);
    if creating {
        let name_input = text_input("例如：夏日单曲", &d.name)
            .id(app.id_project_name.clone())
            .on_input(Message::ProjectDialogName)
            .on_submit(Message::ProjectDialogConfirm)
            .padding(Padding { top: 8.0, bottom: 8.0, left: 10.0, right: 10.0 })
            .size(13.5)
            .font(cjk(Weight::Normal))
            .style(move |_, st| style::input(pal, st));
        let desc_input = text_input("整体风格、受众、发布计划…", &d.description)
            .on_input(Message::ProjectDialogDesc)
            .on_submit(Message::ProjectDialogConfirm)
            .padding(Padding { top: 8.0, bottom: 8.0, left: 10.0, right: 10.0 })
            .size(13.5)
            .font(cjk(Weight::Normal))
            .style(move |_, st| style::input(pal, st));
        body = body
            .push(Column::new().width(Fill).spacing(6).push(modal_field_label(pal, "名称", true)).push(name_input))
            .push(Column::new().width(Fill).spacing(6).push(modal_field_label(pal, "描述", false)).push(desc_input));
    }

    // 封面选择：从内置 Mock 素材中选择（必填）
    let covers: Vec<El<'a>> = {
        let all = crate::assets::all();
        let mut rows: Vec<El<'a>> = Vec::new();
        for chunk in all.chunks(4) {
            let mut r = Row::new().width(Fill).spacing(8).align_y(Alignment::Start);
            for a in chunk {
                let key = a.key;
                let selected = d.cover_key == Some(key);
                let btn = button(
                    container(art(key, Fill, Length::Fixed(74.0), ContentFit::Cover))
                        .width(Fill)
                        .height(Length::Fixed(74.0))
                        .clip(true),
                )
                .on_press(Message::ProjectDialogCover(key))
                .width(Fill)
                .height(Length::Fixed(74.0))
                .padding(0)
                .style(move |_, status| {
                    use button::Status::*;
                    let hovered = matches!(status, Hovered | Pressed);
                    button::Style {
                        background: Some(style::solid(pal.bg_sunken)),
                        text_color: pal.text_primary,
                        border: style::bd(
                            if selected {
                                pal.accent
                            } else if hovered {
                                pal.border_strong
                            } else {
                                pal.border_default
                            },
                            if selected { 2.0 } else { 1.0 },
                            radius::SM,
                        ),
                        shadow: Shadow::default(),
                        snap: true,
                    }
                });
                r = r.push(btn);
            }
            for _ in chunk.len()..4 {
                r = r.push(Space::new().width(Length::FillPortion(1)));
            }
            rows.push(r.into());
        }
        rows
    };
    let cover_grid = scrollable(
        container(Column::with_children(covers).width(Fill).spacing(8))
            .width(Fill)
            .padding(Padding { top: 0.0, bottom: 0.0, left: 0.0, right: 6.0 }),
    )
    .direction(style::vbar())
    .style(move |_, st| style::scroll_style(pal, st))
    .width(Fill)
    .height(Length::Fixed(210.0));
    body = body.push(
        Column::new()
            .width(Fill)
            .spacing(6)
            .push(modal_field_label(pal, if creating { "封面" } else { "封面图片" }, true))
            .push(cover_grid),
    );
    if let Some(err) = d.error.as_ref() {
        body = body.push(
            row![
                icons::icon("alert-triangle", 13.0, pal.danger),
                hgap(6),
                t(err.clone(), 12.0, Weight::Medium, pal.danger).line_height(1.35),
            ]
            .align_y(Alignment::Center),
        );
    }

    let footer = container(
        row![
            t("Enter 确认 · Esc 取消", 12.0, Weight::Normal, pal.text_muted).line_height(1.3),
            hspring(),
            w_button(
                pal,
                Btn::Secondary,
                "取消",
                Some(Message::ProjectDialogCancel),
                false,
                34.0,
                14.0,
                12.5,
                false,
            ),
            hgap(8),
            w_button(
                pal,
                Btn::Primary,
                if creating { "创建项目" } else { "保存封面" },
                Some(Message::ProjectDialogConfirm),
                false,
                34.0,
                16.0,
                12.5,
                false,
            ),
        ]
        .align_y(Alignment::Center)
        .width(Fill)
        .padding(Padding { top: 0.0, bottom: 0.0, left: 16.0, right: 12.0 }),
    )
    .width(Fill)
    .height(Length::Fixed(54.0))
    .align_y(alignment::Vertical::Center);

    let panel = container(
        Column::new()
            .width(Fill)
            .push(header)
            .push(hrule(pal))
            .push(
                container(body)
                    .width(Fill)
                    .padding(Padding { top: 14.0, bottom: 14.0, left: 16.0, right: 16.0 }),
            )
            .push(hrule(pal))
            .push(footer),
    )
    .width(Length::Fixed(560.0))
    .style(style::dialog(pal, radius::LG))
    .clip(true);
    scrim_center(pal, panel.into(), Message::ProjectDialogCancel)
}

// ---------------------------------------------------------------------------
// H3-Maker 对齐：新建角色对话框（名称 + 描述）
// ---------------------------------------------------------------------------

pub fn new_character_dialog<'a>(app: &'a App) -> El<'a> {
    let pal = app.pal;
    let Some(d) = app.new_character.as_ref() else {
        return Space::new().width(Fill).height(Fill).into();
    };
    let header = container(
        row![
            icons::icon("users", 17.0, pal.accent),
            hgap(8),
            Column::new()
                .width(Fill)
                .spacing(2)
                .push(t("新建角色", 14.0, Weight::Semibold, pal.text_primary).line_height(1.3))
                .push(t("描述外形与风格，有助于生成一致的参考图。", 12.0, Weight::Normal, pal.text_muted).line_height(1.35)),
            w_icon_button(
                pal,
                Btn::Ghost,
                "x",
                Some("取消 (Esc)"),
                Some(Message::NewCharacterCancel),
                false,
                28.0,
                15.0,
            ),
        ]
        .align_y(Alignment::Center)
        .width(Fill)
        .padding(Padding { top: 0.0, bottom: 0.0, left: 16.0, right: 10.0 }),
    )
    .width(Fill)
    .height(Length::Fixed(56.0))
    .align_y(alignment::Vertical::Center);

    let name_input = text_input("角色名称", &d.name)
        .id(app.id_new_char.clone())
        .on_input(Message::NewCharacterName)
        .on_submit(Message::NewCharacterConfirm)
        .padding(Padding { top: 8.0, bottom: 8.0, left: 10.0, right: 10.0 })
        .size(13.5)
        .font(cjk(Weight::Normal))
        .style(move |_, st| style::input(pal, st));
    let desc_input = text_input("外形、风格、定位…", &d.description)
        .on_input(Message::NewCharacterDesc)
        .on_submit(Message::NewCharacterConfirm)
        .padding(Padding { top: 8.0, bottom: 8.0, left: 10.0, right: 10.0 })
        .size(13.5)
        .font(cjk(Weight::Normal))
        .style(move |_, st| style::input(pal, st));

    let mut body = Column::new()
        .width(Fill)
        .spacing(12)
        .push(Column::new().width(Fill).spacing(6).push(modal_field_label(pal, "名称", true)).push(name_input))
        .push(Column::new().width(Fill).spacing(6).push(modal_field_label(pal, "描述", false)).push(desc_input));
    if let Some(err) = d.error.as_ref() {
        body = body.push(
            row![
                icons::icon("alert-triangle", 13.0, pal.danger),
                hgap(6),
                t(err.clone(), 12.0, Weight::Medium, pal.danger).line_height(1.35),
            ]
            .align_y(Alignment::Center),
        );
    }

    let footer = container(
        row![
            t("Enter 确认 · Esc 取消", 12.0, Weight::Normal, pal.text_muted).line_height(1.3),
            hspring(),
            w_button(pal, Btn::Secondary, "取消", Some(Message::NewCharacterCancel), false, 34.0, 14.0, 12.5, false),
            hgap(8),
            w_button(pal, Btn::Primary, "创建角色", Some(Message::NewCharacterConfirm), false, 34.0, 16.0, 12.5, false),
        ]
        .align_y(Alignment::Center)
        .width(Fill)
        .padding(Padding { top: 0.0, bottom: 0.0, left: 16.0, right: 12.0 }),
    )
    .width(Fill)
    .height(Length::Fixed(54.0))
    .align_y(alignment::Vertical::Center);

    let panel = container(
        Column::new()
            .width(Fill)
            .push(header)
            .push(hrule(pal))
            .push(container(body).width(Fill).padding(Padding { top: 14.0, bottom: 14.0, left: 16.0, right: 16.0 }))
            .push(hrule(pal))
            .push(footer),
    )
    .width(Length::Fixed(460.0))
    .style(style::dialog(pal, radius::LG))
    .clip(true);
    scrim_center(pal, panel.into(), Message::NewCharacterCancel)
}

// ---------------------------------------------------------------------------
// H3-Maker 对齐：移动参考图到分组
// ---------------------------------------------------------------------------

pub fn move_image_dialog<'a>(app: &'a App) -> El<'a> {
    let pal = app.pal;
    let Some(m) = app.move_image.as_ref() else {
        return Space::new().width(Fill).height(Fill).into();
    };
    let Some(c) = app.character(m.character_id) else {
        return Space::new().width(Fill).height(Fill).into();
    };
    let current_gid = c
        .groups
        .iter()
        .find(|g| g.images.iter().any(|i| i.id == m.image_id))
        .map(|g| g.id)
        .unwrap_or(0);

    let header = container(
        Column::new()
            .width(Fill)
            .spacing(2)
            .push(t("移动参考图到分组", 14.0, Weight::Semibold, pal.text_primary).line_height(1.3))
            .push(t("选择目标分组；「未分组」表示不属于任何分组。", 12.0, Weight::Normal, pal.text_muted).line_height(1.35)),
    )
    .width(Fill)
    .padding(Padding { top: 14.0, bottom: 10.0, left: 16.0, right: 16.0 });

    let mut choices: Vec<El<'a>> = Vec::new();
    let mut gids: Vec<(u64, String)> = vec![(0, "未分组".to_string())];
    for g in &c.groups {
        if g.id != 0 {
            gids.push((g.id, g.name.clone()));
        }
    }
    for (gid, name) in gids {
        let target = m.target_group_id == gid;
        let is_current = current_gid == gid;
        let content = row![
            icons::icon(if gid == 0 { "image-plus" } else { "folder" }, 15.0, if target { pal.accent } else { pal.text_muted }),
            hgap(8),
            container(t(name, 13.0, if target { Weight::Medium } else { Weight::Normal }, pal.text_primary).line_height(1.3)).width(Fill),
            {
                let tag: El<'a> = if is_current {
                    t("当前", 12.0, Weight::Normal, pal.text_muted).line_height(1.3).into()
                } else {
                    Space::new().width(0).height(0).into()
                };
                tag
            },
            hgap(6),
            icon_or_space("check", 14.0, pal.accent, target),
        ]
        .align_y(Alignment::Center)
        .width(Fill);
        let b = button(content)
            .on_press(Message::ImageMoveTarget(gid))
            .width(Fill)
            .height(Length::Fixed(38.0))
            .padding(Padding { top: 0.0, bottom: 0.0, left: 10.0, right: 10.0 })
            .style(move |_, status| {
                use button::Status::*;
                let bg = match status {
                    Hovered => Some(style::solid(if target { mix(pal.accent_subtle, pal.accent, 0.08) } else { pal.bg_hover })),
                    Pressed => Some(style::solid(pal.bg_active)),
                    _ => {
                        if target {
                            Some(style::solid(pal.accent_subtle))
                        } else {
                            Some(style::solid(pal.bg_sunken))
                        }
                    }
                };
                button::Style {
                    background: bg,
                    text_color: pal.text_primary,
                    border: style::bd(if target { pal.accent } else { pal.border_default }, if target { 2.0 } else { 1.0 }, radius::SM),
                    shadow: Shadow::default(),
                    snap: true,
                }
            });
        choices.push(b.into());
    }
    let body: El<'a> = container(Column::with_children(choices).width(Fill).spacing(6))
        .width(Fill)
        .padding(Padding { top: 0.0, bottom: 12.0, left: 16.0, right: 16.0 })
        .into();

    let can_move = m.target_group_id != current_gid;
    let footer = container(
        row![
            t("Enter 移动 · Esc 取消", 12.0, Weight::Normal, pal.text_muted).line_height(1.3),
            hspring(),
            w_button(pal, Btn::Secondary, "取消", Some(Message::ImageMoveCancel), false, 34.0, 14.0, 12.5, false),
            hgap(8),
            w_button(
                pal,
                Btn::Primary,
                "移动",
                if can_move { Some(Message::ImageMoveConfirm) } else { None },
                false,
                34.0,
                18.0,
                12.5,
                false,
            ),
        ]
        .align_y(Alignment::Center)
        .width(Fill)
        .padding(Padding { top: 0.0, bottom: 0.0, left: 16.0, right: 12.0 }),
    )
    .width(Fill)
    .height(Length::Fixed(54.0))
    .align_y(alignment::Vertical::Center);

    let panel = container(
        Column::new()
            .width(Fill)
            .push(header)
            .push(hrule(pal))
            .push(body)
            .push(hrule(pal))
            .push(footer),
    )
    .width(Length::Fixed(420.0))
    .style(style::dialog(pal, radius::LG))
    .clip(true);
    scrim_center(pal, panel.into(), Message::ImageMoveCancel)
}

// ---------------------------------------------------------------------------
// H3-Maker 对齐：参考图 / 生成结果大图预览
// ---------------------------------------------------------------------------

pub fn image_preview_dialog<'a>(app: &'a App) -> El<'a> {
    let pal = app.pal;
    let Some(pv) = app.image_preview.as_ref() else {
        return Space::new().width(Fill).height(Fill).into();
    };
    let win_w = app.window_size.width;
    let win_h = app.window_size.height;
    let panel_w = (win_w - 80.0).clamp(360.0, 820.0);
    let panel_h = (win_h - 96.0).clamp(300.0, 640.0);
    let header = container(
        row![
            icons::icon("image", 17.0, pal.accent),
            hgap(8),
            t(pv.title.clone(), 14.0, Weight::Semibold, pal.text_primary).line_height(1.3),
            hgap(8),
            container(t(pv.subtitle.clone(), 12.0, Weight::Normal, pal.text_muted).line_height(1.3)).width(Fill),
            w_icon_button(
                pal,
                Btn::Ghost,
                "x",
                Some("关闭 (Esc)"),
                Some(Message::ImagePreviewClose),
                false,
                28.0,
                15.0,
            ),
        ]
        .align_y(Alignment::Center)
        .width(Fill)
        .padding(Padding { top: 0.0, bottom: 0.0, left: 16.0, right: 10.0 }),
    )
    .width(Fill)
    .height(Length::Fixed(48.0))
    .align_y(alignment::Vertical::Center);

    let img: El<'a> = match &pv.file {
        Some(handle) => iced::widget::svg::Svg::new(handle.clone())
            .width(Fill)
            .height(Fill)
            .content_fit(ContentFit::Contain)
            .into(),
        None => art(pv.key, Fill, Fill, ContentFit::Contain),
    };
    let stage = container(container(img).width(Fill).height(Fill).padding(20))
        .width(Fill)
        .height(Fill)
        .style(style::fill(pal.bg_sunken));

    let panel = container(
        Column::new()
            .width(Fill)
            .height(Fill)
            .push(header)
            .push(hrule(pal))
            .push(stage)
            .push(hrule(pal))
            .push(
                container(t("Esc 或点击空白处关闭", 12.0, Weight::Normal, pal.text_muted).line_height(1.3))
                    .width(Fill)
                    .padding(Padding { top: 8.0, bottom: 8.0, left: 16.0, right: 16.0 }),
            ),
    )
    .width(Length::Fixed(panel_w))
    .height(Length::Fixed(panel_h))
    .style(style::dialog(pal, radius::LG))
    .clip(true);
    scrim_center(pal, panel.into(), Message::ImagePreviewClose)
}

// ---------------------------------------------------------------------------
// H3-Maker 对齐：角色详情 · AI 生成图片弹窗（MiniMax H3 Image）
// ---------------------------------------------------------------------------

pub fn image_gen_dialog<'a>(app: &'a App) -> El<'a> {
    let pal = app.pal;
    let Some(st) = app.image_gen.as_ref() else {
        return Space::new().width(Fill).height(Fill).into();
    };
    let Some(character) = app.character(st.character_id) else {
        return Space::new().width(Fill).height(Fill).into();
    };
    let busy = st.generating || st.saving;
    let win_w = app.window_size.width;
    let win_h = app.window_size.height;
    let panel_w = (win_w - 40.0).clamp(360.0, 720.0);
    let body_h = (win_h - 64.0 - 70.0).clamp(320.0, 690.0);

    // ---- 头部 ----
    let mode_badge: El<'a> = if st.refs.is_empty() {
        w_badge(pal, "文生图", pal.text_secondary, pal.bg_sunken, None)
    } else {
        w_badge(
            pal,
            format!("图生图 / 编辑 · {}/{} 张参考图", st.refs.len(), MAX_REFS),
            pal.accent,
            pal.accent_subtle,
            Some("images"),
        )
    };
    let header = container(
        row![
            icons::icon("sparkles", 17.0, pal.accent),
            hgap(8),
            t("AI 生成图片（MiniMax H3 Image）", 14.0, Weight::Semibold, pal.text_primary).line_height(1.3),
            hgap(6),
            mode_badge,
            hspring(),
            w_icon_button(
                pal,
                Btn::Ghost,
                "x",
                Some("关闭 (Esc)"),
                if busy { None } else { Some(Message::ImageGenClose) },
                false,
                28.0,
                15.0,
            ),
        ]
        .align_y(Alignment::Center)
        .width(Fill)
        .padding(Padding { top: 0.0, bottom: 0.0, left: 16.0, right: 10.0 }),
    )
    .width(Fill)
    .height(Length::Fixed(58.0))
    .align_y(alignment::Vertical::Center);

    // ---- 参考图区域 ----
    let can_add = st.refs.len() < MAX_REFS;
    let mut slot_row = Row::new().spacing(12).align_y(Alignment::Start);
    for idx in 0..MAX_REFS {
        if let Some(r) = st.refs.get(idx) {
            let thumb: El<'a> = container(ref_art(r, Length::Fixed(76.0), Length::Fixed(76.0), ContentFit::Cover))
                .width(Length::Fixed(76.0))
                .height(Length::Fixed(76.0))
                .clip(true)
                .style(move |_| container::Style {
                    background: Some(style::solid(pal.bg_sunken)),
                    border: style::bd(pal.border_default, 1.0, radius::SM),
                    ..container::Style::default()
                })
                .into();
            let remove = button(
                container(icons::icon("x", 10.0, on_media::TEXT))
                    .width(Length::Fixed(18.0))
                    .height(Length::Fixed(18.0))
                    .center_x(Length::Fixed(18.0))
                    .center_y(Length::Fixed(18.0)),
            )
            .on_press(Message::GenRefRemove(idx))
            .padding(0)
            .style(|_, status| {
                use button::Status::*;
                let bg = match status {
                    Hovered | Pressed => Some(style::solid(on_media::DANGER_BG)),
                    _ => Some(style::solid(on_media::SCRIM_BADGE)),
                };
                button::Style {
                    background: bg,
                    text_color: on_media::TEXT,
                    border: style::bd(on_media::WHITE_42, 1.0, radius::FULL),
                    shadow: Shadow::default(),
                    snap: true,
                }
            });
            let overlay: El<'a> = container(row![hspring(), remove])
                .width(Fill)
                .height(Fill)
                .padding(2)
                .align_y(alignment::Vertical::Top)
                .into();
            let stacked = Stack::with_children([thumb, overlay])
                .width(Length::Fixed(76.0))
                .height(Length::Fixed(76.0));
            slot_row = slot_row.push(
                Column::new()
                    .spacing(4)
                    .align_x(Alignment::Center)
                    .push(stacked)
                    .push(t_mono(format!("<Picture {}>", idx + 1), 12.0, Weight::Normal, pal.text_muted).line_height(1.2)),
            );
        } else {
            let empty = button(
                Column::new()
                    .spacing(4)
                    .align_x(Alignment::Center)
                    .push(icons::icon("image-plus", 20.0, pal.text_muted))
                    .push(t("选择图片", 12.0, Weight::Normal, pal.text_muted).line_height(1.2)),
            )
            .on_press(Message::GenRefPickOpen)
            .width(Length::Fixed(76.0))
            .height(Length::Fixed(76.0))
            .padding(0)
            .style(move |_, status| {
                use button::Status::*;
                let hovered = matches!(status, Hovered | Pressed);
                button::Style {
                    background: Some(style::solid(if hovered { pal.bg_hover } else { pal.bg_sunken })),
                    text_color: pal.text_muted,
                    border: style::bd(if hovered { pal.accent } else { pal.border_control }, 1.0, radius::SM),
                    shadow: Shadow::default(),
                    snap: true,
                }
            });
            slot_row = slot_row.push(empty);
        }
    }
    let refs_box = container(
        Column::new()
            .width(Fill)
            .spacing(10)
            .push(
                Row::new()
                    .width(Fill)
                    .spacing(8)
                    .align_y(Alignment::Center)
                    .push(
                        Column::new()
                            .width(Fill)
                            .spacing(2)
                            .push(t("参考图（选填，最多 4 张）", 12.0, Weight::Medium, pal.text_primary).line_height(1.3))
                            .push(
                                t(
                                    "不选参考图走文生图；添加 1~4 张参考图自动切换为图生图/编辑，下方显示对应引用标签。",
                                    12.0,
                                    Weight::Normal,
                                    pal.text_muted,
                                )
                                .line_height(1.35),
                            ),
                    )
                    .push(w_button_icon(
                        pal,
                        Btn::Secondary,
                        "images",
                        "从图片库选择",
                        if can_add { Some(Message::GenRefPickOpen) } else { None },
                        false,
                        28.0,
                        9.0,
                        12.0,
                        false,
                    ))
                    .push(w_button_icon(
                        pal,
                        Btn::Secondary,
                        "upload",
                        "本地上传",
                        if can_add { Some(Message::GenUploadRef) } else { None },
                        false,
                        28.0,
                        9.0,
                        12.0,
                        false,
                    )),
            )
            .push(slot_row),
    )
    .width(Fill)
    .padding(Padding::new(12.0))
    .style(move |_| container::Style {
        background: Some(style::solid(pal.bg_sunken)),
        border: style::bd(pal.border_default, 1.0, radius::MD),
        ..container::Style::default()
    });

    // ---- 快捷场景（7 个，点击替换生图要求）----
    let mut scenes_block = Column::new()
        .width(Fill)
        .spacing(6)
        .push(t("快捷场景（点击填入生图要求）", 12.0, Weight::Normal, pal.text_muted).line_height(1.3));
    let scene_len = model::SCENES.len();
    let mut si = 0usize;
    while si < scene_len {
        let mut r = Row::new().width(Fill).spacing(6).align_y(Alignment::Center);
        for j in si..(si + 4).min(scene_len) {
            r = r.push(w_chip(
                pal,
                model::SCENES[j].label,
                false,
                Message::GenApplyScene(j),
                false,
            ));
        }
        scenes_block = scenes_block.push(r);
        si += 4;
    }

    // ---- 生图要求 ----
    let brief_chars = st.brief.text().chars().count();
    let brief_editor = text_editor(&st.brief)
        .id(app.id_brief.clone())
        .placeholder("简述你想生成的画面或编辑需求，例如：保留 <Picture 1> 的人物脸部特征，更换为白色长裙，在海边日落时拍摄…")
        .on_action(Message::GenBriefAction)
        .min_height(74.0)
        .max_height(140.0)
        .padding(Padding::new(10.0))
        .size(13.0)
        .line_height(1.5)
        .font(cjk(Weight::Normal))
        .style(move |_, status| style::editor(pal, status));
    let brief_block = Column::new()
        .width(Fill)
        .spacing(6)
        .push(
            Row::new()
                .width(Fill)
                .align_y(Alignment::Center)
                .push(t("生图要求", 12.0, Weight::Medium, pal.text_primary).line_height(1.3))
                .push(hspring())
                .push(
                    t_mono(
                        format!("{brief_chars} / {}", model::MAX_BRIEF_CHARS),
                        12.0,
                        Weight::Normal,
                        if brief_chars > model::MAX_BRIEF_CHARS.saturating_sub(100) {
                            pal.warning
                        } else {
                            pal.text_muted
                        },
                    )
                    .line_height(1.3),
                ),
        )
        .push(brief_editor);

    // ---- 提示词 + AI 生成 ----
    let expand_label = match &st.expand {
        GenExpand::Loading => "生成中…".to_string(),
        GenExpand::Failed(_) => "重试".to_string(),
        GenExpand::Idle => "AI 生成".to_string(),
    };
    let expand_msg = if !st.brief.text().trim().is_empty()
        && st.expand != GenExpand::Loading
        && !st.generating
    {
        Some(Message::GenExpandPrompt)
    } else {
        None
    };
    let prompt_editor = text_editor(&st.prompt)
        .id(app.id_prompt.clone())
        .placeholder("必填：可手动填写（使用 <Picture 1> ~ <Picture 4> 引用参考图），或填写上方生图要求后点击右上角「AI 生成」")
        .on_action(Message::GenPromptAction)
        .min_height(96.0)
        .max_height(190.0)
        .padding(Padding::new(10.0))
        .size(13.0)
        .line_height(1.5)
        .font(cjk(Weight::Normal))
        .style(move |_, status| style::editor(pal, status));
    let mut prompt_block = Column::new()
        .width(Fill)
        .spacing(6)
        .push(
            Row::new()
                .width(Fill)
                .align_y(Alignment::Center)
                .push(t("提示词", 12.0, Weight::Medium, pal.text_primary).line_height(1.3))
                .push(t(" *", 12.0, Weight::Medium, pal.danger).line_height(1.3))
                .push(hspring())
                .push(w_button_icon(
                    pal,
                    Btn::Secondary,
                    "wand",
                    expand_label,
                    expand_msg,
                    false,
                    28.0,
                    9.0,
                    12.0,
                    false,
                )),
        )
        .push(prompt_editor);
    if let GenExpand::Failed(err) = &st.expand {
        prompt_block = prompt_block.push(
            row![
                icons::icon("alert-triangle", 13.0, pal.danger),
                hgap(6),
                t(format!("扩写失败：{err}"), 12.0, Weight::Normal, pal.text_primary).line_height(1.35),
            ]
            .align_y(Alignment::Center),
        );
    }

    // ---- 画面尺寸 + 生成数量 ----
    let cur_size = model::size_option(st.size);
    let size_btn = button(
        row![
            container(icons::icon("image", 15.0, pal.text_muted)),
            hgap(8),
            t_mono(cur_size.dims_label(), 13.0, Weight::Medium, pal.text_primary).line_height(1.3),
            hgap(6),
            container(
                t(cur_size.sub_label(), 12.0, Weight::Normal, pal.text_muted)
                    .line_height(1.3)
                    .wrapping(iced::widget::text::Wrapping::None),
            )
            .width(Fill),
            icons::icon(if st.size_menu_open { "chevron-up" } else { "chevron-down" }, 14.0, pal.text_muted),
        ]
        .align_y(Alignment::Center)
        .width(Fill),
    )
    .on_press(Message::GenSizeMenuToggle)
    .width(Fill)
    .height(Length::Fixed(36.0))
    .padding(Padding { top: 0.0, bottom: 0.0, left: 10.0, right: 10.0 })
    .style(move |_, status| {
        use button::Status::*;
        let hovered = matches!(status, Hovered | Pressed);
        button::Style {
            background: Some(style::solid(pal.bg_sunken)),
            text_color: pal.text_primary,
            border: style::bd(if hovered { pal.border_strong } else { pal.border_control }, 1.0, radius::SM),
            shadow: Shadow::default(),
            snap: true,
        }
    });
    let mut size_col = Column::new()
        .width(Length::FillPortion(1))
        .spacing(6)
        .push(t("画面尺寸", 12.0, Weight::Normal, pal.text_muted).line_height(1.3))
        .push(size_btn);
    if st.size_menu_open {
        let mut menu_rows: Vec<El<'a>> = Vec::new();
        for (group_label, _hint) in model::SIZE_GROUP_ORDER {
            let is_first = menu_rows.is_empty();
            menu_rows.push(
                container(t(*group_label, 12.0, Weight::Medium, pal.text_muted).line_height(1.3))
                    .width(Fill)
                    .padding(Padding {
                        top: if is_first { 2.0 } else { 8.0 },
                        bottom: 2.0,
                        left: 2.0,
                        right: 2.0,
                    })
                    .into(),
            );
            for opt in model::SIZES.iter().filter(|s| s.group == *group_label) {
                let selected = opt.value == st.size;
                let content = row![
                    container(t_mono(opt.ratio, 12.0, Weight::Normal, pal.text_muted).line_height(1.3))
                        .width(Length::Fixed(42.0)),
                    container(
                        t(opt.dims_label(), 12.5, if selected { Weight::Medium } else { Weight::Normal }, pal.text_primary)
                            .line_height(1.3),
                    )
                    .width(Fill),
                    t(opt.tier, 12.0, Weight::Normal, if selected { pal.accent } else { pal.text_muted }).line_height(1.3),
                    hgap(6),
                    icon_or_space("check", 14.0, pal.accent, selected),
                ]
                .align_y(Alignment::Center)
                .width(Fill);
                let btn = button(content)
                    .on_press(Message::GenSizePick(opt.value))
                    .width(Fill)
                    .height(Length::Fixed(30.0))
                    .padding(Padding { top: 0.0, bottom: 0.0, left: 8.0, right: 8.0 })
                    .style(move |_, status| {
                        use button::Status::*;
                        let bg = match status {
                            Hovered => Some(style::solid(pal.bg_hover)),
                            Pressed => Some(style::solid(pal.bg_active)),
                            _ => {
                                if selected {
                                    Some(style::solid(pal.selection_fill))
                                } else {
                                    None
                                }
                            }
                        };
                        button::Style {
                            background: bg,
                            text_color: pal.text_primary,
                            border: style::bd(
                                if selected { pal.accent_border } else { Color::TRANSPARENT },
                                1.0,
                                radius::XS,
                            ),
                            shadow: Shadow::default(),
                            snap: true,
                        }
                    });
                menu_rows.push(btn.into());
            }
        }
        size_col = size_col.push(
            container(
                scrollable(Column::with_children(menu_rows).width(Fill))
                    .direction(style::vbar())
                    .style(move |_, st| style::scroll_style(pal, st))
                    .width(Fill)
                    .height(Length::Fixed(210.0)),
            )
            .width(Fill)
            .padding(Padding::new(6.0))
            .style(style::popover(pal, radius::MD)),
        );
    }

    let mut count_row = Row::new().width(Fill).spacing(6).align_y(Alignment::Center);
    for n in [1u8, 2u8, 4u8] {
        let selected = st.count == n;
        let btn = button(
            row![
                icon_or_space("check", 12.0, pal.accent, selected),
                t(format!("{n} 张"), 12.5, if selected { Weight::Medium } else { Weight::Normal }, if selected { pal.accent } else { pal.text_secondary }).line_height(1.3),
            ]
            .align_y(Alignment::Center),
        )
        .on_press(Message::GenCount(n))
        .width(Length::FillPortion(1))
        .height(Length::Fixed(36.0))
        .padding(0)
        .style(move |_, status| {
            use button::Status::*;
            let bg = match status {
                Hovered => Some(style::solid(if selected { mix(pal.accent_subtle, pal.accent, 0.08) } else { pal.bg_hover })),
                Pressed => Some(style::solid(pal.bg_active)),
                _ => {
                    if selected {
                        Some(style::solid(pal.accent_subtle))
                    } else {
                        Some(style::solid(pal.bg_sunken))
                    }
                }
            };
            button::Style {
                background: bg,
                text_color: pal.text_primary,
                border: style::bd(
                    if selected { pal.accent } else { pal.border_control },
                    if selected { 2.0 } else { 1.0 },
                    radius::SM,
                ),
                shadow: Shadow::default(),
                snap: true,
            }
        });
        count_row = count_row.push(btn);
    }
    let count_col = Column::new()
        .width(Length::FillPortion(1))
        .spacing(6)
        .push(t("生成数量", 12.0, Weight::Normal, pal.text_muted).line_height(1.3))
        .push(count_row);

    let size_count_row = Row::new()
        .width(Fill)
        .spacing(12)
        .align_y(Alignment::Start)
        .push(size_col)
        .push(count_col);

    // ---- 开始生成 ----
    let prompt_ready = !st.prompt.text().trim().is_empty();
    let gen_label = if st.generating {
        "正在生成图片…".to_string()
    } else if st.refs.is_empty() {
        "开始生成".to_string()
    } else {
        "开始编辑生成".to_string()
    };
    let gen_msg = if prompt_ready && !st.generating && !st.saving {
        Some(Message::GenGenerate)
    } else {
        None
    };
    let mut action_row = Row::new().width(Fill).align_y(Alignment::Center);
    if let Some(notice) = st.save_notice.as_ref() {
        action_row = action_row.push(
            row![
                icons::icon("check-circle", 13.0, pal.success),
                hgap(6),
                t(notice.clone(), 12.0, Weight::Medium, pal.success).line_height(1.3),
            ]
            .align_y(Alignment::Center),
        );
    }
    action_row = action_row
        .push(hspring())
        .push(w_button_icon(
            pal,
            Btn::Primary,
            if st.generating { "refresh-cw" } else { "sparkles" },
            gen_label,
            gen_msg,
            false,
            36.0,
            16.0,
            13.0,
            false,
        ));

    let mut body_col = Column::new()
        .width(Fill)
        .spacing(14)
        .push(refs_box)
        .push(scenes_block)
        .push(brief_block)
        .push(prompt_block)
        .push(size_count_row)
        .push(action_row);

    if st.generating {
        body_col = body_col.push(
            container(
                row![
                    icons::icon("refresh-cw", 14.0, pal.accent),
                    hgap(8),
                    t(format!("正在生成 {} 张图片…", st.count), 12.5, Weight::Medium, pal.text_primary).line_height(1.3),
                    hspring(),
                    t("后台模拟执行中", 12.0, Weight::Normal, pal.text_muted).line_height(1.3),
                ]
                .align_y(Alignment::Center)
                .width(Fill),
            )
            .width(Fill)
            .padding(Padding { top: 9.0, bottom: 9.0, left: 12.0, right: 12.0 })
            .style(move |_| container::Style {
                background: Some(style::solid(pal.info_subtle)),
                border: style::bd(pal.info, 1.0, radius::SM),
                ..container::Style::default()
            }),
        );
    }

    // ---- 生成结果预览 ----
    if !st.candidates.is_empty() {
        let total = st.candidates.len();
        let selected_n = st.candidates.iter().filter(|c| c.selected).count();
        let all_selected = selected_n == total && total > 0;
        let mut grid_rows: Vec<El<'a>> = Vec::new();
        for chunk in st.candidates.chunks(4) {
            let mut r = Row::new().width(Fill).spacing(10).align_y(Alignment::Start);
            for cand in chunk {
                let id = cand.id;
                let selected = cand.selected;
                let thumb = button(
                    container(art(cand.key, Fill, Length::Fixed(118.0), ContentFit::Cover))
                        .width(Fill)
                        .height(Length::Fixed(118.0))
                        .clip(true),
                )
                .on_press(Message::GenPreviewCandidate(id))
                .width(Fill)
                .height(Length::Fixed(118.0))
                .padding(0)
                .style(move |_, _| button::Style {
                    background: Some(style::solid(pal.bg_sunken)),
                    text_color: pal.text_primary,
                    border: style::bd(
                        if selected { pal.accent } else { pal.border_subtle },
                        if selected { 2.0 } else { 1.0 },
                        radius::SM,
                    ),
                    shadow: Shadow::default(),
                    snap: true,
                });
                let toggle = button(
                    container(if selected {
                        icons::icon("check", 12.0, pal.on_accent)
                    } else {
                        Space::new().width(12.0).height(12.0).into()
                    })
                    .width(Length::Fixed(20.0))
                    .height(Length::Fixed(20.0))
                    .center_x(Length::Fixed(20.0))
                    .center_y(Length::Fixed(20.0)),
                )
                .on_press(Message::GenToggleCandidate(id))
                .padding(0)
                .width(Length::Fixed(22.0))
                .height(Length::Fixed(22.0))
                .style(move |_, _| button::Style {
                    background: Some(style::solid(if selected { pal.accent } else { on_media::SCRIM })),
                    text_color: pal.on_accent,
                    border: style::bd(
                        if selected { pal.accent } else { on_media::WHITE_78 },
                        1.0,
                        radius::FULL,
                    ),
                    shadow: Shadow::default(),
                    snap: true,
                });
                let overlay: El<'a> = container(row![hspring(), toggle])
                    .width(Fill)
                    .height(Fill)
                    .padding(5)
                    .align_y(alignment::Vertical::Top)
                    .into();
                let stack = Stack::with_children([thumb.into(), overlay])
                    .width(Fill)
                    .height(Length::Fixed(118.0));
                r = r.push(container(stack).width(Length::FillPortion(1)));
            }
            for _ in chunk.len()..4 {
                r = r.push(Space::new().width(Length::FillPortion(1)));
            }
            grid_rows.push(r.into());
        }

        // 保存目标分组：未分组 + 角色分组
        let mut group_chips: Vec<El<'a>> = Vec::new();
        group_chips.push(w_chip(pal, "未分组", st.save_group_id == 0, Message::GenSaveGroup(0), false));
        for g in &character.groups {
            if g.id != 0 {
                group_chips.push(w_chip(
                    pal,
                    g.name.clone(),
                    st.save_group_id == g.id,
                    Message::GenSaveGroup(g.id),
                    false,
                ));
            }
        }
        let group_select = scrollable(
            Row::with_children(group_chips)
                .spacing(6)
                .align_y(Alignment::Center),
        )
        .direction(style::hbar())
        .style(move |_, st| style::scroll_style(pal, st))
        .width(Fill)
        .height(Length::Fixed(28.0));

        let save_label = if st.saving {
            "保存中…".to_string()
        } else {
            format!("保存选中图片（{selected_n}）")
        };
        let save_msg = if selected_n > 0 && !st.saving && !st.generating {
            Some(Message::GenSaveSelected)
        } else {
            None
        };

        let result_box = container(
            Column::new()
                .width(Fill)
                .spacing(10)
                .push(
                    Row::new()
                        .width(Fill)
                        .align_y(Alignment::Center)
                        .push(
                            t(
                                format!("生成结果预览（已选 {selected_n}/{total} 张）"),
                                12.5,
                                Weight::Medium,
                                pal.text_primary,
                            )
                            .line_height(1.3),
                        )
                        .push(hspring())
                        .push(w_button(
                            pal,
                            Btn::Ghost,
                            if all_selected { "取消全选" } else { "全选" },
                            Some(Message::GenSelectAllCandidates),
                            false,
                            28.0,
                            8.0,
                            12.0,
                            false,
                        )),
                )
                .push(Column::with_children(grid_rows).width(Fill).spacing(10))
                .push(hrule(pal))
                .push(
                    Column::new()
                        .width(Fill)
                        .spacing(6)
                        .push(
                            Row::new()
                                .width(Fill)
                                .spacing(8)
                                .align_y(Alignment::Center)
                                .push(
                                    t(format!("保存至「{}」分组", character.name), 12.0, Weight::Normal, pal.text_muted)
                                        .line_height(1.3),
                                )
                                .push(group_select),
                        )
                        .push(
                            Row::new()
                                .width(Fill)
                                .align_y(Alignment::Center)
                                .push(hspring())
                                .push(w_button_icon(
                                    pal,
                                    Btn::Primary,
                                    "archive",
                                    save_label,
                                    save_msg,
                                    false,
                                    34.0,
                                    14.0,
                                    12.5,
                                    false,
                                )),
                        ),
                ),
        )
        .width(Fill)
        .padding(Padding::new(12.0))
        .style(move |_| container::Style {
            background: Some(style::solid(pal.bg_sunken)),
            border: style::bd(pal.border_default, 1.0, radius::MD),
            ..container::Style::default()
        });
        body_col = body_col.push(result_box);
    }

    body_col = body_col.push(
        t(
            "提示：生成由后台模拟执行，结果不会自动保存；勾选满意图片后点击「保存选中图片」写入当前角色的参考图分组。Esc 关闭弹窗。",
            12.0,
            Weight::Normal,
            pal.text_muted,
        )
        .line_height(1.45),
    );

    let body_scroll = scrollable(
        container(body_col).width(Fill).padding(Padding { top: 14.0, bottom: 16.0, left: 16.0, right: 16.0 }),
    )
    .id(app.id_gen.clone())
    .direction(style::vbar())
    .style(move |_, st| style::scroll_style(pal, st))
    .width(Fill)
    .height(Length::Fixed(body_h));

    let panel = container(
        Column::new()
            .width(Fill)
            .push(header)
            .push(hrule(pal))
            .push(body_scroll),
    )
    .width(Length::Fixed(panel_w))
    .style(style::dialog(pal, radius::LG))
    .clip(true);
    scrim_center(pal, panel.into(), if busy { Message::Noop } else { Message::ImageGenClose })
}

// ---------------------------------------------------------------------------
// H3-Maker 对齐：首页「创建视频任务」选择所属项目
// ---------------------------------------------------------------------------

pub fn project_picker_dialog<'a>(app: &'a App) -> El<'a> {
    let pal = app.pal;
    let header = container(
        Column::new()
            .width(Fill)
            .spacing(2)
            .push(t("选择所属项目", 14.0, Weight::Semibold, pal.text_primary).line_height(1.3))
            .push(
                t(
                    "请选择要在哪个项目下创建视频任务，点击后直接进入新建任务页面。",
                    12.0,
                    Weight::Normal,
                    pal.text_muted,
                )
                .line_height(1.35),
            ),
    )
    .width(Fill)
    .padding(Padding { top: 14.0, bottom: 10.0, left: 16.0, right: 16.0 });

    let mut rows: Vec<El<'a>> = Vec::new();
    for p in &app.projects {
        let pid = p.id;
        let content = row![
            container(art(p.cover_key, Length::Fixed(44.0), Length::Fixed(44.0), ContentFit::Cover))
                .width(Length::Fixed(44.0))
                .height(Length::Fixed(44.0))
                .style(style::fill(pal.bg_sunken))
                .clip(true),
            hgap(10),
            Column::new()
                .width(Fill)
                .spacing(2)
                .push(t(p.name.clone(), 13.0, Weight::Medium, pal.text_primary).line_height(1.3))
                .push(
                    t(
                        if p.description.is_empty() {
                            "点击进入新建视频任务".to_string()
                        } else {
                            ellipsize(&p.description, 34)
                        },
                        12.0,
                        Weight::Normal,
                        pal.text_muted,
                    )
                    .line_height(1.35),
                ),
            icons::icon("chevron-right", 14.0, pal.text_muted),
        ]
        .align_y(Alignment::Center)
        .width(Fill);
        let btn = button(content)
            .on_press(Message::ProjectPickerChoose(pid))
            .width(Fill)
            .height(Length::Fixed(60.0))
            .padding(Padding { top: 0.0, bottom: 0.0, left: 10.0, right: 10.0 })
            .style(move |_, status| {
                use button::Status::*;
                let hovered = matches!(status, Hovered);
                button::Style {
                    background: Some(style::solid(if hovered { pal.bg_hover } else { pal.bg_sunken })),
                    text_color: pal.text_primary,
                    border: style::bd(if hovered { pal.accent } else { pal.border_default }, 1.0, radius::SM),
                    shadow: Shadow::default(),
                    snap: true,
                }
            });
        rows.push(btn.into());
    }
    let list_h = ((app.projects.len() as f32) * 66.0 + 12.0).clamp(72.0, 360.0);
    let list = container(
        scrollable(
            Column::with_children(rows)
                .width(Fill)
                .spacing(6)
                .padding(Padding { top: 0.0, bottom: 12.0, left: 16.0, right: 16.0 }),
        )
        .direction(style::vbar())
        .style(move |_, st| style::scroll_style(pal, st))
        .width(Fill)
        .height(Length::Fixed(list_h)),
    )
    .width(Fill);

    let footer = container(
        row![
            t("Esc 关闭", 12.0, Weight::Normal, pal.text_muted).line_height(1.3),
            hspring(),
            w_button(
                pal,
                Btn::Secondary,
                "取消",
                Some(Message::ProjectPickerClose),
                false,
                32.0,
                14.0,
                12.5,
                false,
            ),
        ]
        .align_y(Alignment::Center)
        .width(Fill)
        .padding(Padding { top: 0.0, bottom: 0.0, left: 16.0, right: 12.0 }),
    )
    .width(Fill)
    .height(Length::Fixed(50.0))
    .align_y(alignment::Vertical::Center);

    let panel = container(
        Column::new()
            .width(Fill)
            .push(header)
            .push(hrule(pal))
            .push(list)
            .push(hrule(pal))
            .push(footer),
    )
    .width(Length::Fixed(520.0))
    .style(style::dialog(pal, radius::LG))
    .clip(true);
    scrim_center(pal, panel.into(), Message::ProjectPickerClose)
}
