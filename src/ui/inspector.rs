//! 检查器面板：会话标题、目标角色 / 分组、参考图、生成描述、最终提示词、尺寸、数量与生成操作。

use std::time::Instant;

use iced::font::Weight;
use iced::keyboard::{key::Named, Key};
use iced::widget::text_editor::{Binding, KeyPress};
use iced::widget::{
    button, container, mouse_area, row, scrollable, text_editor, text_input, Column, Row, Space,
    Stack,
};
use iced::{
    alignment, Alignment, Border, Color, ContentFit, Fill, Length, Padding, Shadow,
};
use iced::font::Font;

use crate::app::*;
use crate::icons;
use crate::message::Message;
use crate::model::{self, MAX_BRIEF_CHARS, MAX_REFS, SCENES, SCENE_PRIMARY, SIZES, SIZE_GROUP_ORDER};
use crate::style::{self, Btn};
use crate::theme::{alpha, cjk, fmt_elapsed, mix, mod_symbol, radius, Palette, on_media};
use crate::ui::widgets::*;
use crate::ui::studio::ellipsize;

fn is_focus(app: &App, key: &FocusKey) -> bool {
    app.kbd_focus.as_ref() == Some(key)
}

/// 文本域按键绑定：放行 ⌘/Ctrl+Enter（交给全局生成）与 Esc / Tab。
fn editor_key_binding(press: KeyPress) -> Option<Binding<Message>> {
    if press.modifiers.command() && matches!(press.key, Key::Named(Named::Enter)) {
        return None;
    }
    match press.key {
        Key::Named(Named::Escape) | Key::Named(Named::Tab) => None,
        _ => Binding::from_key_press(press),
    }
}

// ---------------------------------------------------------------------------
// 面板入口
// ---------------------------------------------------------------------------

pub fn view<'a>(app: &'a App, width: f32, drawer: bool) -> El<'a> {
    let pal = app.pal;
    let Some(session) = app.active_session() else {
        let body: El<'a> = container(
            Column::new()
                .width(Fill)
                .align_x(Alignment::Center)
                .push(t("没有进行中的会话", 14.0, Weight::Medium, pal.text_primary).line_height(1.4))
                .push(vgap(6))
                .push(t("新建一个生成会话后在这里设置参数。", 12.5, Weight::Normal, pal.text_muted).line_height(1.5)),
        )
        .width(Fill)
        .height(Fill)
        .center_x(Fill)
        .center_y(Fill)
        .style(style::fill(pal.bg_surface))
        .into();
        return shell_frame(app, body, width, drawer);
    };

    let pad_x = if width >= 330.0 { 16.0 } else { 14.0 };

    // 标题行
    let mut head_row = Row::new().spacing(6).align_y(Alignment::Center).push(
        icons::icon("sliders", 15.0, pal.accent),
    );
    if drawer {
        head_row = head_row.push(t("生成参数", 13.5, Weight::Semibold, pal.text_primary).line_height(1.3));
    } else {
        head_row = head_row.push(t("生成参数", 13.5, Weight::Semibold, pal.text_primary).line_height(1.3));
    }
    head_row = head_row.push(hspring());
    if drawer {
        head_row = head_row.push(w_icon_button(
            pal,
            Btn::Ghost,
            "x",
            Some("关闭参数面板"),
            Some(Message::CloseInspectorDrawer),
            is_focus(app, &FocusKey::OpenInspector),
            28.0,
            15.0,
        ));
    } else {
        head_row = head_row.push(w_tip(
            container(t_mono("参数", 12.0, Weight::Normal, pal.text_disabled).line_height(1.3))
                .padding(Padding { top: 2.0, bottom: 2.0, left: 6.0, right: 6.0 })
                .style(move |_| container::Style {
                    background: Some(style::solid(pal.bg_sunken)),
                    border: style::bd(pal.border_subtle, 1.0, radius::XS),
                    ..container::Style::default()
                }),
            "所有修改即时保存在当前会话",
            pal,
            iced::widget::tooltip::Position::Bottom,
        ));
    }
    let header = container(head_row.width(Fill).padding(Padding { top: 0.0, bottom: 0.0, left: pad_x, right: pad_x }))
        .width(Fill)
        .height(Length::Fixed(44.0))
        .align_y(alignment::Vertical::Center);

    // 表单主体
    let mut form = Column::new().width(Fill).spacing(14).padding(Padding {
        top: 12.0,
        bottom: 18.0,
        left: pad_x,
        right: pad_x,
    });

    // 会话标题
    form = form.push(title_field(app, session));

    // 目标角色
    form = form.push(character_block(app, session));

    // 保存分组（仅角色已指定时）
    if session.character_id.is_some() {
        form = form.push(group_block(app, session));
    }

    // 参考图
    form = form.push(refs_block(app, session, width));

    // 模式提示条
    let has_refs = !session.refs.is_empty();
    let hint_text = if has_refs {
        format!("参考图生图：将结合 {} 张参考图生成", session.refs.len())
    } else {
        "文生图：仅依据描述生成".to_string()
    };
    form = form.push(
        container(
            row![
                icons::icon(if has_refs { "images" } else { "sparkles" }, 13.0, pal.info),
                hgap(6),
                t(hint_text, 12.0, Weight::Normal, pal.text_secondary).line_height(1.4),
            ]
            .align_y(Alignment::Center),
        )
        .width(Fill)
        .padding(Padding { top: 6.0, bottom: 6.0, left: 9.0, right: 9.0 })
        .style(move |_| container::Style {
            background: Some(style::solid(pal.info_subtle)),
            border: style::bd(mix(pal.info_subtle, pal.info, 0.35), 1.0, radius::SM),
            ..container::Style::default()
        }),
    );

    // 生成描述 + 快捷场景
    form = form.push(brief_block(app, session, width));

    // 最终提示词 + AI 扩写
    form = form.push(prompt_block(app, session, width));

    // 画面尺寸
    form = form.push(size_block(app, session, width));

    // 生成数量
    form = form.push(count_block(app, session));

    let scroll = scrollable(form)
        .direction(style::vbar())
        .style(move |_, st| style::scroll_style(pal, st))
        .width(Fill)
        .height(Fill);

    let inner = Column::new()
        .width(Fill)
        .height(Fill)
        .push(header)
        .push(hrule(pal))
        .push(scroll)
        .push(hrule(pal))
        .push(footer(app, session, width));

    shell_frame(app, inner.into(), width, drawer)
}

fn shell_frame<'a>(app: &'a App, inner: El<'a>, width: f32, drawer: bool) -> El<'a> {
    let pal = app.pal;
    let panel = container(inner)
        .width(Length::Fixed((width - 1.0).max(60.0)))
        .height(Fill)
        .style(move |_| {
            let mut s = container::Style {
                background: Some(style::solid(pal.bg_surface)),
                ..container::Style::default()
            };
            if drawer {
                s.shadow = pal.dialog_shadow();
                s.border = style::bd(pal.border_default, 1.0, 0.0);
            }
            s
        });
    if drawer {
        row![vrule(pal), panel].width(Length::Fixed(width)).height(Fill).into()
    } else {
        row![panel, vrule(pal)].width(Length::Fixed(width)).height(Fill).into()
    }
}

// ---------------------------------------------------------------------------
// 基础控件
// ---------------------------------------------------------------------------

fn field_label<'a>(pal: Palette, text: &'a str, right: Option<El<'a>>) -> El<'a> {
    let mut r = Row::new()
        .spacing(6)
        .align_y(Alignment::Center)
        .push(t(text, 12.0, Weight::Medium, pal.text_secondary).line_height(1.3));
    if let Some(el) = right {
        r = r.push(hspring()).push(el);
    }
    r.width(Fill).into()
}

fn trigger_shell<'a>(
    pal: Palette,
    content: El<'a>,
    msg: Message,
    focused: bool,
    open: bool,
) -> El<'a> {
    let b = button(content)
        .on_press(msg)
        .width(Fill)
        .height(Length::Fixed(44.0))
        .padding(Padding { top: 0.0, bottom: 0.0, left: 10.0, right: 10.0 })
        .style(move |_, status| {
            use button::Status::*;
            let bg = match status {
                Hovered => pal.bg_hover,
                Pressed => pal.bg_active,
                _ => pal.bg_sunken,
            };
            let border_color = if open {
                pal.accent
            } else if focused {
                pal.focus_ring
            } else if matches!(status, Hovered | Pressed) {
                pal.border_strong
            } else {
                pal.border_control
            };
            button::Style {
                background: Some(style::solid(bg)),
                text_color: pal.text_primary,
                border: Border {
                    color: border_color,
                    width: if focused && !open { 2.0 } else { 1.0 },
                    radius: radius::SM.into(),
                },
                shadow: Shadow::default(),
                snap: true,
            }
        });
    focus_frame(b, focused, pal, radius::SM, true)
}

fn menu_panel<'a>(pal: Palette, children: Vec<El<'a>>, max_h: f32, scroll: bool) -> El<'a> {
    let col = Column::with_children(children).width(Fill).spacing(2);
    let body: El<'a> = if scroll {
        scrollable(col)
            .direction(style::vbar())
            .style(move |_, st| style::scroll_style(pal, st))
            .width(Fill)
            .height(Length::Fixed(max_h))
            .into()
    } else {
        col.into()
    };
    container(container(body).width(Fill).padding(Padding::new(5.0)))
        .width(Fill)
        .style(style::popover(pal, radius::MD))
        .into()
}

fn menu_row<'a>(pal: Palette, selected: bool, msg: Message, content: El<'a>) -> El<'a> {
    button(content)
        .on_press(msg)
        .width(Fill)
        .height(Length::Fixed(38.0))
        .padding(Padding { top: 0.0, bottom: 0.0, left: 8.0, right: 8.0 })
        .style(move |_, status| {
            use button::Status::*;
            let bg = match status {
                Hovered => Some(style::solid(if selected {
                    mix(pal.selection_fill, pal.accent, 0.08)
                } else {
                    pal.bg_hover
                })),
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
                text_color: if selected { pal.text_primary } else { pal.text_secondary },
                border: Border {
                    color: if selected { pal.accent_border } else { Color::TRANSPARENT },
                    width: 1.0,
                    radius: radius::SM.into(),
                },
                shadow: Shadow::default(),
                snap: true,
            }
        })
        .into()
}

fn chevron(pal: Palette, open: bool) -> El<'static> {
    iced::widget::container(icons::icon(if open { "chevron-up" } else { "chevron-down" }, 15.0, pal.text_muted))
        .into()
}

/// 小号行内文字链接按钮。
#[allow(dead_code)]
fn text_action<'a>(pal: Palette, label: &'a str, color: Color, msg: Option<Message>) -> El<'a> {
    let fg = if msg.is_some() { color } else { pal.text_disabled };
    let mut b = button(t_tight(label, 12.0, Weight::Medium, fg))
        .padding(Padding { top: 2.0, bottom: 2.0, left: 4.0, right: 4.0 })
        .style(move |_, status| {
            use button::Status::*;
            let bg = match status {
                Hovered => Some(style::solid(alpha(color, 0.10))),
                Pressed => Some(style::solid(alpha(color, 0.16))),
                _ => None,
            };
            button::Style {
                background: bg,
                text_color: fg,
                border: Border { color: Color::TRANSPARENT, width: 0.0, radius: radius::XS.into() },
                shadow: Shadow::default(),
                snap: true,
            }
        });
    if let Some(m) = msg {
        b = b.on_press(m);
    }
    b.into()
}

// ---------------------------------------------------------------------------
// 会话标题
// ---------------------------------------------------------------------------

fn title_field<'a>(app: &'a App, session: &'a Session) -> El<'a> {
    let pal = app.pal;
    let focused = is_focus(app, &FocusKey::TitleEdit);
    let input = text_input("未命名生成", &session.title)
        .id(app.id_title.clone())
        .on_input(Message::TitleChanged)
        .on_submit(Message::TitleSubmit)
        .padding(Padding { top: 8.0, bottom: 8.0, left: 9.0, right: 9.0 })
        .size(13.0)
        .font(cjk(Weight::Medium))
        .style(move |_, status| {
            use iced::widget::text_input::Status::*;
            let st = if matches!(status, Disabled) {
                Disabled
            } else if focused {
                Focused { is_hovered: matches!(status, Hovered | Focused { .. }) }
            } else {
                status
            };
            style::input(pal, st)
        });
    Column::new()
        .width(Fill)
        .spacing(6)
        .push(field_label(
            pal,
            "会话标题",
            Some(t_mono(format!("{}/40", session.title.chars().count()), 12.0, Weight::Normal, pal.text_disabled).line_height(1.3).into()),
        ))
        .push(input)
        .into()
}

// ---------------------------------------------------------------------------
// 目标角色
// ---------------------------------------------------------------------------

fn character_block<'a>(app: &'a App, session: &'a Session) -> El<'a> {
    let pal = app.pal;
    let open = app.studio.open_menu == InspectorMenu::Character;
    let focused = is_focus(app, &FocusKey::CharTrigger);
    let current = session.character_id.and_then(|id| app.character(id));
    let title = current.map(|c| c.name.clone()).unwrap_or_else(|| "未指定角色".into());
    let subtitle = current
        .map(|c| format!("{} · {} 个分组", c.role, c.groups.len()))
        .unwrap_or_else(|| "保存时默认使用首个角色".into());
    let avatar: El<'a> = match current.and_then(|c| c.groups.first()).and_then(|g| g.images.first()) {
        Some(img) => container(art(img.key, Length::Fixed(26.0), Length::Fixed(26.0), ContentFit::Cover))
            .width(Length::Fixed(26.0))
            .height(Length::Fixed(26.0))
            .style(move |_| container::Style {
                background: Some(style::solid(pal.bg_active)),
                border: style::bd(pal.border_default, 1.0, radius::SM),
                ..container::Style::default()
            })
            .clip(true)
            .into(),
        None => container(icons::icon("user", 15.0, pal.text_muted))
            .width(Length::Fixed(26.0))
            .height(Length::Fixed(26.0))
            .center_x(Length::Fixed(26.0))
            .center_y(Length::Fixed(26.0))
            .style(move |_| container::Style {
                background: Some(style::solid(pal.bg_active)),
                border: style::bd(pal.border_default, 1.0, radius::SM),
                ..container::Style::default()
            })
            .into(),
    };
    let content = row![
        avatar,
        hgap(8),
        Column::new()
            .width(Fill)
            .spacing(1)
            .push(t(title, 13.0, Weight::Medium, pal.text_primary).line_height(1.3).wrapping(iced::widget::text::Wrapping::None))
            .push(t(ellipsize(&subtitle, 20), 12.0, Weight::Normal, pal.text_muted).line_height(1.3).wrapping(iced::widget::text::Wrapping::None)),
        chevron(pal, open),
    ]
    .align_y(Alignment::Center);

    let mut col = Column::new().width(Fill).spacing(6).push(field_label(pal, "目标角色", None));
    col = col.push(trigger_shell(pal, content.into(), Message::ToggleMenu(InspectorMenu::Character), focused, open));

    if open {
        let mut items: Vec<El<'a>> = Vec::new();
        for c in &app.characters {
            let selected = session.character_id == Some(c.id);
            let thumb = c
                .groups
                .first()
                .and_then(|g| g.images.first())
                .map(|i| i.key)
                .unwrap_or("studio-1");
            let mut r = Row::new().spacing(8).align_y(Alignment::Center);
            r = r.push(
                container(art(thumb, Length::Fixed(28.0), Length::Fixed(28.0), ContentFit::Cover))
                    .width(Length::Fixed(28.0))
                    .height(Length::Fixed(28.0))
                    .style(move |_| container::Style {
                        background: Some(style::solid(pal.bg_active)),
                        border: style::bd(pal.border_default, 1.0, radius::XS),
                        ..container::Style::default()
                    })
                    .clip(true),
            );
            r = r.push(
                Column::new()
                    .spacing(1)
                    .push(t(&c.name, 13.0, Weight::Medium, pal.text_primary).line_height(1.3))
                    .push(t(&c.role, 12.0, Weight::Normal, pal.text_muted).line_height(1.3)),
            );
            r = r.push(hspring());
            if selected {
                r = r.push(icons::icon("check", 14.0, pal.accent));
            }
            items.push(menu_row(pal, selected, Message::CharPick(c.id), r.into()));
        }
        let focus_new = is_focus(app, &FocusKey::NewCharacter);
        items.push(hrule(pal));
        items.push(w_button_icon(
            pal,
            Btn::Ghost,
            "plus",
            "新建角色并设为当前目标",
            Some(Message::NewCharacter),
            focus_new,
            32.0,
            9.0,
            12.5,
            true,
        ));
        col = col.push(menu_panel(pal, items, 260.0, app.characters.len() > 4));
    }
    col.into()
}

// ---------------------------------------------------------------------------
// 保存分组
// ---------------------------------------------------------------------------

fn group_block<'a>(app: &'a App, session: &'a Session) -> El<'a> {
    let pal = app.pal;
    let Some(c) = session.character_id.and_then(|id| app.character(id)) else {
        return vgap(0.0);
    };
    let open = app.studio.open_menu == InspectorMenu::Group;
    let focused = is_focus(app, &FocusKey::GroupTrigger);
    let current = c.groups.iter().find(|g| Some(g.id) == session.group_id);
    let title = current.map(|g| g.name.clone()).unwrap_or_else(|| "未分组".into());
    let subtitle = current
        .map(|g| format!("{} 张已入库图片", g.images.len()))
        .unwrap_or_else(|| "保存到角色根目录".into());
    let content = row![
        icons::icon("folder", 15.0, pal.text_muted),
        hgap(8),
        Column::new()
            .width(Fill)
            .spacing(1)
            .push(t(title, 13.0, Weight::Medium, pal.text_primary).line_height(1.3).wrapping(iced::widget::text::Wrapping::None))
            .push(t(subtitle, 12.0, Weight::Normal, pal.text_muted).line_height(1.3).wrapping(iced::widget::text::Wrapping::None)),
        chevron(pal, open),
    ]
    .align_y(Alignment::Center);

    let mut col = Column::new().width(Fill).spacing(6).push(field_label(
        pal,
        "保存分组",
        Some(t(format!("{} 个", c.groups.len()), 12.0, Weight::Normal, pal.text_disabled).line_height(1.3).into()),
    ));
    col = col.push(trigger_shell(pal, content.into(), Message::ToggleMenu(InspectorMenu::Group), focused, open));

    if open {
        let mut items: Vec<El<'a>> = Vec::new();
        for g in &c.groups {
            let selected = Some(g.id) == session.group_id;
            let content = row![
                icons::icon("folder", 14.0, if selected { pal.accent } else { pal.text_muted }),
                hgap(8),
                container(t(&g.name, 13.0, Weight::Medium, pal.text_primary).line_height(1.3)).width(Fill),
                t_mono(format!("{} 张", g.images.len()), 12.0, Weight::Normal, pal.text_muted).line_height(1.3),
            ]
            .align_y(Alignment::Center);
            items.push(menu_row(pal, selected, Message::GroupPick(g.id), content.into()));
        }
        col = col.push(menu_panel(pal, items, 260.0, c.groups.len() > 5));
    }
    col.into()
}

// ---------------------------------------------------------------------------
// 参考图
// ---------------------------------------------------------------------------

fn refs_block<'a>(app: &'a App, session: &'a Session, _width: f32) -> El<'a> {
    let pal = app.pal;
    let count = session.refs.len().min(MAX_REFS);
    let slot_count = if count >= MAX_REFS { MAX_REFS } else { count + 1 };

    let mut slots: Row<'a, Message> = Row::new().spacing(6).align_y(Alignment::Center);
    for i in 0..slot_count {
        if let Some(r) = session.refs.get(i) {
            slots = slots.push(filled_slot(app, r, i, count));
        } else {
            let focused = is_focus(app, &FocusKey::Slot(i));
            let plus = container(
                Column::new()
                    .spacing(2)
                    .align_x(Alignment::Center)
                    .push(icons::icon("plus", 16.0, if focused { pal.accent } else { pal.text_muted }))
                    .push(t("添加", 12.0, Weight::Normal, pal.text_muted).line_height(1.2)),
            )
            .width(Length::Fixed(62.0))
            .height(Length::Fixed(62.0))
            .center_x(Length::Fixed(62.0))
            .center_y(Length::Fixed(62.0))
            .style(move |_| container::Style {
                background: Some(style::solid(pal.bg_sunken)),
                border: style::bd(
                    if focused { pal.focus_ring } else { pal.border_default },
                    if focused { 2.0 } else { 1.0 },
                    radius::SM,
                ),
                ..container::Style::default()
            });
            let b = button(plus)
                .on_press(Message::RefSlot(i))
                .padding(0)
                .style(move |_, _| button::Style {
                    background: None,
                    text_color: pal.text_muted,
                    border: Border::default(),
                    shadow: Shadow::default(),
                    snap: true,
                });
            slots = slots.push(b);
        }
    }

    let upload_focus = is_focus(app, &FocusKey::UploadMock);
    let upload = w_button_icon(
        pal,
        Btn::Subtle,
        "upload",
        "上传模拟图",
        if count < MAX_REFS { Some(Message::UploadMock) } else { None },
        upload_focus,
        28.0,
        9.0,
        12.0,
        false,
    );
    let counter_color = if count >= MAX_REFS { pal.accent } else { pal.text_muted };
    let mut bottom = Row::new().spacing(8).align_y(Alignment::Center).push(upload).push(hspring());
    if session.refs.is_empty() {
        bottom = bottom.push(
            t("点击「添加」从素材库选择", 12.0, Weight::Normal, pal.text_muted).line_height(1.35),
        );
    } else {
        bottom = bottom.push(t_mono(format!("{}/{}", count, MAX_REFS), 12.0, Weight::Medium, counter_color).line_height(1.35));
    }

    Column::new()
        .width(Fill)
        .spacing(6)
        .push(field_label(
            pal,
            "参考图（可选）",
            Some(t_mono(format!("已选 {count}/{MAX_REFS}"), 12.0, Weight::Normal, if count > 0 { pal.accent } else { pal.text_disabled }).line_height(1.3).into()),
        ))
        .push(
            mouse_area(slots)
                .on_exit(Message::RefDragCancel)
                .on_release(Message::RefDragCancel),
        )
        .push(bottom)
        .into()
}

fn filled_slot<'a>(app: &'a App, r: &'a RefImage, i: usize, total: usize) -> El<'a> {
    let pal = app.pal;
    let focused = is_focus(app, &FocusKey::Slot(i));
    let hovered = app.studio.hover_slot == Some(i);
    let dragging = app.studio.drag_slot == Some(i);

    let base: El<'a> = container(ref_art(r, Length::Fixed(64.0), Length::Fixed(64.0), ContentFit::Cover))
        .width(Length::Fixed(64.0))
        .height(Length::Fixed(64.0))
        .style(style::fill(pal.bg_sunken))
        .clip(true)
        .into();

    // 序号角标
    let badge: El<'a> = container(
        container(t_mono(format!("{}", i + 1), 12.0, Weight::Medium, on_media::TEXT).line_height(1.2))
            .padding(Padding { top: 1.0, bottom: 1.0, left: 4.0, right: 4.0 })
            .style(|_| container::Style {
                background: Some(style::solid(on_media::SCRIM_LABEL)),
                border: Border { color: Color::TRANSPARENT, width: 0.0, radius: radius::XS.into() },
                ..container::Style::default()
            }),
    )
    .width(Fill)
    .height(Fill)
    .padding(4)
    .align_x(alignment::Horizontal::Left)
    .align_y(alignment::Vertical::Bottom)
    .into();

    // 右上角移除按钮
    let remove = button(
        container(icons::icon("x", 10.0, on_media::TEXT))
            .width(Length::Fixed(17.0))
            .height(Length::Fixed(17.0))
            .center_x(Length::Fixed(17.0))
            .center_y(Length::Fixed(17.0)),
    )
    .on_press(Message::RefRemove(i))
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
            border: Border {
                color: on_media::WHITE_42,
                width: 1.0,
                radius: radius::FULL.into(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    });
    let top_right: El<'a> = container(row![hspring(), remove])
        .width(Fill)
        .height(Fill)
        .padding(3)
        .align_y(alignment::Vertical::Top)
        .into();

    // hover 覆盖：底部替换 / 左移右移
    let mut layers: Vec<El<'a>> = vec![base, badge, top_right];
    if hovered {
        let mut ctrls = Row::new().spacing(2).align_y(Alignment::Center);
        let mini = |icon_name: &'static str, msg: Message, tip: &'a str| -> El<'a> {
            let b = button(
                container(icons::icon(icon_name, 11.0, on_media::TEXT))
                    .width(Length::Fixed(18.0))
                    .height(Length::Fixed(18.0))
                    .center_x(Length::Fixed(18.0))
                    .center_y(Length::Fixed(18.0)),
            )
            .on_press(msg)
            .padding(0)
            .style(|_, status| {
                use button::Status::*;
                let bg = match status {
                    Hovered | Pressed => on_media::SCRIM_HOVER,
                    _ => on_media::SCRIM,
                };
                button::Style {
                    background: Some(style::solid(bg)),
                    text_color: on_media::TEXT,
                    border: Border { color: Color::TRANSPARENT, width: 0.0, radius: radius::XS.into() },
                    shadow: Shadow::default(),
                    snap: true,
                }
            });
            w_tip(b, tip, pal, iced::widget::tooltip::Position::Bottom)
        };
        ctrls = ctrls.push(mini("chevron-left", Message::RefMove(i, -1), "前移"));
        ctrls = ctrls.push(mini("chevron-right", Message::RefMove(i, 1), "后移"));
        ctrls = ctrls.push(mini("images", Message::RefSlot(i), "替换参考图"));
        let strip: El<'a> = container(
            container(ctrls)
                .padding(Padding::new(2.0))
                .style(|_| container::Style {
                    background: Some(style::solid(on_media::SCRIM_MUTED)),
                    border: Border { color: Color::TRANSPARENT, width: 0.0, radius: radius::XS.into() },
                    ..container::Style::default()
                }),
        )
        .width(Fill)
        .height(Fill)
        .center_x(Fill)
        .center_y(Fill)
        .into();
        layers.push(strip);
    }

    let stack = Stack::with_children(layers)
        .width(Length::Fixed(64.0))
        .height(Length::Fixed(64.0));
    let framed = container(stack)
        .width(Length::Fixed(66.0))
        .height(Length::Fixed(66.0))
        .style(move |_| container::Style {
            background: Some(style::solid(pal.bg_sunken)),
            border: style::bd(
                if focused {
                    pal.focus_ring
                } else if hovered || dragging {
                    pal.accent
                } else {
                    pal.border_default
                },
                if focused || hovered || dragging { 2.0 } else { 1.0 },
                radius::SM,
            ),
            ..container::Style::default()
        })
        .clip(true);
    let _ = total;

    let area = mouse_area(
        container(framed)
            .width(Length::Fixed(66.0))
            .height(Length::Fixed(66.0)),
    )
    .on_enter(Message::SlotHover(Some(i)))
    .on_exit(Message::SlotHover(None))
    .on_press(Message::RefDragStart(i))
    .on_release(Message::RefDrop(i))
    .interaction(iced::mouse::Interaction::Pointer);
    w_tip(
        area,
        format!("{}（点击替换 · 拖拽排序）", ellipsize(&r.title, 24)),
        pal,
        iced::widget::tooltip::Position::Top,
    )
}

// ---------------------------------------------------------------------------
// 生成描述 + 快捷场景
// ---------------------------------------------------------------------------

fn brief_block<'a>(app: &'a App, session: &'a Session, _width: f32) -> El<'a> {
    let pal = app.pal;
    let focused = is_focus(app, &FocusKey::BriefEditor);
    let chars = session.brief_chars();
    let count_color = if chars > MAX_BRIEF_CHARS.saturating_sub(100) {
        pal.danger
    } else if chars > 0 {
        pal.text_secondary
    } else {
        pal.text_disabled
    };

    let editor = text_editor(&session.brief)
        .id(app.id_brief.clone())
        .placeholder("描述你想要的画面：主体、场景、光线、构图与风格…")
        .on_action(Message::BriefAction)
        .min_height(104.0)
        .max_height(176.0)
        .padding(Padding::new(10.0))
        .size(13.0)
        .line_height(1.55)
        .font(cjk(Weight::Normal))
        .key_binding(editor_key_binding)
        .style(move |_, status| {
            use text_editor::Status::*;
            let st = if focused {
                Focused { is_hovered: matches!(status, Hovered | Focused { .. }) }
            } else {
                status
            };
            style::editor(pal, st)
        });

    // 快捷场景：主场景按两行排布（面板宽度 320/340 下 5 个 Chip 单行放不下）
    let open_more = app.studio.open_menu == InspectorMenu::SceneMore;
    let mut chips: Vec<El<'a>> = Vec::new();
    for (i, sc) in SCENES.iter().take(SCENE_PRIMARY).enumerate() {
        chips.push(w_chip(
            pal,
            sc.label,
            false,
            Message::ApplyScene(i),
            is_focus(app, &FocusKey::Scene(i)),
        ));
    }
    let more_content = row![
        t("更多", 12.0, Weight::Medium, if open_more { pal.accent } else { pal.text_secondary }).line_height(1.3),
        hgap(2),
        icons::icon(if open_more { "chevron-up" } else { "chevron-down" }, 12.0, pal.text_muted),
    ]
    .align_y(Alignment::Center);
    let more_btn = button(more_content)
        .on_press(Message::ToggleMenu(InspectorMenu::SceneMore))
        .height(Length::Fixed(24.0))
        .padding(Padding { top: 0.0, bottom: 0.0, left: 7.0, right: 6.0 })
        .style(move |_, status| {
            use button::Status::*;
            let bg = match status {
                Hovered => Some(style::solid(pal.bg_hover)),
                Pressed => Some(style::solid(pal.bg_active)),
                _ => {
                    if open_more {
                        Some(style::solid(pal.accent_subtle))
                    } else {
                        None
                    }
                }
            };
            button::Style {
                background: bg,
                text_color: pal.text_secondary,
                border: style::bd(
                    if open_more { pal.accent_border } else { pal.border_default },
                    1.0,
                    radius::XS,
                ),
                shadow: Shadow::default(),
                snap: true,
            }
        });
    let mut chips_row_a = Row::new().spacing(6).align_y(Alignment::Center);
    let mut chips_row_b = Row::new().spacing(6).align_y(Alignment::Center);
    for (i, chip) in chips.into_iter().enumerate() {
        if i < 3 {
            chips_row_a = chips_row_a.push(chip);
        } else {
            chips_row_b = chips_row_b.push(chip);
        }
    }
    chips_row_b = chips_row_b.push(more_btn);

    let mut col = Column::new().width(Fill).spacing(6);
    col = col.push(field_label(
        pal,
        "画面描述",
        Some(
            t_mono(format!("{chars} / {MAX_BRIEF_CHARS}"), 12.0, Weight::Normal, count_color)
                .line_height(1.3)
                .into(),
        ),
    ));
    col = col.push(editor);
    col = col.push(
        Row::new()
            .spacing(4)
            .align_y(Alignment::Center)
            .push(t("快捷场景", 12.0, Weight::Normal, pal.text_disabled).line_height(1.3))
            .push(hspring()),
    );
    col = col.push(chips_row_a);
    col = col.push(chips_row_b);

    if open_more {
        let mut items: Vec<El<'a>> = Vec::new();
        for (i, sc) in SCENES.iter().enumerate().skip(SCENE_PRIMARY) {
            let content = row![
                container(icons::icon("wand", 13.0, pal.text_muted)),
                hgap(8),
                container(t(sc.label, 12.5, Weight::Medium, pal.text_primary).line_height(1.3)),
                hgap(8),
                container(
                    t(ellipsize(sc.text, 18), 12.0, Weight::Normal, pal.text_muted)
                        .line_height(1.3)
                        .wrapping(iced::widget::text::Wrapping::None),
                )
                .width(Fill),
                icons::icon("arrow-right", 12.0, pal.text_disabled),
            ]
            .align_y(Alignment::Center);
            items.push(menu_row(pal, false, Message::ApplyScene(i), content.into()));
        }
        col = col.push(menu_panel(pal, items, 200.0, false));
    }

    let _ = focused;
    col.into()
}

// ---------------------------------------------------------------------------
// 最终提示词 + AI 扩写
// ---------------------------------------------------------------------------

fn prompt_block<'a>(app: &'a App, session: &'a Session, _width: f32) -> El<'a> {
    let pal = app.pal;
    let focused = is_focus(app, &FocusKey::PromptEditor);
    let brief_empty = session.brief_text().trim().is_empty();
    let expand_state: &ExpandState = if app.expand_session == Some(session.id) {
        &app.expand
    } else {
        &ExpandState::Idle
    };
    let expand_focused = is_focus(app, &FocusKey::ExpandBtn);

    let expand_btn: El<'a> = match expand_state {
        ExpandState::Loading => w_button_icon(
            pal,
            Btn::Subtle,
            "refresh-cw",
            "扩写中…",
            None,
            false,
            28.0,
            9.0,
            12.0,
            false,
        ),
        ExpandState::Failed(_) => w_button_icon(
            pal,
            Btn::Subtle,
            "refresh-cw",
            "重试扩写",
            if app.expand == ExpandState::Loading { None } else { Some(Message::ExpandPrompt) },
            expand_focused,
            28.0,
            9.0,
            12.0,
            false,
        ),
        ExpandState::Idle => {
            let can = !brief_empty && !app.offline && app.expand == ExpandState::Idle;
            w_button_icon(
                pal,
                Btn::Subtle,
                "wand",
                "AI 扩写",
                if can { Some(Message::ExpandPrompt) } else { None },
                expand_focused,
                28.0,
                9.0,
                12.0,
                false,
            )
        }
    };

    let editor = text_editor(&session.prompt)
        .id(app.id_prompt.clone())
        .placeholder("留空时直接使用画面描述；可点击「AI 扩写」生成更完整的提示词")
        .on_action(Message::PromptAction)
        .min_height(84.0)
        .max_height(150.0)
        .padding(Padding::new(10.0))
        .size(13.0)
        .line_height(1.55)
        .font(cjk(Weight::Normal))
        .key_binding(editor_key_binding)
        .style(move |_, status| {
            use text_editor::Status::*;
            let st = if focused {
                Focused { is_hovered: matches!(status, Hovered | Focused { .. }) }
            } else {
                status
            };
            style::editor(pal, st)
        });

    let mut col = Column::new().width(Fill).spacing(6);
    col = col.push(field_label(pal, "最终提示词（可选）", Some(expand_btn)));
    col = col.push(editor);

    let helper: El<'a> = match expand_state {
        ExpandState::Failed(err) => container(
            row![
                icons::icon("alert-triangle", 13.0, pal.danger),
                hgap(6),
                container(
                    t(format!("扩写失败：{}", err), 12.0, Weight::Normal, pal.text_primary)
                        .line_height(1.4),
                )
                .width(Fill),
            ]
            .align_y(Alignment::Center),
        )
        .width(Fill)
        .padding(Padding { top: 6.0, bottom: 6.0, left: 8.0, right: 8.0 })
        .style(move |_| container::Style {
            background: Some(style::solid(pal.danger_subtle)),
            border: style::bd(mix(pal.danger_subtle, pal.danger, 0.5), 1.0, radius::SM),
            ..container::Style::default()
        })
        .into(),
        _ => row![
            icons::icon("info", 12.0, pal.text_disabled),
            hgap(5),
            container(
                t("扩写结果只会填入此框，不会自动提交；留空则回退使用画面描述。", 12.0, Weight::Normal, pal.text_muted)
                    .line_height(1.45),
            )
            .width(Fill),
        ]
        .align_y(Alignment::Start)
        .into(),
    };
    col = col.push(helper);
    col.into()
}

// ---------------------------------------------------------------------------
// 画面尺寸
// ---------------------------------------------------------------------------

fn size_block<'a>(app: &'a App, session: &'a Session, _width: f32) -> El<'a> {
    let pal = app.pal;
    let open = app.studio.open_menu == InspectorMenu::Size;
    let focused = is_focus(app, &FocusKey::SizeTrigger);
    let cur = session.size_option();
    let content = row![
        icons::icon("maximize", 15.0, if open { pal.accent } else { pal.text_muted }),
        hgap(8),
        Column::new()
            .width(Fill)
            .spacing(1)
            .push(t_mono(cur.dims_label(), 13.0, Weight::Medium, pal.text_primary).line_height(1.35))
            .push(t(cur.sub_label(), 12.0, Weight::Normal, pal.text_muted).line_height(1.3)),
        chevron(pal, open),
    ]
    .align_y(Alignment::Center);

    let mut col = Column::new().width(Fill).spacing(6).push(field_label(
        pal,
        "画面尺寸",
        Some(
            t(format!("{} 个预设", SIZES.len()), 12.0, Weight::Normal, pal.text_disabled)
                .line_height(1.3)
                .into(),
        ),
    ));
    col = col.push(trigger_shell(
        pal,
        content.into(),
        Message::ToggleMenu(InspectorMenu::Size),
        focused,
        open,
    ));

    if cur.is_4k() {
        col = col.push(
            container(
                row![
                    icons::icon("alert-triangle", 13.0, pal.warning),
                    hgap(6),
                    container(
                        t("原生 4K 输出建议 32GB+ 显存，低显存设备可能生成失败或显著变慢。", 12.0, Weight::Normal, pal.text_primary)
                            .line_height(1.45),
                    )
                    .width(Fill),
                ]
                .align_y(Alignment::Start),
            )
            .width(Fill)
            .padding(Padding { top: 6.0, bottom: 6.0, left: 8.0, right: 8.0 })
            .style(move |_| container::Style {
                background: Some(style::solid(pal.warning_subtle)),
                border: style::bd(mix(pal.warning_subtle, pal.warning, 0.45), 1.0, radius::SM),
                ..container::Style::default()
            }),
        );
    }

    if open {
        let mut items: Vec<El<'a>> = Vec::new();
        for (gi, (group, note)) in SIZE_GROUP_ORDER.iter().enumerate() {
            if gi > 0 {
                items.push(vgap(2));
                items.push(hrule(pal));
                items.push(vgap(2));
            }
            let mut head = Row::new().spacing(6).align_y(Alignment::Center).push(
                t(*group, 12.0, Weight::Medium, pal.text_muted).line_height(1.3),
            );
            if let Some(n) = note {
                head = head.push(
                    container(t(*n, 12.0, Weight::Medium, pal.warning).line_height(1.3))
                        .padding(Padding { top: 1.0, bottom: 1.0, left: 5.0, right: 5.0 })
                        .style(move |_| container::Style {
                            background: Some(style::solid(pal.warning_subtle)),
                            border: style::bd(mix(pal.warning_subtle, pal.warning, 0.5), 1.0, radius::XS),
                            ..container::Style::default()
                        }),
                );
            }
            items.push(
                container(head.padding(Padding { top: 4.0, bottom: 2.0, left: 8.0, right: 8.0 }))
                    .width(Fill)
                    .into(),
            );
            for opt in SIZES.iter().filter(|s| s.group == *group) {
                let selected = opt.value == session.size;
                let content = row![
                    ratio_glyph(pal, opt.aspect()),
                    hgap(8),
                    t_mono(opt.dims_label(), 12.5, Weight::Medium, pal.text_primary).line_height(1.3),
                    hgap(6),
                    container(
                        t(opt.ratio, 12.0, Weight::Normal, pal.text_muted)
                            .line_height(1.3)
                            .wrapping(iced::widget::text::Wrapping::None),
                    )
                    .width(Fill),
                    t(opt.tier, 12.0, Weight::Normal, if selected { pal.accent } else { pal.text_muted }).line_height(1.3),
                    hgap(6),
                    icon_or_space("check", 14.0, pal.accent, selected),
                ]
                .align_y(Alignment::Center);
                items.push(menu_row(pal, selected, Message::SizePick(opt.value), content.into()));
            }
        }
        col = col.push(menu_panel(pal, items, 300.0, true));
    }
    col.into()
}

fn ratio_glyph<'a>(pal: Palette, aspect: f32) -> El<'a> {
    let aspect = aspect.clamp(0.25, 4.0);
    let (gw, gh) = if aspect >= 1.0 {
        (16.0, (16.0 / aspect).max(6.0))
    } else {
        ((16.0 * aspect).max(6.0), 16.0)
    };
    let glyph = container(Space::new())
        .width(Length::Fixed(gw))
        .height(Length::Fixed(gh))
        .style(move |_| container::Style {
            background: Some(style::solid(pal.bg_active)),
            border: style::bd(pal.border_strong, 1.0, 2.0),
            ..container::Style::default()
        });
    container(glyph)
        .width(Length::Fixed(22.0))
        .height(Length::Fixed(22.0))
        .center_x(Length::Fixed(22.0))
        .center_y(Length::Fixed(22.0))
        .into()
}

// ---------------------------------------------------------------------------
// 生成数量
// ---------------------------------------------------------------------------

fn count_block<'a>(app: &'a App, session: &'a Session) -> El<'a> {
    let pal = app.pal;
    let mut segs: Vec<El<'a>> = Vec::new();
    for n in model::MIN_COUNT..=model::MAX_COUNT {
        segs.push(w_segment(
            pal,
            format!("{n} 张"),
            session.count == n,
            is_focus(app, &FocusKey::Count(n)),
            Message::SetCount(n),
            28.0,
            12.0,
            12.5,
        ));
    }
    let bar = w_segment_bar(pal, segs, 28.0);
    let hint = match session.count {
        1 => "单张快速试稿",
        2 => "对比两种结果",
        3 => "小批量挑选",
        _ => "整组批量生成",
    };
    Column::new()
        .width(Fill)
        .spacing(6)
        .push(field_label(
            pal,
            "生成数量",
            Some(t(hint, 12.0, Weight::Normal, pal.text_disabled).line_height(1.3).into()),
        ))
        .push(row![bar, hspring()].width(Fill))
        .into()
}

// ---------------------------------------------------------------------------
// 底部粘性操作区
// ---------------------------------------------------------------------------

fn footer<'a>(app: &'a App, session: &'a Session, width: f32) -> El<'a> {
    let pal = app.pal;
    let pad_x = if width >= 330.0 { 16.0 } else { 14.0 };
    let m = mod_symbol();
    let now = Instant::now();

    let mut col = Column::new().width(Fill).spacing(8).padding(Padding {
        top: 12.0,
        bottom: 12.0,
        left: pad_x,
        right: pad_x,
    });

    if app.offline {
        let check_focused = is_focus(app, &FocusKey::EngineStatus);
        let bar = container(
            row![
                icons::icon("wifi-off", 14.0, pal.danger),
                hgap(6),
                container(
                    t("引擎离线，无法生成。检查连接后可重试。", 12.0, Weight::Normal, pal.text_primary)
                        .line_height(1.35),
                )
                .width(Fill),
                w_button(
                    pal,
                    Btn::Secondary,
                    "检查连接",
                    Some(Message::CheckConnection),
                    check_focused,
                    26.0,
                    9.0,
                    12.0,
                    false,
                ),
            ]
            .align_y(Alignment::Center),
        )
        .width(Fill)
        .padding(Padding { top: 5.0, bottom: 5.0, left: 8.0, right: 5.0 })
        .style(move |_| container::Style {
            background: Some(style::solid(pal.danger_subtle)),
            border: style::bd(mix(pal.danger_subtle, pal.danger, 0.5), 1.0, radius::SM),
            ..container::Style::default()
        });
        col = col.push(bar);
    }

    if app.generating_for_active() {
        if let Some(job) = &app.generating {
            let total = job.total().max(1);
            let cur = (job.next_index.min(total - 1)) + 1;
            let elapsed = fmt_elapsed(job.elapsed_ms(now) as u128);
            let focus = is_focus(app, &FocusKey::CancelBtn);
            let prog = row![
                icons::icon("sparkles", 13.0, pal.accent),
                hgap(6),
                t_mono(format!("正在生成 第 {cur} / {total} 张 · 已用时 {elapsed}"), 12.0, Weight::Medium, pal.text_secondary)
                    .line_height(1.3),
                hspring(),
            ]
            .align_y(Alignment::Center)
            .width(Fill);
            col = col.push(prog);
            col = col.push(w_button(
                pal,
                Btn::Danger,
                "取消生成",
                Some(Message::CancelGenerate),
                focus,
                40.0,
                14.0,
                13.5,
                true,
            ));
        }
    } else {
        let ready = !app.offline && app.generating.is_none() && session.can_generate_input();
        let focus = is_focus(app, &FocusKey::GenerateBtn);
        col = col.push(generate_button(app, session, ready, focus, &m));
    }

    // 元信息行
    let dims = session.size_option().compact();
    let est_ms = (session.count as u64) * app.per_image_ms;
    let est = fmt_elapsed(est_ms as u128);
    let meta = row![
        icons::icon("zap", 11.0, pal.text_disabled),
        hgap(4),
        container(
            t_mono(format!("模拟引擎 · {dims} · 预计约 {est}"), 12.0, Weight::Normal, pal.text_disabled)
                .line_height(1.3)
                .wrapping(iced::widget::text::Wrapping::None),
        )
        .width(Fill),
        w_kbd(format!("{m}↵"), pal),
    ]
    .align_y(Alignment::Center)
    .width(Fill);
    col = col.push(container(meta).padding(Padding { top: 0.0, bottom: 0.0, left: 2.0, right: 0.0 }));

    container(col)
        .width(Fill)
        .style(move |_| container::Style {
            background: Some(style::solid(pal.bg_surface)),
            ..container::Style::default()
        })
        .into()
}

fn generate_button<'a>(
    app: &'a App,
    session: &'a Session,
    ready: bool,
    focused: bool,
    m: &str,
) -> El<'a> {
    let pal = app.pal;
    let (fg, icon_fg) = if ready {
        (pal.on_accent, pal.on_accent)
    } else {
        (pal.text_disabled, pal.text_disabled)
    };
    let label = format!("生成 {} 张图片", session.count.clamp(model::MIN_COUNT, model::MAX_COUNT));

    let kbd = container(t_mono(format!("{m}↵"), 12.0, Weight::Medium, alpha(fg, if ready { 0.82 } else { 1.0 })).line_height(1.25))
        .padding(Padding { top: 3.0, bottom: 3.0, left: 6.0, right: 6.0 })
        .style(move |_| container::Style {
            background: Some(style::solid(if ready { alpha(pal.on_accent, 0.14) } else { Color::TRANSPARENT })),
            border: Border {
                color: if ready { alpha(pal.on_accent, 0.28) } else { pal.border_subtle },
                width: 1.0,
                radius: radius::SM.into(),
            },
            ..container::Style::default()
        });

    let inner = row![
        icons::icon("sparkles", 17.0, icon_fg),
        hgap(8),
        t(label, 13.5, Weight::Semibold, fg).line_height(1.3),
        hspring(),
        kbd,
    ]
    .width(Fill)
    .align_y(Alignment::Center);

    let content = container(inner)
        .width(Fill)
        .height(Length::Fixed(38.0))
        .align_y(alignment::Vertical::Center);

    let mut b = button(content)
        .width(Fill)
        .height(Length::Fixed(40.0))
        .padding(Padding { top: 0.0, bottom: 0.0, left: 12.0, right: 10.0 })
        .style(move |_, status| style::btn_style(pal, Btn::Primary, status));
    if ready {
        b = b.on_press(Message::Generate);
    }
    let framed = focus_frame(b, focused && ready, pal, radius::SM, true);
    if ready {
        framed
    } else {
        w_tip(
            framed,
            if app.offline {
                "引擎离线，先恢复连接"
            } else if app.generating.is_some() {
                "已有生成任务进行中"
            } else {
                "请先填写画面描述或最终提示词"
            },
            pal,
            iced::widget::tooltip::Position::Top,
        )
    }
}

// 抑制未使用导入警告（Font 在部分条件下用于类型标注）
#[allow(dead_code)]
fn _font_ty(_: Font) {}
