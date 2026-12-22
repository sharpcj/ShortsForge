//! 全局外壳：顶栏、左侧导航、页面标题栏与底部状态栏。

use std::time::Instant;

use iced::font::Weight;
use iced::widget::{button, container, row, Column, Row, Space};
use iced::{alignment, Alignment, Background, Border, Color, Element, Fill, Length, Padding, Shadow};

use crate::app::{App, FocusKey, NavItem, Page, NAV_GROUPS};
use crate::icons;
use crate::message::Message;
use crate::style::{self, Btn};
use crate::theme::{mix, mod_symbol, radius, size, Palette};
use crate::ui::widgets::*;

fn is_focus(app: &App, key: &FocusKey) -> bool {
    app.kbd_focus.as_ref() == Some(key)
}

/// 整个外壳的底层（不含浮层）：顶栏 + 侧栏/内容 + 状态栏。
pub fn base(app: &App) -> Element<'_, Message> {
    let main = row![
        sidebar(app),
        iced::widget::column![page_title_bar(app), super::page_body(app)]
            .width(Fill)
            .height(Fill),
    ]
    .width(Fill)
    .height(Fill);

    iced::widget::column![top_bar(app), main, status_bar(app)]
        .width(Fill)
        .height(Fill)
        .into()
}

// ---------------------------------------------------------------------------
// 顶栏
// ---------------------------------------------------------------------------

#[allow(dead_code)]
fn ghost_btn<'a>(
    pal: Palette,
    content: Element<'a, Message>,
    msg: Message,
    focused: bool,
    tooltip: Option<&'a str>,
) -> Element<'a, Message> {
    let b = button(content)
        .on_press(msg)
        .padding(0)
        .height(Length::Fixed(32.0))
        .style(move |_, status| {
            use button::Status::*;
            let bg = match status {
                Hovered => Some(style::solid(pal.bg_hover)),
                Pressed => Some(style::solid(pal.bg_active)),
                _ => None,
            };
            button::Style {
                background: bg,
                text_color: pal.text_secondary,
                border: Border { color: Color::TRANSPARENT, width: 0.0, radius: radius::SM.into() },
                shadow: Shadow::default(),
                snap: true,
            }
        });
    let framed = focus_frame(b, focused, pal, radius::SM, false);
    match tooltip {
        Some(label) => w_tip(framed, label, pal, iced::widget::tooltip::Position::Bottom),
        None => framed,
    }
}

/// 顶栏（高 48 + 底部 1px 分隔线）。
pub fn top_bar(app: &App) -> Element<'_, Message> {
    let pal = app.pal;
    let m = mod_symbol();
    let w = app.window_size.width;

    // 左：折叠 + 品牌 + 当前页面（Tooltip 需要动态快捷键文案）
    let toggle_btn = w_tip(
        w_icon_button(
            pal,
            Btn::Ghost,
            "panel-left",
            None,
            Some(Message::SidebarToggle),
            is_focus(app, &FocusKey::SidebarToggle),
            32.0,
            18.0,
        ),
        format!("{}{}", if app.sidebar_collapsed() { "展开导航 " } else { "折叠导航 " }, format!("{m}B")),
        pal,
        iced::widget::tooltip::Position::Bottom,
    );

    let mut left = Row::new().spacing(8).align_y(Alignment::Center);
    left = left.push(toggle_btn).push(
        Row::new()
            .spacing(8)
            .align_y(Alignment::Center)
            .push(icons::icon("logo", 20.0, pal.text_primary))
            .push(t_ui("ShortsForge", 15.0, Weight::Semibold, pal.text_primary)),
    );
    if w >= 980.0 {
        left = left
            .push(hgap(6))
            .push(t("/", 13.0, Weight::Normal, pal.text_muted))
            .push(hgap(2))
            .push(t(app.page.title(), 13.0, Weight::Medium, pal.text_secondary));
    }

    // 中：命令入口
    let center_w = if w < 1024.0 { 280.0 } else { 360.0 };
    let placeholder = if w < 1024.0 { "命令与搜索…" } else { "搜索命令与页面…" };
    let cmd = button(
        container(
            row![
                icons::icon("search", 14.0, pal.text_muted),
                hgap(8),
                t(placeholder, 13.0, Weight::Normal, pal.text_muted).line_height(1.2),
                hspring(),
                w_kbd(format!("{m}K"), pal),
            ]
            .align_y(Alignment::Center),
        )
        .padding(Padding { top: 0.0, bottom: 0.0, left: 10.0, right: 6.0 })
        .height(Length::Fixed(30.0))
        .align_y(alignment::Vertical::Center),
    )
    .on_press(Message::OpenPalette)
    .width(Fill)
    .height(Length::Fixed(32.0))
    .style(move |_, status| {
        use button::Status::*;
        let (bg, bd) = match status {
            Hovered => (pal.bg_hover, pal.border_strong),
            Pressed => (pal.bg_active, pal.border_strong),
            _ => (pal.bg_sunken, pal.border_default),
        };
        button::Style {
            background: Some(style::solid(bg)),
            text_color: pal.text_muted,
            border: style::bd(bd, 1.0, radius::SM),
            shadow: Shadow::default(),
            snap: true,
        }
    });
    let cmd = focus_frame(cmd, is_focus(app, &FocusKey::OpenPalette), pal, radius::SM, true);
    let center = container(cmd).width(Length::Fixed(center_w));

    // 右：引擎状态、主题、通知
    let (dot_color, engine_label, engine_tip) = if app.offline {
        (pal.warning, "引擎离线", "引擎不可达 · 点击查看设置")
    } else {
        (pal.success, "引擎在线", "本地引擎运行中 · 点击查看设置")
    };
    let engine = button(
        container(
            row![
                w_dot(dot_color, 6.0),
                hgap(6),
                t(engine_label, 12.5, Weight::Medium, pal.text_secondary).line_height(1.2),
            ]
            .align_y(Alignment::Center),
        )
        .padding(Padding { top: 0.0, bottom: 0.0, left: 9.0, right: 9.0 })
        .height(Length::Fixed(30.0))
        .align_y(alignment::Vertical::Center),
    )
    .on_press(Message::Nav(Page::Settings))
    .padding(0)
    .height(Length::Fixed(32.0))
    .style(move |_, status| {
        use button::Status::*;
        let bg = match status {
            Hovered => Some(style::solid(pal.bg_hover)),
            Pressed => Some(style::solid(pal.bg_active)),
            _ => None,
        };
        button::Style {
            background: bg,
            text_color: pal.text_secondary,
            border: Border { color: Color::TRANSPARENT, width: 0.0, radius: radius::SM.into() },
            shadow: Shadow::default(),
            snap: true,
        }
    });
    let engine = w_tip(
        focus_frame(engine, is_focus(app, &FocusKey::EngineStatus), pal, radius::SM, false),
        engine_tip,
        pal,
        iced::widget::tooltip::Position::Bottom,
    );

    let theme_icon = if app.is_dark() { "moon" } else { "sun" };
    let theme_label = if app.is_dark() { "当前：深色主题 · 点击切换" } else { "当前：浅色主题 · 点击切换" };
    let theme_btn = w_tip(
        w_icon_button(
            pal,
            Btn::Ghost,
            theme_icon,
            None,
            Some(Message::OpenThemeMenu),
            is_focus(app, &FocusKey::ThemeButton),
            32.0,
            18.0,
        ),
        theme_label,
        pal,
        iced::widget::tooltip::Position::Bottom,
    );

    let unread = app.unread_notifications();
    let bell_tip = if unread > 0 {
        format!("通知 · {unread} 条未读")
    } else {
        "通知".to_string()
    };
    let bell_inner = Row::new()
        .spacing(4)
        .align_y(Alignment::Center)
        .push(icons::icon("bell", 18.0, pal.text_secondary));
    let bell_inner = if unread > 0 {
        bell_inner.push(
            container(t_mono(unread.to_string(), 12.0, Weight::Medium, pal.accent).line_height(1.2))
                .padding(Padding { top: 1.0, bottom: 1.0, left: 4.0, right: 4.0 })
                .style(move |_| container::Style {
                    background: Some(style::solid(pal.accent_subtle)),
                    border: style::bd(pal.accent_border, 1.0, radius::XS),
                    ..container::Style::default()
                }),
        )
    } else {
        bell_inner
    };
    let bell_btn = button(
        container(bell_inner)
            .padding(Padding { top: 0.0, bottom: 0.0, left: 8.0, right: 8.0 })
            .height(Length::Fixed(30.0))
            .align_y(alignment::Vertical::Center),
    )
    .on_press(Message::OpenBellMenu)
    .padding(0)
    .height(Length::Fixed(32.0))
    .style(move |_, status| {
        use button::Status::*;
        let bg = match status {
            Hovered => Some(style::solid(pal.bg_hover)),
            Pressed => Some(style::solid(pal.bg_active)),
            _ => None,
        };
        button::Style {
            background: bg,
            text_color: pal.text_secondary,
            border: Border { color: Color::TRANSPARENT, width: 0.0, radius: radius::SM.into() },
            shadow: Shadow::default(),
            snap: true,
        }
    });
    let bell_btn = w_tip(
        focus_frame(bell_btn, is_focus(app, &FocusKey::BellButton), pal, radius::SM, false),
        bell_tip,
        pal,
        iced::widget::tooltip::Position::Bottom,
    );

    let right = Row::new()
        .spacing(4)
        .align_y(Alignment::Center)
        .push(engine)
        .push(hgap(4))
        .push(theme_btn)
        .push(bell_btn);
    let right = container(right)
        .width(Fill)
        .align_x(alignment::Horizontal::Right)
        .align_y(alignment::Vertical::Center);

    let bar = container(
        row![
            container(left).width(Fill).align_y(alignment::Vertical::Center),
            center,
            right,
        ]
        .align_y(Alignment::Center)
        .spacing(8),
    )
    .width(Fill)
    .height(Length::Fixed(size::TOP_BAR))
    .padding(Padding { top: 0.0, bottom: 0.0, left: 10.0, right: 12.0 })
    .style(style::fill(pal.bg_surface));

    iced::widget::column![bar, hrule(pal)].width(Fill).into()
}

// ---------------------------------------------------------------------------
// 侧栏
// ---------------------------------------------------------------------------

/// 左侧导航（展开 216 / 折叠 60）。
pub fn sidebar(app: &App) -> Element<'_, Message> {
    let pal = app.pal;
    let collapsed = app.sidebar_collapsed();
    let width = app.sidebar_width();
    let m = mod_symbol();
    let mut col = Column::new().width(Fill).spacing(0);
    col = col.push(vgap(8));

    for (gi, group) in NAV_GROUPS.iter().enumerate() {
        if gi > 0 {
            if collapsed {
                col = col.push(vgap(6));
                col = col.push(
                    container(hrule(pal))
                        .padding(Padding { top: 0.0, bottom: 6.0, left: 14.0, right: 14.0 }),
                );
            } else {
                col = col.push(vgap(8));
            }
        }
        if !collapsed {
            col = col.push(
                container(t(group.title, 12.0, Weight::Medium, pal.text_muted).line_height(1.3))
                    .padding(Padding { top: 0.0, bottom: 4.0, left: 16.0, right: 12.0 })
                    .width(Fill),
            );
        }
        for item in group.items {
            col = col.push(nav_item(app, item, collapsed, &m));
        }
    }

    let inner = container(col)
        .width(Length::Fixed(width - 1.0))
        .height(Fill)
        .style(style::fill(pal.bg_surface));

    row![inner, vrule(pal)]
        .width(Length::Fixed(width))
        .height(Fill)
        .into()
}

fn nav_item<'a>(app: &App, item: &'a NavItem, collapsed: bool, m: &str) -> Element<'a, Message> {
    let pal = app.pal;
    let active = app.page.nav_parent() == item.page;
    let running = false;
    let focused = is_focus(app, &FocusKey::Nav(item.page));
    let icon_color = if active { pal.accent } else { pal.text_secondary };
    let label_color = if active { pal.text_primary } else { pal.text_secondary };
    let bar_color = if active { pal.accent } else { Color::TRANSPARENT };

    let bar = container(Space::new().width(2).height(Fill))
        .width(2)
        .height(Fill)
        .style(style::fill(bar_color));

    let body: Element<'a, Message> = if collapsed {
        container(icons::icon(item.icon, 18.0, icon_color))
            .width(Fill)
            .height(Fill)
            .center_x(Fill)
            .center_y(Fill)
            .into()
    } else {
        let mut line = Row::new()
            .spacing(10)
            .align_y(Alignment::Center)
            .push(icons::icon(item.icon, 18.0, icon_color))
            .push(t(item.label, 13.5, if active { Weight::Medium } else { Weight::Normal }, label_color).line_height(1.25))
            .push(hspring());
        if running {
            line = line.push(container(w_dot(pal.accent, 6.0)).padding(Padding::new(0.0).right(2.0)));
        }
        container(line)
            .padding(Padding { top: 0.0, bottom: 0.0, left: 12.0, right: 12.0 })
            .height(Fill)
            .align_y(alignment::Vertical::Center)
            .into()
    };

    let content = row![bar, body].height(Fill).align_y(Alignment::Center);
    let btn = button(content)
        .on_press(Message::Nav(item.page))
        .padding(0)
        .width(Fill)
        .height(Length::Fixed(36.0))
        .style(move |_, status| {
            use button::Status::*;
            let bg = match status {
                Active => {
                    if active {
                        Some(style::solid(pal.bg_active))
                    } else {
                        None
                    }
                }
                Hovered => Some(style::solid(if active {
                    mix(pal.bg_active, pal.accent, 0.06)
                } else {
                    pal.bg_hover
                })),
                Pressed => Some(style::solid(pal.bg_active)),
                Disabled => None,
            };
            button::Style {
                background: bg,
                text_color: label_color,
                border: Border::default(),
                shadow: Shadow::default(),
                snap: true,
            }
        });
    let framed = focus_frame(btn, focused, pal, 0.0, true);
    if collapsed {
        w_tip(
            framed,
            format!("{} · {}{}", item.label, m, item.shortcut),
            pal,
            iced::widget::tooltip::Position::Right,
        )
    } else if running {
        w_tip(
            framed,
            "正在生成图片…",
            pal,
            iced::widget::tooltip::Position::Right,
        )
    } else {
        framed
    }
}

// ---------------------------------------------------------------------------
// 页面标题栏
// ---------------------------------------------------------------------------

/// 页面标题栏（高 52 + 底部 1px 分隔线）。
pub fn page_title_bar(app: &App) -> Element<'_, Message> {
    let pal = app.pal;
    let w = app.window_size.width;
    let pad_x = if w >= 1200.0 { 24.0 } else { 16.0 };

    let subtitle: Option<String> = match app.page {
        Page::Studio => Some(format!(
            "{} 个历史会话 · 最近：{}",
            app.sessions.len(),
            app.sessions.first().map(|s| s.title.as_str()).unwrap_or("—")
        )),
        Page::Home => Some("创作入口与最近项目".into()),
        Page::Projects => Some("项目与视频制作任务".into()),
        Page::ProjectDetail => Some("项目下的视频制作任务".into()),
        Page::TaskCreate => Some("选择输入与生成参数".into()),
        Page::TaskDetail => Some("任务制作流程与结果".into()),
        Page::Characters => Some("参考图用于镜头生成时保持形象一致；支持上传与 AI 生成。".into()),
        Page::CharacterDetail => Some("参考图分组、主图与 AI 生成".into()),
        Page::Assets => Some("音频、视频与图片素材".into()),
        Page::Jobs => Some("本机任务队列与历史记录".into()),
        Page::Settings => Some("引擎连接、外观与演示开关".into()),
    };

    let mut left = Row::new().spacing(10).align_y(Alignment::Center).push(
        t(app.page.title(), 20.0, Weight::Semibold, pal.text_primary).line_height(1.3),
    );
    if let Some(sub) = subtitle {
        if w >= 1180.0 {
            left = left.push(
                container(t(sub, 13.0, Weight::Normal, pal.text_muted).line_height(1.3))
                    .padding(Padding { top: 4.0, bottom: 0.0, left: 0.0, right: 0.0 }),
            );
        }
    }

    let mut actions = Row::new().spacing(8).align_y(Alignment::Center);
    match app.page {
        Page::Studio => {
            if w < 1200.0 {
                let hist_label = if app.studio.history_open { "关闭历史" } else { "历史" };
                actions = actions.push(w_button_icon(
                    pal,
                    Btn::Secondary,
                    "panel-left",
                    hist_label,
                    Some(Message::OpenHistoryDrawer),
                    is_focus(app, &FocusKey::OpenHistory),
                    32.0,
                    10.0,
                    13.0,
                    false,
                ));
            }
            if w < 1024.0 {
                let insp_label = if app.studio.inspector_open { "关闭参数" } else { "参数" };
                actions = actions.push(w_button_icon(
                    pal,
                    Btn::Secondary,
                    "sliders",
                    insp_label,
                    Some(Message::OpenInspectorDrawer),
                    is_focus(app, &FocusKey::OpenInspector),
                    32.0,
                    10.0,
                    13.0,
                    false,
                ));
            }
            actions = actions.push(w_button_icon(
                pal,
                Btn::Secondary,
                "plus",
                "新建",
                Some(Message::NewSession),
                is_focus(app, &FocusKey::TitleNew),
                32.0,
                12.0,
                13.0,
                false,
            ));
        }
        Page::Characters => {
            actions = actions.push(w_button_icon(
                pal,
                Btn::Secondary,
                "folder-plus",
                "新建角色",
                Some(Message::NewCharacterDialog),
                false,
                32.0,
                12.0,
                13.0,
                false,
            ));
        }
        Page::Projects => {
            actions = actions.push(w_button_icon(
                pal,
                Btn::Secondary,
                "folder-plus",
                "新建项目",
                Some(Message::ProjectNewDialog),
                false,
                32.0,
                12.0,
                13.0,
                false,
            ));
        }
        _ => {}
    }

    let bar = container(
        row![
            container(left).width(Fill).align_y(alignment::Vertical::Center),
            actions,
        ]
        .align_y(Alignment::Center),
    )
    .width(Fill)
    .height(Length::Fixed(size::PAGE_TITLE))
    .padding(Padding { top: 0.0, bottom: 0.0, left: pad_x, right: pad_x })
    .style(style::fill(pal.bg_surface));

    iced::widget::column![bar, hrule(pal)].width(Fill).into()
}

// ---------------------------------------------------------------------------
// 状态栏
// ---------------------------------------------------------------------------

/// 底部状态栏（高 28 + 顶部 1px 分隔线）。
pub fn status_bar(app: &App) -> Element<'_, Message> {
    let pal = app.pal;
    let now = Instant::now();
    let w = app.window_size.width;

    let left_text = if let Some(job) = &app.generating {
        let cur = (job.next_index.min(job.total().saturating_sub(1))) + 1;
        format!(
            "队列 1 项生成中 · 第 {} / {} 张 · {}",
            cur,
            job.total(),
            job.current_stage(now)
        )
    } else {
        format!(
            "{} 个项目 · {} 个角色 · 本地引擎就绪",
            app.projects.len(),
            app.characters.len()
        )
    };

    let (dot, engine) = if app.offline {
        (pal.warning, "引擎离线")
    } else {
        (pal.success, "引擎在线")
    };

    let mut right = Row::new().spacing(8).align_y(Alignment::Center);
    right = right
        .push(w_dot(dot, 6.0))
        .push(t(engine, 12.0, Weight::Medium, pal.text_secondary).line_height(1.2));
    if w >= 1120.0 {
        right = right
            .push(t("·", 12.0, Weight::Normal, pal.text_disabled))
            .push(t_mono("GPU 6.1 / 24 GB", 12.0, Weight::Normal, pal.text_muted).line_height(1.2));
    }
    right = right
        .push(t("·", 12.0, Weight::Normal, pal.text_disabled))
        .push(
            t(
                if app.is_dark() { "暗色主题" } else { "浅色主题" },
                12.0,
                Weight::Normal,
                pal.text_muted,
            )
            .line_height(1.2),
        );

    let bar = container(
        row![
            container(t(left_text, 12.0, Weight::Normal, pal.text_muted).line_height(1.2))
                .width(Fill)
                .align_y(alignment::Vertical::Center),
            right,
        ]
        .align_y(Alignment::Center),
    )
    .width(Fill)
    .height(Length::Fixed(size::STATUS_BAR))
    .padding(Padding { top: 0.0, bottom: 0.0, left: 12.0, right: 12.0 })
    .style(style::fill(pal.bg_surface));

    iced::widget::column![hrule(pal), bar].width(Fill).into()
}

// 保留 icon 背景 import 以便后续调整
#[allow(dead_code)]
fn _unused(_: Background) {}
