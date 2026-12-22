//! 非工作台页面：工作台概览、图片素材（角色库）、媒体素材、项目、任务中心与设置。

use iced::font::Weight;
use iced::widget::{button, container, row, scrollable, Column, Row, Space, Stack};
use iced::{alignment, Alignment, Border, Color, ContentFit, Fill, Length, Padding, Shadow};

use crate::app::*;
use crate::icons;
use crate::message::Message;
use crate::style::{self, Btn};
use crate::theme::{
    alpha, config_dir, fmt_elapsed, mix, mod_symbol, on_media, radius, Palette, ThemeMode,
};
use crate::ui::studio::ellipsize;
use crate::ui::widgets::*;

// ---------------------------------------------------------------------------
// 页面分发与通用容器
// ---------------------------------------------------------------------------

pub fn page<'a>(app: &'a App, page: Page) -> El<'a> {
    match page {
        Page::Home => home(app),
        Page::Studio => crate::ui::studio::studio(app),
        Page::Characters => characters(app),
        Page::CharacterDetail => character_detail(app),
        Page::Assets => assets(app),
        Page::Projects => projects(app),
        Page::ProjectDetail => project_detail(app),
        Page::TaskCreate => task_create(app),
        Page::TaskDetail => task_detail(app),
        Page::Jobs => jobs(app),
        Page::Settings => settings(app),
    }
}

fn page_pad(app: &App) -> f32 {
    if app.window_size.width >= 1200.0 { 24.0 } else { 16.0 }
}

fn root<'a>(app: &'a App, content: El<'a>) -> El<'a> {
    let pal = app.pal;
    let pad = page_pad(app);
    container(content)
        .width(Fill)
        .height(Fill)
        .padding(Padding { top: 18.0, bottom: 18.0, left: pad, right: pad })
        .style(style::fill(pal.bg_canvas))
        .into()
}

fn vscroll<'a>(pal: Palette, content: El<'a>) -> El<'a> {
    scrollable(content)
        .direction(style::vbar())
        .style(move |_, st| style::scroll_style(pal, st))
        .width(Fill)
        .height(Fill)
        .into()
}

fn card<'a>(pal: Palette, children: Vec<El<'a>>) -> El<'a> {
    container(Column::with_children(children).width(Fill).spacing(0))
        .width(Fill)
        .style(move |_| container::Style {
            background: Some(style::solid(pal.bg_surface)),
            border: style::bd(pal.border_default, 1.0, radius::MD),
            ..container::Style::default()
        })
        .clip(true)
        .into()
}

fn card_head<'a>(pal: Palette, title: &'a str, right: Option<El<'a>>) -> El<'a> {
    let mut r = Row::new().align_y(Alignment::Center).push(
        t(title, 13.0, Weight::Semibold, pal.text_primary).line_height(1.3),
    );
    r = r.push(hspring());
    if let Some(el) = right {
        r = r.push(el);
    }
    container(r).width(Fill).padding(Padding {
        top: 10.0,
        bottom: 10.0,
        left: 14.0,
        right: 10.0,
    })
    .into()
}

fn section<'a>(
    pal: Palette,
    icon_name: &'static str,
    title: &'a str,
    desc: Option<&'a str>,
    children: Vec<El<'a>>,
) -> El<'a> {
    let mut head = Column::new()
        .width(Fill)
        .spacing(2)
        .push(
            Row::new()
                .spacing(8)
                .align_y(Alignment::Center)
                .push(icons::icon(icon_name, 15.0, pal.text_secondary))
                .push(t(title, 13.5, Weight::Semibold, pal.text_primary).line_height(1.3)),
        );
    if let Some(d) = desc {
        head = head.push(t(d, 12.0, Weight::Normal, pal.text_muted).line_height(1.45));
    }
    let mut col = Column::new().width(Fill).spacing(0).push(
        container(head)
            .width(Fill)
            .padding(Padding { top: 12.0, bottom: 11.0, left: 14.0, right: 14.0 }),
    );
    col = col.push(hrule(pal));
    for c in children {
        col = col.push(c);
    }
    card(pal, vec![col.into()])
}

fn info_note<'a>(pal: Palette, icon_name: &'static str, text: &'a str, tone: Color, bg: Color) -> El<'a> {
    container(
        row![
            icons::icon(icon_name, 14.0, tone),
            hgap(7),
            container(t(text, 12.0, Weight::Normal, pal.text_primary).line_height(1.45)).width(Fill),
        ]
        .align_y(Alignment::Center)
        .width(Fill),
    )
    .width(Fill)
    .padding(Padding { top: 8.0, bottom: 8.0, left: 10.0, right: 10.0 })
    .style(move |_| container::Style {
        background: Some(style::solid(bg)),
        border: style::bd(mix(bg, tone, 0.42), 1.0, radius::SM),
        ..container::Style::default()
    })
    .into()
}

/// 简单的图标 + 标签 + 右侧附加控件的行内按钮（用于快捷入口）。
#[allow(dead_code)]
fn link_row<'a>(pal: Palette, icon_name: &'static str, label: &'a str, right: El<'a>, msg: Message) -> El<'a> {
    let content = row![
        icons::icon(icon_name, 15.0, pal.text_secondary),
        hgap(9),
        container(t(label, 13.0, Weight::Medium, pal.text_primary).line_height(1.35)).width(Fill),
        right,
        hgap(4),
        icons::icon("chevron-right", 14.0, pal.text_disabled),
    ]
    .align_y(Alignment::Center)
    .width(Fill)
    .padding(Padding { top: 0.0, bottom: 0.0, left: 12.0, right: 10.0 });
    button(content)
        .on_press(msg)
        .width(Fill)
        .height(Length::Fixed(40.0))
        .padding(0)
        .style(move |_, status| {
            use button::Status::*;
            button::Style {
                background: match status {
                    Hovered => Some(style::solid(pal.bg_hover)),
                    Pressed => Some(style::solid(pal.bg_active)),
                    _ => None,
                },
                text_color: pal.text_primary,
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: radius::SM.into(),
                },
                shadow: Shadow::default(),
                snap: true,
            }
        })
        .into()
}

// ---------------------------------------------------------------------------
// 工作台概览
// ---------------------------------------------------------------------------

#[allow(dead_code)]
fn stat_card<'a>(
    pal: Palette,
    icon_name: &'static str,
    value: String,
    label: &'a str,
    sub: String,
) -> El<'a> {
    let top = row![
        Column::new()
            .width(Fill)
            .spacing(1)
            .push(t_mono(value, 22.0, Weight::Medium, pal.text_primary).line_height(1.25))
            .push(t(label, 12.0, Weight::Normal, pal.text_secondary).line_height(1.35)),
        container(icons::icon(icon_name, 16.0, pal.text_muted))
            .width(Length::Fixed(30.0))
            .height(Length::Fixed(30.0))
            .center_x(Length::Fixed(30.0))
            .center_y(Length::Fixed(30.0))
            .style(move |_| container::Style {
                background: Some(style::solid(pal.bg_sunken)),
                border: style::bd(pal.border_subtle, 1.0, radius::SM),
                ..container::Style::default()
            }),
    ]
    .align_y(Alignment::Start)
    .width(Fill);
    container(
        Column::new()
            .width(Fill)
            .spacing(6)
            .push(top)
            .push(t(sub, 12.0, Weight::Normal, pal.text_muted).line_height(1.35)),
    )
    .width(Fill)
    .padding(Padding::new(13.0))
    .style(move |_| container::Style {
        background: Some(style::solid(pal.bg_surface)),
        border: style::bd(pal.border_default, 1.0, radius::MD),
        ..container::Style::default()
    })
    .into()
}

fn home<'a>(app: &'a App) -> El<'a> {
    let pal = app.pal;
    let win_w = app.window_size.width;

    let hero = container(
        Column::new()
            .width(Fill)
            .spacing(12)
            .push(
                Row::new()
                    .spacing(8)
                    .align_y(Alignment::Center)
                    .push(w_badge(pal, "MiniMax H3 Video · Image · Viggle Swap", pal.accent, pal.accent_subtle, Some("sparkles")))
                    .push(w_badge(pal, "本地 / AutoDL 算力无缝切换", pal.text_secondary, pal.bg_sunken, None)),
            )
            .push(t_ui("ShortsForge", 28.0, Weight::Semibold, pal.text_primary).line_height(1.2))
            .push(t("一站式 AI 视频与角色视觉创作工坊", 18.0, Weight::Medium, pal.text_secondary).line_height(1.35))
            .push(
                t(
                    "从角色形象生成、音频驱动人物演唱、视频人物替换（Viggle Remake Swap），到自动字幕烧录与动态水印合成——全流程协议驱动、队列自动顺序执行，让每一支 AI 视频都稳定可控。",
                    13.0,
                    Weight::Normal,
                    pal.text_secondary,
                )
                .line_height(1.6),
            )
            .push(vgap(2))
            .push(
                Row::new()
                    .spacing(10)
                    .align_y(Alignment::Center)
                    .push(w_button_icon(
                        pal,
                        Btn::Primary,
                        "play",
                        "创建视频任务",
                        Some(Message::ProjectPickerOpen),
                        false,
                        40.0,
                        16.0,
                        13.5,
                        false,
                    ))
                    .push(w_button_icon(
                        pal,
                        Btn::Secondary,
                        "folder-open",
                        format!("浏览项目（{}）", app.projects.len()),
                        Some(Message::Nav(Page::Projects)),
                        false,
                        40.0,
                        16.0,
                        13.5,
                        false,
                    )),
            ),
    )
    .width(Fill)
    .padding(Padding::new(24.0))
    .style(move |_| container::Style {
        background: Some(style::solid(pal.bg_surface)),
        border: style::bd(pal.border_default, 1.0, radius::LG),
        ..container::Style::default()
    });

    let caps: [(&'static str, &'static str, &'static str); 4] = [
        (
            "play",
            "音频驱动人物演唱",
            "基于 MiniMax H3 Ref2VA，多参考图锁定人物与场景，口型与原曲毫秒级同步；WhisperX 字幕对齐 + 8~30s 句尾分镜 + 0.4s 叠化无漂移拼接。",
        ),
        (
            "users",
            "视频人物替换（Viggle Swap）",
            "视觉模型自动识别源视频人物与出入场，支持最多 3 人映射（单人自动映射）与可选关键帧重绘增强，保留原动作、场景、光线与音轨。",
        ),
        (
            "sparkles",
            "MiniMax H3 Image 生图",
            "支持文生图、多图融合、人物一致性、换装、改姿势、换背景，内置官方 Prompt Skill 大模型扩写与预览多选入库。",
        ),
        (
            "sliders",
            "实时字幕、水印与快速重合成",
            "16:9 / 9:16 实时预览字幕样式与文字/图片动态反弹水印；支持单分镜独立重生成、字幕时间戳编辑防重叠与 3 秒快速重合成。",
        ),
    ];
    let cap_cols = if win_w >= 1240.0 { 2usize } else { 1usize };
    let mut cap_rows: Vec<El<'a>> = Vec::new();
    for chunk in caps.chunks(cap_cols) {
        let mut r = Row::new().width(Fill).spacing(12).align_y(Alignment::Start);
        for (icon, title, desc) in chunk {
            let card = container(
                Row::new()
                    .spacing(12)
                    .align_y(Alignment::Start)
                    .push(
                        container(icons::icon(icon, 18.0, pal.accent))
                            .width(Length::Fixed(36.0))
                            .height(Length::Fixed(36.0))
                            .center_x(Length::Fixed(36.0))
                            .center_y(Length::Fixed(36.0))
                            .style(move |_| container::Style {
                                background: Some(style::solid(pal.accent_subtle)),
                                border: style::bd(pal.accent_border, 1.0, radius::SM),
                                ..container::Style::default()
                            }),
                    )
                    .push(
                        Column::new()
                            .width(Fill)
                            .spacing(4)
                            .push(t(*title, 13.5, Weight::Semibold, pal.text_primary).line_height(1.3))
                            .push(t(*desc, 12.0, Weight::Normal, pal.text_muted).line_height(1.55)),
                    ),
            )
            .width(Fill)
            .padding(Padding::new(16.0))
            .style(move |_| container::Style {
                background: Some(style::solid(pal.bg_surface)),
                border: style::bd(pal.border_default, 1.0, radius::MD),
                ..container::Style::default()
            });
            r = r.push(container(card).width(Length::FillPortion(1)));
        }
        for _ in chunk.len()..cap_cols {
            r = r.push(Space::new().width(Length::FillPortion(1)));
        }
        cap_rows.push(r.into());
    }

    let singing = [
        ("01", "音频分析", "解码与节奏提取"),
        ("02", "字幕识别", "WhisperX 词级对齐"),
        ("03", "镜头拆解", "按乐句智能分段"),
        ("04", "逐段生成", "Ref2VA GPU 推理"),
        ("05", "合成烧录", "叠化 + 字幕 + 水印"),
    ];
    let replacement = [
        ("01", "视频分析", "视觉识别人物与帧段"),
        ("02", "人物映射", "确认角色与视觉提示词"),
        ("03", "关键帧增强", "可选 H3 Image 重绘"),
        ("04", "Swap 渲染", "Viggle Remake 换人成片"),
    ];
    let step_cols = if win_w >= 1040.0 { 5usize } else { 3usize };
    let make_steps = |steps: &[(&'static str, &'static str, &'static str)]| -> El<'a> {
        let mut rows: Vec<El<'a>> = Vec::new();
        for chunk in steps.chunks(step_cols) {
            let mut r = Row::new().width(Fill).spacing(10).align_y(Alignment::Start);
            for (step, name, desc) in chunk {
                let card = container(
                    Column::new()
                        .width(Fill)
                        .spacing(2)
                        .push(t_mono(*step, 12.0, Weight::Medium, pal.accent).line_height(1.2))
                        .push(t(*name, 12.5, Weight::Medium, pal.text_primary).line_height(1.3))
                        .push(t(*desc, 12.0, Weight::Normal, pal.text_muted).line_height(1.35)),
                )
                .width(Fill)
                .padding(Padding::new(10.0))
                .style(move |_| container::Style {
                    background: Some(style::solid(pal.bg_sunken)),
                    border: style::bd(pal.border_default, 1.0, radius::SM),
                    ..container::Style::default()
                });
                r = r.push(container(card).width(Length::FillPortion(1)));
            }
            for _ in chunk.len()..step_cols {
                r = r.push(Space::new().width(Length::FillPortion(1)));
            }
            rows.push(r.into());
        }
        Column::with_children(rows).width(Fill).spacing(10).into()
    };
    let pipeline = container(
        Column::new()
            .width(Fill)
            .spacing(12)
            .push(
                Row::new()
                    .spacing(8)
                    .align_y(Alignment::Center)
                    .push(icons::icon("clapperboard", 16.0, pal.accent))
                    .push(t("全自动视频生产流水线", 13.5, Weight::Semibold, pal.text_primary).line_height(1.3)),
            )
            .push(
                Column::new()
                    .width(Fill)
                    .spacing(8)
                    .push(
                        Row::new()
                            .spacing(6)
                            .align_y(Alignment::Center)
                            .push(icons::icon("layers", 14.0, pal.accent))
                            .push(t("音频驱动人物唱歌（Ref2VA）", 12.5, Weight::Medium, pal.text_primary).line_height(1.3)),
                    )
                    .push(make_steps(&singing)),
            )
            .push(hrule(pal))
            .push(
                Column::new()
                    .width(Fill)
                    .spacing(8)
                    .push(
                        Row::new()
                            .spacing(6)
                            .align_y(Alignment::Center)
                            .push(icons::icon("users", 14.0, pal.accent))
                            .push(t("视频人物替换（Viggle Remake Swap）", 12.5, Weight::Medium, pal.text_primary).line_height(1.3)),
                    )
                    .push(make_steps(&replacement)),
            ),
    )
    .width(Fill)
    .padding(Padding::new(18.0))
    .style(move |_| container::Style {
        background: Some(style::solid(pal.bg_surface)),
        border: style::bd(pal.border_default, 1.0, radius::MD),
        ..container::Style::default()
    });

    let content = Column::new()
        .width(Fill)
        .spacing(16)
        .push(hero)
        .push(
            Row::new()
                .width(Fill)
                .align_y(Alignment::Center)
                .push(t("核心创作能力", 14.0, Weight::Semibold, pal.text_primary).line_height(1.3))
                .push(hspring())
                .push(t("覆盖从素材准备到成片输出的完整链路", 12.0, Weight::Normal, pal.text_muted).line_height(1.3)),
        )
        .push(Column::with_children(cap_rows).width(Fill).spacing(12))
        .push(pipeline);
    root(app, vscroll(pal, content.into()))
}

// ---------------------------------------------------------------------------
// 图片素材（角色库）
// ---------------------------------------------------------------------------

fn characters<'a>(app: &'a App) -> El<'a> {
    let pal = app.pal;
    let win_w = app.window_size.width;
    if app.characters.is_empty() {
        return root(
            app,
            w_empty(
                pal,
                "users",
                "还没有角色",
                "创建角色并添加参考图，镜头生成将保持角色形象一致。",
                Some(w_button_icon(
                    pal,
                    Btn::Primary,
                    "folder-plus",
                    "新建角色",
                    Some(Message::NewCharacterDialog),
                    false,
                    36.0,
                    14.0,
                    13.0,
                    false,
                )),
            ),
        );
    }
    let avail = win_w - app.sidebar_width() - 80.0;
    let cols = ((avail / 230.0).floor() as usize).clamp(2, 6);
    let mut rows: Vec<El<'a>> = Vec::new();
    for chunk in app.characters.chunks(cols) {
        let mut r = Row::new().width(Fill).spacing(14).align_y(Alignment::Start);
        for c in chunk {
            let cid = c.id;
            let cover = c
                .groups
                .iter()
                .flat_map(|g| g.images.iter())
                .find(|i| i.is_primary)
                .or_else(|| c.groups.iter().flat_map(|g| g.images.iter()).next())
                .map(|i| i.key);
            let img_count: usize = c.groups.iter().map(|g| g.images.len()).sum();
            let cover_el: El<'a> = match cover {
                Some(key) => container(art(key, Fill, Length::Fixed(176.0), ContentFit::Cover))
                    .width(Fill)
                    .height(Length::Fixed(176.0))
                    .style(style::fill(pal.bg_sunken))
                    .clip(true)
                    .into(),
                None => container(
                    Column::new()
                        .spacing(4)
                        .align_x(Alignment::Center)
                        .push(icons::icon("image-plus", 24.0, pal.text_disabled))
                        .push(t("暂无参考图", 12.0, Weight::Normal, pal.text_disabled).line_height(1.3)),
                )
                .width(Fill)
                .height(Length::Fixed(176.0))
                .center_x(Fill)
                .center_y(Fill)
                .style(style::fill(pal.bg_sunken))
                .into(),
            };
            let archived_badge: El<'a> = if c.archived {
                w_badge(pal, "已归档", pal.text_secondary, pal.bg_sunken, None)
            } else {
                Space::new().width(0).height(0).into()
            };
            let over = container(row![archived_badge, hspring()])
                .width(Fill)
                .height(Length::Fixed(176.0))
                .padding(8)
                .align_y(alignment::Vertical::Top);
            let cover_stack = Stack::with_children(vec![cover_el, over.into()])
                .width(Fill)
                .height(Length::Fixed(176.0));
            let mut tags_row = Row::new().spacing(5).align_y(Alignment::Center).push(
                t(format!("{img_count} 张图"), 12.0, Weight::Normal, pal.text_muted).line_height(1.3),
            );
            for tag in c.tags.iter().take(2) {
                tags_row = tags_row.push(w_badge(pal, *tag, pal.text_secondary, pal.bg_sunken, None));
            }
            let content = Column::new()
                .width(Fill)
                .spacing(0)
                .push(cover_stack)
                .push(
                    container(
                        Column::new()
                            .width(Fill)
                            .spacing(3)
                            .push(t(c.name.clone(), 14.0, Weight::Semibold, pal.text_primary).line_height(1.3))
                            .push(
                                t(
                                    if c.description.is_empty() { "无描述".to_string() } else { ellipsize(&c.description, 24) },
                                    12.0,
                                    Weight::Normal,
                                    pal.text_muted,
                                )
                                .line_height(1.35),
                            )
                            .push(tags_row),
                    )
                    .width(Fill)
                    .padding(Padding { top: 9.0, bottom: 11.0, left: 11.0, right: 11.0 }),
                );
            let btn = button(content)
                .on_press(Message::OpenCharacter(cid))
                .width(Fill)
                .padding(0)
                .style(move |_, status| {
                    use button::Status::*;
                    let hovered = matches!(status, Hovered);
                    button::Style {
                        background: Some(style::solid(pal.bg_surface)),
                        text_color: pal.text_primary,
                        border: style::bd(if hovered { pal.accent } else { pal.border_default }, 1.0, radius::MD),
                        shadow: Shadow::default(),
                        snap: true,
                    }
                });
            r = r.push(container(btn).width(Length::FillPortion(1)));
        }
        for _ in chunk.len()..cols {
            r = r.push(Space::new().width(Length::FillPortion(1)));
        }
        rows.push(r.into());
    }
    let content = Column::with_children(rows).width(Fill).spacing(14);
    root(app, vscroll(pal, content.into()))
}

// ---------------------------------------------------------------------------
// 媒体素材（外部工具接口边界）
// ---------------------------------------------------------------------------

fn tool_card<'a>(pal: Palette, icon_name: &'static str, name: &'a str, role: &'a str, note: &'a str) -> El<'a> {
    let head = row![
        container(icons::icon(icon_name, 16.0, pal.text_secondary))
            .width(Length::Fixed(32.0))
            .height(Length::Fixed(32.0))
            .center_x(Length::Fixed(32.0))
            .center_y(Length::Fixed(32.0))
            .style(move |_| container::Style {
                background: Some(style::solid(pal.bg_sunken)),
                border: style::bd(pal.border_default, 1.0, radius::SM),
                ..container::Style::default()
            }),
        hgap(9),
        Column::new()
            .width(Fill)
            .spacing(1)
            .push(t(name, 13.0, Weight::Medium, pal.text_primary).line_height(1.3))
            .push(t(role, 12.0, Weight::Normal, pal.text_muted).line_height(1.35)),
        w_badge(pal, "接口占位", pal.info, pal.info_subtle, None),
    ]
    .align_y(Alignment::Center)
    .width(Fill);
    container(
        Column::new()
            .width(Fill)
            .spacing(7)
            .push(head)
            .push(t(note, 12.0, Weight::Normal, pal.text_secondary).line_height(1.5)),
    )
    .width(Fill)
    .padding(Padding::new(12.0))
    .style(move |_| container::Style {
        background: Some(style::solid(pal.bg_surface)),
        border: style::bd(pal.border_default, 1.0, radius::MD),
        ..container::Style::default()
    })
    .into()
}

fn assets<'a>(app: &'a App) -> El<'a> {
    let pal = app.pal;
    let win_w = app.window_size.width;

    let intro = info_note(
        pal,
        "info",
        "ShortsForge 只迁移 H3-Maker 自身的图片生成业务；视频合成、下载、转写与封装由外部工具承担，界面仅保留接口边界与占位。",
        pal.info,
        pal.info_subtle,
    );

    let empty = w_empty(
        pal,
        "film",
        "媒体素材尚未接入",
        "当前原型不生成真实视频或音频。完成外部工具接入后，成片、配音与字幕文件会出现在这里。",
        Some(
            row![
                w_button_icon(
                    pal,
                    Btn::Secondary,
                    "sparkles",
                    "前往图片生成",
                    Some(Message::Nav(Page::Studio)),
                    false,
                    34.0,
                    13.0,
                    12.5,
                    false,
                ),
                hgap(8),
                w_button_icon(
                    pal,
                    Btn::Ghost,
                    "keyboard",
                    "查看快捷键",
                    Some(Message::OpenShortcuts),
                    false,
                    34.0,
                    12.0,
                    12.5,
                    false,
                ),
            ]
            .align_y(Alignment::Center)
            .into(),
        ),
    );

    let tools = Column::new()
        .width(Fill)
        .spacing(10)
        .push(
            tool_card(
                pal,
                "film",
                "FFmpeg · 转码与封装",
                "将分镜序列封装为成片",
                "负责最终合成、裁剪、转码与格式转换。边界：接收分镜图序列与音轨路径，输出 MP4 文件。",
            ),
        )
        .push(
            tool_card(
                pal,
                "play",
                "Tela · 视频与配音合成",
                "把静态分镜变成动态片段",
                "负责镜头运动、转场与旁白合成。边界：提交项目分镜与配音文本，返回生成任务 ID。",
            ),
        )
        .push(
            tool_card(
                pal,
                "arrow-up-down",
                "DownloadFactory · 素材下载",
                "拉取远程视频与音频素材",
                "负责队列化下载与断点续传。边界：给定远程地址与保存目录，回调任务状态。",
            ),
        )
        .push(
            tool_card(
                pal,
                "layers",
                "WhisperX · 转写与对齐",
                "字幕时间戳与文本对齐",
                "负责语音转写和词级对齐。边界：上传音频并返回字幕分段，不参与图片生成流程。",
            ),
        );

    let main: El<'a> = if win_w >= 1180.0 {
        row![
            container(
                Column::new()
                    .width(Fill)
                    .push(
                        container(empty)
                            .width(Fill)
                            .height(Length::Fixed(360.0))
                            .style(move |_| container::Style {
                                background: Some(style::solid(pal.bg_surface)),
                                border: style::bd(pal.border_default, 1.0, radius::MD),
                                ..container::Style::default()
                            }),
                    ),
                )
                .width(Length::FillPortion(1)),
            hgap(12),
            container(tools).width(Length::FillPortion(1)),
        ]
        .width(Fill)
        .align_y(Alignment::Start)
        .into()
    } else {
        Column::new()
            .width(Fill)
            .spacing(12)
            .push(
                container(empty)
                    .width(Fill)
                    .height(Length::Fixed(300.0))
                    .style(move |_| container::Style {
                        background: Some(style::solid(pal.bg_surface)),
                        border: style::bd(pal.border_default, 1.0, radius::MD),
                        ..container::Style::default()
                    }),
            )
            .push(tools)
            .into()
    };

    let body = Column::new().width(Fill).spacing(12).push(intro).push(main);
    root(app, vscroll(pal, body.into()))
}

// ---------------------------------------------------------------------------
// 项目
// ---------------------------------------------------------------------------

#[allow(dead_code)]
fn project_row<'a>(
    pal: Palette,
    cover: &'static str,
    title: &'a str,
    desc: &'a str,
    tags: Vec<(&'a str, &'a str)>,
    state: String,
    tone: Color,
    tone_bg: Color,
) -> El<'a> {
    let mut meta_row = Row::new().spacing(8).align_y(Alignment::Center);
    for (i, (label, value)) in tags.iter().enumerate() {
        if i > 0 {
            meta_row = meta_row.push(t("·", 12.0, Weight::Normal, pal.text_disabled));
        }
        meta_row = meta_row.push(t(*label, 12.0, Weight::Normal, pal.text_muted).line_height(1.3));
        meta_row = meta_row.push(t_mono(*value, 12.0, Weight::Medium, pal.text_secondary).line_height(1.3));
    }
    meta_row = meta_row.push(hgap(4));
    meta_row = meta_row.push(w_badge(pal, state, tone, tone_bg, None));

    let cover_el: El<'a> = container(art(cover, Length::Fixed(156.0), Length::Fixed(96.0), ContentFit::Cover))
        .width(Length::Fixed(156.0))
        .height(Length::Fixed(96.0))
        .style(style::fill(pal.bg_sunken))
        .clip(true)
        .into();

    let content = row![
        cover_el,
        hgap(13),
        Column::new()
            .width(Fill)
            .spacing(4)
            .push(
                t(title, 14.0, Weight::Semibold, pal.text_primary)
                    .line_height(1.3)
                    .wrapping(iced::widget::text::Wrapping::None),
            )
            .push(t(desc, 12.5, Weight::Normal, pal.text_secondary).line_height(1.5))
            .push(vgap(2))
            .push(meta_row),
        hgap(12),
        w_button_icon(
            pal,
            Btn::Secondary,
            "sparkles",
            "去图片生成",
            Some(Message::Nav(Page::Studio)),
            false,
            32.0,
            12.0,
            12.5,
            false,
        ),
    ]
    .align_y(Alignment::Center)
    .width(Fill)
    .padding(Padding::new(12.0));

    container(content)
        .width(Fill)
        .style(move |_| container::Style {
            background: Some(style::solid(pal.bg_surface)),
            border: style::bd(pal.border_default, 1.0, radius::MD),
            ..container::Style::default()
        })
        .clip(true)
        .into()
}

fn projects<'a>(app: &'a App) -> El<'a> {
    let pal = app.pal;
    let win_w = app.window_size.width;
    if app.projects.is_empty() {
        return root(
            app,
            w_empty(
                pal,
                "clapperboard",
                "还没有项目",
                "创建项目后，可在项目下新建视频制作任务，管理参考图、音频与生成参数。",
                Some(w_button_icon(
                    pal,
                    Btn::Primary,
                    "folder-plus",
                    "新建项目",
                    Some(Message::ProjectNewDialog),
                    false,
                    36.0,
                    14.0,
                    13.0,
                    false,
                )),
            ),
        );
    }
    let avail = win_w - app.sidebar_width() - 80.0;
    let cols = ((avail / 260.0).floor() as usize).clamp(1, 4);
    let mut rows: Vec<El<'a>> = Vec::new();
    for chunk in app.projects.chunks(cols) {
        let mut r = Row::new().width(Fill).spacing(14).align_y(Alignment::Start);
        for p in chunk {
            let pid = p.id;
            let content = Column::new()
                .width(Fill)
                .spacing(0)
                .push(
                    container(art(p.cover_key, Fill, Length::Fixed(158.0), ContentFit::Cover))
                        .width(Fill)
                        .height(Length::Fixed(158.0))
                        .style(style::fill(pal.bg_sunken))
                        .clip(true),
                )
                .push(
                    container(
                        Column::new()
                            .width(Fill)
                            .spacing(4)
                            .push(t(p.name.clone(), 14.0, Weight::Semibold, pal.text_primary).line_height(1.3))
                            .push(
                                t(
                                    if p.description.is_empty() { "无描述".to_string() } else { ellipsize(&p.description, 34) },
                                    12.0,
                                    Weight::Normal,
                                    pal.text_muted,
                                )
                                .line_height(1.4),
                            )
                            .push(
                                Row::new()
                                    .width(Fill)
                                    .align_y(Alignment::Center)
                                    .push(t(format!("{} 个任务", p.tasks.len()), 12.0, Weight::Normal, pal.text_muted).line_height(1.3))
                                    .push(hspring())
                                    .push(t(p.updated, 12.0, Weight::Normal, pal.text_disabled).line_height(1.3)),
                            ),
                    )
                    .width(Fill)
                    .padding(Padding { top: 10.0, bottom: 12.0, left: 12.0, right: 12.0 }),
                );
            let btn = button(content)
                .on_press(Message::ProjectOpen(pid))
                .width(Fill)
                .padding(0)
                .style(move |_, status| {
                    use button::Status::*;
                    let hovered = matches!(status, Hovered);
                    button::Style {
                        background: Some(style::solid(pal.bg_surface)),
                        text_color: pal.text_primary,
                        border: style::bd(if hovered { pal.accent } else { pal.border_default }, 1.0, radius::MD),
                        shadow: Shadow::default(),
                        snap: true,
                    }
                });
            r = r.push(container(btn).width(Length::FillPortion(1)));
        }
        for _ in chunk.len()..cols {
            r = r.push(Space::new().width(Length::FillPortion(1)));
        }
        rows.push(r.into());
    }
    let content = Column::with_children(rows).width(Fill).spacing(14);
    root(app, vscroll(pal, content.into()))
}

// ---------------------------------------------------------------------------
// 任务中心
// ---------------------------------------------------------------------------

fn table_cell<'a>(content: El<'a>, w: Option<f32>, h: f32) -> El<'a> {
    let c = container(content)
        .padding(Padding { top: 0.0, bottom: 0.0, left: 10.0, right: 8.0 })
        .height(Length::Fixed(h))
        .align_y(alignment::Vertical::Center);
    match w {
        Some(w) => c.width(Length::Fixed(w)).into(),
        None => c.width(Fill).into(),
    }
}

fn stat_pill<'a>(pal: Palette, label: &'a str, value: String, tone: Color) -> El<'a> {
    container(
        row![
            t(label, 12.0, Weight::Normal, pal.text_muted).line_height(1.3),
            hgap(6),
            t_mono(value, 12.5, Weight::Medium, tone).line_height(1.3),
        ]
        .align_y(Alignment::Center),
    )
    .padding(Padding { top: 6.0, bottom: 6.0, left: 11.0, right: 11.0 })
    .style(move |_| container::Style {
        background: Some(style::solid(pal.bg_surface)),
        border: style::bd(pal.border_default, 1.0, radius::SM),
        ..container::Style::default()
    })
    .into()
}

fn jobs<'a>(app: &'a App) -> El<'a> {
    let pal = app.pal;
    let now = std::time::Instant::now();

    const ROW_H: f32 = 52.0;
    const HEAD_H: f32 = 34.0;
    const W_KIND: f32 = 80.0;
    const W_TIME: f32 = 104.0;
    const W_RES: f32 = 88.0;
    const W_STATE: f32 = 92.0;
    const W_ARCH: f32 = 66.0;
    const W_ACT: f32 = 96.0;

    let total_sessions = app.sessions.len();
    let total_done: usize = app.sessions.iter().map(|s| s.done_count()).sum();
    let total_failed: usize = app.sessions.iter().map(|s| s.failed_count()).sum();
    let total_archived: usize = app.sessions.iter().map(|s| s.archived_count()).sum();

    let stats = row![
        stat_pill(pal, "会话", format!("{total_sessions}"), pal.text_primary),
        hgap(8),
        stat_pill(pal, "已生成结果", format!("{total_done} 张"), pal.text_primary),
        hgap(8),
        stat_pill(
            pal,
            "失败",
            format!("{total_failed} 张"),
            if total_failed > 0 { pal.danger } else { pal.text_secondary },
        ),
        hgap(8),
        stat_pill(pal, "已入库", format!("{total_archived} 张"), pal.success),
        hspring(),
        {
            let status: El<'a> = if app.offline {
                row![
                    icons::icon("wifi-off", 14.0, pal.danger),
                    hgap(6),
                    t("引擎离线 · 无法提交新任务", 12.0, Weight::Medium, pal.danger).line_height(1.3),
                ]
                .align_y(Alignment::Center)
                .into()
            } else if app.generating.is_some() {
                row![
                    icons::icon("sparkles", 14.0, pal.accent),
                    hgap(6),
                    t("队列中有 1 项任务正在生成", 12.0, Weight::Medium, pal.accent).line_height(1.3),
                ]
                .align_y(Alignment::Center)
                .into()
            } else {
                row![
                    w_dot(pal.success, 6.0),
                    hgap(6),
                    t("队列空闲 · 引擎在线", 12.0, Weight::Normal, pal.text_muted).line_height(1.3),
                ]
                .align_y(Alignment::Center)
                .into()
            };
            status
        },
    ]
    .align_y(Alignment::Center)
    .width(Fill);

    // ---- 表头 ----
    let head_cell = |label: &'a str, w: Option<f32>| -> El<'a> {
        table_cell(
            t(label, 12.0, Weight::Medium, pal.text_muted).line_height(1.3).into(),
            w,
            HEAD_H,
        )
    };
    let header = container(
        row![
            head_cell("会话", None),
            head_cell("类型", Some(W_KIND)),
            head_cell("时间", Some(W_TIME)),
            head_cell("结果", Some(W_RES)),
            head_cell("状态", Some(W_STATE)),
            head_cell("已入库", Some(W_ARCH)),
            head_cell("操作", Some(W_ACT)),
        ]
        .width(Fill)
        .align_y(Alignment::Center),
    )
    .width(Fill)
    .style(style::fill(pal.bg_sunken));

    // ---- 数据行 ----
    let mut rows: Vec<El<'a>> = Vec::new();
    let mut row_index = 0usize;
    let push_row = |row_el: El<'a>, rows: &mut Vec<El<'a>>, idx: &mut usize| {
        if *idx > 0 {
            rows.push(hrule(pal));
        }
        rows.push(row_el);
        *idx += 1;
    };

    // 进行中的任务排在最前
    if let Some(job) = app.generating.as_ref() {
        let sess = app.session(job.session_id);
        let title = sess
            .map(|s| s.title.clone())
            .unwrap_or_else(|| "进行中的生成任务".into());
        let kind = sess
            .map(|s| if s.refs.is_empty() { "文生图" } else { "参考图" })
            .unwrap_or("—");
        let total = job.total().max(1);
        let cur = (job.next_index.min(total - 1)) + 1;
        let elapsed = fmt_elapsed(job.elapsed_ms(now) as u128);
        let stage = job.current_stage(now);
        let jid = job.session_id;
        let is_active = app.studio.active_session == jid;
        let row_el: El<'a> = container(
            row![
                table_cell(
                    button(
                        container(
                            Column::new()
                                .spacing(1)
                                .push(
                                    t(title, 12.5, Weight::Medium, pal.text_primary)
                                        .line_height(1.3)
                                        .wrapping(iced::widget::text::Wrapping::None),
                                )
                                .push(
                                    t(
                                        format!("第 {cur} / {total} 张 · 已用时 {elapsed} · 阶段：{stage}"),
                                        12.0,
                                        Weight::Normal,
                                        pal.accent,
                                    )
                                    .line_height(1.3)
                                    .wrapping(iced::widget::text::Wrapping::None),
                                ),
                        )
                        .width(Fill)
                        .height(Fill)
                        .align_y(alignment::Vertical::Center)
                        .padding(Padding { top: 0.0, bottom: 0.0, left: 0.0, right: 8.0 }),
                    )
                    .on_press(Message::SelectSession(jid))
                    .width(Fill)
                    .height(Length::Fixed(ROW_H))
                    .padding(Padding { top: 0.0, bottom: 0.0, left: 10.0, right: 8.0 })
                    .style(move |_, status| {
                        use button::Status::*;
                        button::Style {
                            background: match status {
                                Hovered => Some(style::solid(mix(pal.accent_subtle, pal.accent, 0.08))),
                                Pressed => Some(style::solid(pal.bg_active)),
                                _ => Some(style::solid(alpha(pal.accent, if pal.dark { 0.06 } else { 0.04 }))),
                            },
                            text_color: pal.text_primary,
                            border: Border::default(),
                            shadow: Shadow::default(),
                            snap: true,
                        }
                    })
                    .into(),
                    None,
                    ROW_H,
                ),
                table_cell(t(kind, 12.0, Weight::Normal, pal.text_secondary).line_height(1.3).into(), Some(W_KIND), ROW_H),
                table_cell(
                    t_mono("进行中", 12.0, Weight::Normal, pal.accent).line_height(1.3).into(),
                    Some(W_TIME),
                    ROW_H,
                ),
                table_cell(
                    t_mono(format!("{total} 张"), 12.0, Weight::Medium, pal.text_primary).line_height(1.3).into(),
                    Some(W_RES),
                    ROW_H,
                ),
                table_cell(
                    w_badge(pal, "生成中", pal.accent, pal.accent_subtle, Some("sparkles")),
                    Some(W_STATE),
                    ROW_H,
                ),
                table_cell(t_mono("—", 12.0, Weight::Normal, pal.text_disabled).line_height(1.3).into(), Some(W_ARCH), ROW_H),
                table_cell(
                    if is_active {
                        w_button(
                            pal,
                            Btn::Danger,
                            "取消生成",
                            Some(Message::CancelGenerate),
                            false,
                            26.0,
                            8.0,
                            11.5,
                            false,
                        )
                    } else {
                        w_button(
                            pal,
                            Btn::Ghost,
                            "查看",
                            Some(Message::SelectSession(jid)),
                            false,
                            26.0,
                            8.0,
                            12.0,
                            false,
                        )
                    },
                    Some(W_ACT),
                    ROW_H,
                ),
            ]
            .width(Fill)
            .align_y(Alignment::Center),
        )
        .width(Fill)
        .style(style::fill(pal.bg_surface))
        .into();
        push_row(row_el, &mut rows, &mut row_index);
    }

    for s in &app.sessions {
        let sid = s.id;
        let failed = s.failed_count();
        let done = s.done_count();
        let archived = s.archived_count();
        let total = s.tiles.len();

        let (state_label, state_fg, state_bg) = if failed > 0 {
            ("部分失败".to_string(), pal.warning, pal.warning_subtle)
        } else if total == 0 {
            ("无结果".to_string(), pal.text_secondary, pal.bg_sunken)
        } else if done > 0 && archived == done {
            ("全部已入库".to_string(), pal.success, pal.success_subtle)
        } else {
            ("已完成".to_string(), pal.text_secondary, pal.bg_sunken)
        };
        let kind = if s.refs.is_empty() { "文生图" } else { "参考图" };
        let time = format!("{} {}", s.day.label(), s.time);
        let res = if failed > 0 {
            format!("{done} / {}", done + failed)
        } else {
            format!("{done} 张")
        };
        let arch = if done > 0 {
            format!("{archived} / {done}")
        } else {
            "—".to_string()
        };

        let title_col: El<'a> = button(
            container(
                Column::new()
                    .spacing(1)
                    .push(
                        t(&s.title, 12.5, Weight::Medium, pal.text_primary)
                            .line_height(1.3)
                            .wrapping(iced::widget::text::Wrapping::None),
                    )
                    .push(
                        t(ellipsize(&s.brief_text(), 34), 12.0, Weight::Normal, pal.text_muted)
                            .line_height(1.3)
                            .wrapping(iced::widget::text::Wrapping::None),
                    ),
            )
            .width(Fill)
            .height(Fill)
            .align_y(alignment::Vertical::Center)
            .padding(Padding { top: 0.0, bottom: 0.0, left: 0.0, right: 8.0 }),
        )
        .on_press(Message::SelectSession(sid))
        .width(Fill)
        .height(Length::Fixed(ROW_H))
        .padding(Padding { top: 0.0, bottom: 0.0, left: 10.0, right: 8.0 })
        .style(move |_, status| {
            use button::Status::*;
            button::Style {
                background: match status {
                    Hovered => Some(style::solid(pal.bg_hover)),
                    Pressed => Some(style::solid(pal.bg_active)),
                    _ => None,
                },
                text_color: pal.text_primary,
                border: Border::default(),
                shadow: Shadow::default(),
                snap: true,
            }
        })
        .into();

        let row_el: El<'a> = container(
            row![
                title_col,
                table_cell(t(kind, 12.0, Weight::Normal, pal.text_secondary).line_height(1.3).into(), Some(W_KIND), ROW_H),
                table_cell(
                    t_mono(time, 12.0, Weight::Normal, pal.text_secondary)
                        .line_height(1.3)
                        .wrapping(iced::widget::text::Wrapping::None)
                        .into(),
                    Some(W_TIME),
                    ROW_H,
                ),
                table_cell(t_mono(res, 12.0, Weight::Medium, if failed > 0 { pal.warning } else { pal.text_primary }).line_height(1.3).into(), Some(W_RES), ROW_H),
                table_cell(w_badge(pal, state_label, state_fg, state_bg, None), Some(W_STATE), ROW_H),
                table_cell(t_mono(arch, 12.0, Weight::Normal, pal.text_secondary).line_height(1.3).into(), Some(W_ARCH), ROW_H),
                table_cell(
                    w_button(
                        pal,
                        Btn::Ghost,
                        "查看",
                        Some(Message::SelectSession(sid)),
                        false,
                        26.0,
                        8.0,
                        12.0,
                        false,
                    ),
                    Some(W_ACT),
                    ROW_H,
                ),
            ]
            .width(Fill)
            .align_y(Alignment::Center),
        )
        .width(Fill)
        .style(style::fill(pal.bg_surface))
        .into();
        push_row(row_el, &mut rows, &mut row_index);
    }

    let table = card(
        pal,
        vec![
            header.into(),
            hrule(pal),
            Column::with_children(rows).width(Fill).into(),
        ],
    );

    let footer = container(
        row![
            icons::icon("info", 13.0, pal.text_disabled),
            hgap(6),
            container(
                t(
                    "失败的单张可在画布中重试；取消后远端任务可能继续执行，本地等待会立即停止。真实引擎接入后，此处展示远程任务状态与请求 ID。",
                    12.0,
                    Weight::Normal,
                    pal.text_muted,
                )
                .line_height(1.45),
            )
            .width(Fill),
            hgap(10),
            w_button_icon(
                pal,
                Btn::Ghost,
                "archive",
                "查看已入库图片",
                Some(Message::Nav(Page::Characters)),
                false,
                28.0,
                8.0,
                12.0,
                false,
            ),
        ]
        .align_y(Alignment::Center)
        .width(Fill),
    )
    .width(Fill)
    .padding(Padding { top: 2.0, bottom: 0.0, left: 2.0, right: 2.0 });

    let body = Column::new()
        .width(Fill)
        .spacing(12)
        .push(stats)
        .push(table)
        .push(footer);

    root(app, vscroll(pal, body.into()))
}

// ---------------------------------------------------------------------------
// 设置
// ---------------------------------------------------------------------------

fn setting_row<'a>(
    pal: Palette,
    label: &'a str,
    desc: String,
    control: El<'a>,
    last: bool,
) -> El<'a> {
    let content = row![
        Column::new()
            .width(Fill)
            .spacing(2)
            .push(t(label, 13.0, Weight::Medium, pal.text_primary).line_height(1.35))
            .push(t(desc, 12.0, Weight::Normal, pal.text_muted).line_height(1.45)),
        hgap(16),
        container(control).align_y(alignment::Vertical::Center),
    ]
    .align_y(Alignment::Center)
    .width(Fill)
    .padding(Padding { top: 11.0, bottom: 11.0, left: 14.0, right: 14.0 });
    let mut col = Column::new().width(Fill).push(content);
    if !last {
        col = col.push(hrule(pal));
    }
    col.into()
}

fn key_line<'a>(pal: Palette, label: &'a str, keys: El<'a>) -> El<'a> {
    container(
        row![
            container(t(label, 12.5, Weight::Normal, pal.text_secondary).line_height(1.35)).width(Fill),
            keys,
        ]
        .align_y(Alignment::Center)
        .width(Fill),
    )
    .width(Fill)
    .padding(Padding { top: 5.0, bottom: 5.0, left: 12.0, right: 12.0 })
    .into()
}

fn settings<'a>(app: &'a App) -> El<'a> {
    let pal = app.pal;
    let m = mod_symbol();
    let win_w = app.window_size.width;
    let per_img = fmt_elapsed(app.per_image_ms as u128);

    // ---- 外观 ----
    let mut theme_segs: Vec<El<'a>> = Vec::new();
    for (mode, label) in [
        (ThemeMode::System, "跟随系统"),
        (ThemeMode::Light, "浅色"),
        (ThemeMode::Dark, "深色"),
    ] {
        theme_segs.push(w_segment(
            pal,
            label,
            app.config.theme == mode,
            false,
            Message::SetThemeMode(mode),
            28.0,
            12.0,
            12.5,
        ));
    }
    let theme_bar = w_segment_bar(pal, theme_segs, 28.0);

    let appearance = section(
        pal,
        "sun",
        "外观",
        Some("选择明暗主题与动效偏好，修改即时生效并保存到本地配置。"),
        vec![
            setting_row(
                pal,
                "主题",
                "Night Bench 深色石墨适合夜间；Day Bench 浅色冷纸面适合白天与强光环境。".into(),
                theme_bar,
                false,
            ),
            setting_row(
                pal,
                "减少动效",
                "关闭瓦片淡入、上移与进度过渡，仅保留必要的状态切换。".into(),
                w_switch(
                    pal,
                    app.config.reduced_motion,
                    Message::ToggleReducedMotion,
                    false,
                ),
                false,
            ),
            setting_row(
                pal,
                "折叠左侧导航",
                "折叠为 60px 图标栏；窗口宽度小于 1024px 时会自动折叠，与此开关无关。".into(),
                w_switch(
                    pal,
                    app.config.sidebar_collapsed,
                    Message::SidebarToggle,
                    false,
                ),
                true,
            ),
        ],
    );

    // ---- 引擎连接 ----
    let (dot_color, engine_label, engine_color) = if app.offline {
        (pal.danger, "离线", pal.danger)
    } else {
        (pal.success, "在线", pal.success)
    };
    let engine_control: El<'a> = row![
        w_dot(dot_color, 7.0),
        hgap(6),
        t(engine_label, 12.5, Weight::Medium, engine_color).line_height(1.3),
        hgap(10),
        w_button_icon(
            pal,
            Btn::Secondary,
            "refresh-cw",
            "检查连接",
            Some(Message::CheckConnection),
            false,
            30.0,
            11.0,
            12.0,
            false,
        ),
    ]
    .align_y(Alignment::Center)
    .into();

    let mut engine_children: Vec<El<'a>> = vec![
        setting_row(
            pal,
            "连接状态",
            format!("模拟引擎 · 每张约 {per_img}。离线时禁用生成与保存，已填写内容会保留，恢复后可继续。"),
            engine_control,
            false,
        ),
        setting_row(
            pal,
            "离线模拟",
            "用于验证离线提示条、禁用态与恢复路径；也可从命令面板或状态栏触发。".into(),
            w_switch(pal, app.offline, Message::SetOffline(!app.offline), false),
            !app.offline,
        ),
    ];
    if app.offline {
        engine_children.push(hrule(pal));
        engine_children.push(
            container(info_note(
                pal,
                "wifi-off",
                "引擎当前离线：生成按钮与保存提交已禁用；点击「检查连接」或关闭「离线模拟」即可恢复。",
                pal.danger,
                pal.danger_subtle,
            ))
            .width(Fill)
            .padding(Padding::new(14.0))
            .into(),
        );
    }
    let engine = section(
        pal,
        "zap",
        "引擎连接",
        Some("本地模拟引擎负责生成、扩写与入库；真实引擎接入时替换为服务健康检查。"),
        engine_children,
    );

    // ---- 模拟与演示 ----
    let demo_ops = container(
        row![
            container(
                t(
                    "故障注入只影响下一次对应动作并自动关闭，用于验证失败、重试与恢复路径。",
                    12.0,
                    Weight::Normal,
                    pal.text_muted,
                )
                .line_height(1.45),
            )
            .width(Fill),
            hgap(12),
            w_button_icon(
                pal,
                Btn::Secondary,
                "rotate-ccw",
                "恢复默认设置",
                Some(Message::SettingsReset),
                false,
                32.0,
                12.0,
                12.5,
                false,
            ),
        ]
        .align_y(Alignment::Center)
        .width(Fill)
        .padding(Padding { top: 11.0, bottom: 11.0, left: 14.0, right: 14.0 }),
    )
    .width(Fill);

    let demo = section(
        pal,
        "sliders",
        "模拟与演示",
        Some("构造确定的异步结果与失败路径，便于检查加载、错误、重试与取消状态。"),
        vec![
            setting_row(
                pal,
                "保存失败一次",
                "下一次保存模拟失败并自动关闭开关；保存对话框保留所选并显示内联错误与重试。".into(),
                w_switch(pal, app.fail_save_once, Message::ToggleFailSaveOnce, false),
                false,
            ),
            setting_row(
                pal,
                "AI 扩写失败一次",
                "下一次扩写模拟失败并自动关闭开关；已有提示词不会被覆盖，可点击重试。".into(),
                w_switch(pal, app.fail_expand_once, Message::ToggleFailExpandOnce, false),
                false,
            ),
            setting_row(
                pal,
                "瓦片生成失败一次",
                "下一批生成中随机 1 张瓦片模拟超时失败；其余图片正常完成，失败瓦片可单独重试。".into(),
                w_switch(pal, app.fail_tile_once, Message::ToggleFailTileOnce, false),
                true,
            ),
            demo_ops.into(),
        ],
    );

    // ---- 配置存储 ----
    let cfg_dir = config_dir().display().to_string();
    let cfg_file = config_dir().join("config.json").display().to_string();
    let storage_body = Column::new()
        .width(Fill)
        .spacing(10)
        .padding(Padding::new(14.0))
        .push(
            Column::new()
                .width(Fill)
                .spacing(3)
                .push(t("配置文件", 12.0, Weight::Medium, pal.text_secondary).line_height(1.3))
                .push(
                    t(cfg_file, 12.0, Weight::Normal, pal.text_primary)
                        .line_height(1.4)
                        .wrapping(iced::widget::text::Wrapping::None),
                )
                .push(
                    t_mono(cfg_dir, 12.0, Weight::Normal, pal.text_muted)
                        .line_height(1.4)
                        .wrapping(iced::widget::text::Wrapping::None),
                ),
        )
        .push(hrule(pal))
        .push(
            t("修改后会立即写入本地配置；首次启动默认跟随系统外观。", 12.0, Weight::Normal, pal.text_muted)
                .line_height(1.4),
        );
    let storage = section(
        pal,
        "folder",
        "配置存储",
        Some("主题、减少动效与侧栏折叠状态保存在本地配置文件中。"),
        vec![storage_body.into()],
    );

    let left_col = Column::new()
        .width(Fill)
        .spacing(10)
        .push(appearance)
        .push(engine)
        .push(demo)
        .push(storage);

    // ---- 右侧辅助列 ----
    let shortcuts = card(
        pal,
        vec![
            card_head(
                pal,
                "快捷键摘要",
                Some(w_kbd("?", pal)),
            ),
            hrule(pal),
            container(
                Column::new()
                    .width(Fill)
                    .spacing(1)
                    .padding(Padding { top: 6.0, bottom: 6.0, left: 0.0, right: 0.0 })
                    .push(key_line(pal, "命令面板", w_kbd(format!("{m}K"), pal)))
                    .push(key_line(pal, "折叠 / 展开导航", w_kbd(format!("{m}B"), pal)))
                    .push(key_line(pal, "新建生成会话", w_kbd(format!("{m}N"), pal)))
                    .push(key_line(pal, "提交生成", w_kbd(format!("{m}↵"), pal)))
                    .push(key_line(pal, "保存所选", w_kbd(format!("{m}S"), pal)))
                    .push(key_line(pal, "关闭上一层", w_kbd("Esc", pal))),
            )
            .width(Fill)
            .into(),
            hrule(pal),
            container(
                w_button_icon(
                    pal,
                    Btn::Ghost,
                    "keyboard",
                    "查看全部快捷键",
                    Some(Message::OpenShortcuts),
                    false,
                    30.0,
                    8.0,
                    12.0,
                    true,
                ),
            )
            .width(Fill)
            .padding(Padding { top: 4.0, bottom: 4.0, left: 4.0, right: 4.0 })
            .into(),
        ],
    );

    let about = card(
        pal,
        vec![
            container(
                Column::new()
                    .width(Fill)
                    .spacing(8)
                    .push(
                        row![
                            container(icons::icon("logo", 20.0, pal.accent))
                                .width(Length::Fixed(32.0))
                                .height(Length::Fixed(32.0))
                                .center_x(Length::Fixed(32.0))
                                .center_y(Length::Fixed(32.0))
                                .style(move |_| container::Style {
                                    background: Some(style::solid(pal.accent_subtle)),
                                    border: style::bd(pal.accent_border, 1.0, radius::SM),
                                    ..container::Style::default()
                                }),
                            hgap(9),
                            Column::new()
                                .width(Fill)
                                .spacing(1)
                                .push(t_ui("ShortsForge", 15.0, Weight::Semibold, pal.text_primary))
                                .push(t("短剧与短视频创作工作台", 12.0, Weight::Normal, pal.text_muted).line_height(1.35)),
                            w_badge(pal, "v0.1.0", pal.text_secondary, pal.bg_sunken, None),
                        ]
                        .align_y(Alignment::Center)
                        .width(Fill),
                    )
                    .push(
                        t(
                            "使用 Rust 与 iced 0.14 原生渲染，业务语义与 H3-Maker 保持一致：参考图最多 4 张、生成数量 1–4、尺寸预设与快捷场景同源，扩写结果只填入文本域不自动提交。",
                            12.0,
                            Weight::Normal,
                            pal.text_secondary,
                        )
                        .line_height(1.55),
                    )
                    .push(hrule(pal))
                    .push(
                        t(
                            "外部工具边界：Tela（视频合成）、DownloadFactory（下载）、WhisperX（转写）、FFmpeg（封装）仅保留接口说明，不在原型内实现。",
                            12.0,
                            Weight::Normal,
                            pal.text_muted,
                        )
                        .line_height(1.5),
                    ),
            )
            .width(Fill)
            .padding(Padding::new(14.0))
            .into(),
        ],
    );

    let right_col = Column::new()
        .width(Fill)
        .spacing(10)
        .push(shortcuts)
        .push(about);

    let body: El<'a> = if win_w >= 1180.0 {
        let right_w = if win_w >= 1360.0 { 304.0 } else { 272.0 };
        row![
            container(left_col).width(Fill),
            hgap(12),
            container(right_col).width(Length::Fixed(right_w)),
        ]
        .width(Fill)
        .align_y(Alignment::Start)
        .into()
    } else {
        Column::new()
            .width(Fill)
            .spacing(10)
            .push(left_col)
            .push(right_col)
            .into()
    };

    root(app, vscroll(pal, body))
}


// ---------------------------------------------------------------------------
// H3-Maker 对齐：图片素材 · 角色详情（参考图分组 / 主图 / 上传 / 生成入口）
// ---------------------------------------------------------------------------

fn char_image_section<'a>(
    app: &'a App,
    cid: u64,
    title: String,
    group_id: u64,
    images: &'a [crate::model::LibImage],
    cols: usize,
) -> El<'a> {
    let pal = app.pal;
    let ungrouped = group_id == 0;
    let mut head = Row::new()
        .width(Fill)
        .spacing(8)
        .align_y(Alignment::Center)
        .push(icons::icon(if ungrouped { "image" } else { "folder" }, 14.0, pal.text_muted))
        .push(t(title, 13.5, Weight::Semibold, pal.text_primary).line_height(1.3))
        .push(t(format!("{} 张", images.len()), 12.0, Weight::Normal, pal.text_muted).line_height(1.3));
    if !ungrouped {
        head = head
            .push(hgap(4))
            .push(w_button(
                pal,
                Btn::Ghost,
                "重命名",
                Some(Message::GroupRename(group_id)),
                false,
                26.0,
                7.0,
                12.0,
                false,
            ))
            .push(w_button(
                pal,
                Btn::Ghost,
                "删除分组",
                Some(Message::GroupDelete(group_id)),
                false,
                26.0,
                7.0,
                12.0,
                false,
            ));
    }
    head = head.push(hspring());

    let mut col = Column::new().width(Fill).spacing(8).push(head);
    if images.is_empty() {
        let empty = container(
            t("暂无图片", 12.0, Weight::Normal, pal.text_muted).line_height(1.3),
        )
        .width(Fill)
        .padding(Padding { top: 18.0, bottom: 18.0, left: 12.0, right: 12.0 })
        .center_x(Fill)
        .style(move |_| container::Style {
            background: Some(style::solid(pal.bg_sunken)),
            border: style::bd(pal.border_default, 1.0, radius::SM),
            ..container::Style::default()
        });
        col = col.push(empty);
    } else {
        let mut rows: Vec<El<'a>> = Vec::new();
        for chunk in images.chunks(cols) {
            let mut r = Row::new().width(Fill).spacing(10).align_y(Alignment::Start);
            for img in chunk {
                let img_id = img.id;
                let preview_btn = button(
                    container(art(img.key, Fill, Length::Fixed(122.0), ContentFit::Cover))
                        .width(Fill)
                        .height(Length::Fixed(122.0))
                        .clip(true),
                )
                .on_press(Message::ImagePreviewOpen(cid, img_id))
                .width(Fill)
                .height(Length::Fixed(122.0))
                .padding(0)
                .style(move |_, _| button::Style {
                    background: Some(style::solid(pal.bg_sunken)),
                    text_color: pal.text_primary,
                    border: Border::default(),
                    shadow: Shadow::default(),
                    snap: true,
                });

                let primary_badge: El<'a> = if img.is_primary {
                    w_badge(pal, "主图", pal.accent, pal.accent_subtle, Some("star"))
                } else {
                    Space::new().width(0).height(0).into()
                };
                let source_label = match img.source {
                    crate::model::ImageSource::Generated => "生成",
                    crate::model::ImageSource::Uploaded => "上传",
                };
                let source_badge: El<'a> = container(
                    t(source_label, 12.0, Weight::Medium, on_media::TEXT).line_height(1.2),
                )
                .padding(Padding { top: 2.0, bottom: 2.0, left: 6.0, right: 6.0 })
                .style(move |_| container::Style {
                    background: Some(style::solid(on_media::SCRIM)),
                    border: style::bd(on_media::WHITE_42, 1.0, radius::XS),
                    ..container::Style::default()
                })
                .into();
                let top_overlay: El<'a> = container(
                    row![primary_badge, hspring(), source_badge]
                        .width(Fill)
                        .align_y(Alignment::Center),
                )
                .width(Fill)
                .height(Fill)
                .padding(6)
                .align_y(alignment::Vertical::Top)
                .into();

                // 小图标按钮（半透明覆盖层，常显以保证键盘与触屏可达）
                let overlay_btn = |icon_name: &'static str,
                                   msg: Message,
                                   danger: bool|
                 -> El<'a> {
                    button(
                        container(icons::icon(icon_name, 13.0, on_media::TEXT))
                            .width(Length::Fixed(24.0))
                            .height(Length::Fixed(24.0))
                            .center_x(Length::Fixed(24.0))
                            .center_y(Length::Fixed(24.0)),
                    )
                    .on_press(msg)
                    .padding(0)
                    .style(move |_, status| {
                        use button::Status::*;
                        let bg = match status {
                            Hovered | Pressed => {
                                if danger {
                                    on_media::DANGER_BG
                                } else {
                                    on_media::SCRIM_HOVER
                                }
                            }
                            _ => on_media::SCRIM,
                        };
                        button::Style {
                            background: Some(style::solid(bg)),
                            text_color: on_media::TEXT,
                            border: style::bd(on_media::WHITE_42, 1.0, radius::XS),
                            shadow: Shadow::default(),
                            snap: true,
                        }
                    })
                    .into()
                };
                let mut actions = Row::new().spacing(4).align_y(Alignment::Center);
                if !img.is_primary {
                    actions = actions.push(w_tip(
                        overlay_btn("star", Message::ImagePrimary(cid, img_id), false),
                        "设为主图",
                        pal,
                        iced::widget::tooltip::Position::Top,
                    ));
                }
                actions = actions.push(w_tip(
                    overlay_btn("folder-open", Message::ImageMoveOpen(cid, img_id), false),
                    "移动分组",
                    pal,
                    iced::widget::tooltip::Position::Top,
                ));
                actions = actions.push(w_tip(
                    overlay_btn("trash", Message::ImageDelete(cid, img_id), true),
                    "删除",
                    pal,
                    iced::widget::tooltip::Position::Top,
                ));
                let bottom_overlay: El<'a> = container(
                    row![hspring(), actions, hspring()].width(Fill).align_y(Alignment::Center),
                )
                .width(Fill)
                .height(Fill)
                .padding(6)
                .align_y(alignment::Vertical::Bottom)
                .into();

                let stack = Stack::with_children(vec![
                    preview_btn.into(),
                    top_overlay,
                    bottom_overlay,
                ])
                .width(Fill)
                .height(Length::Fixed(122.0));
                let tile = container(stack)
                    .width(Fill)
                    .style(move |_| container::Style {
                        background: Some(style::solid(pal.bg_surface)),
                        border: style::bd(pal.border_default, 1.0, radius::MD),
                        ..container::Style::default()
                    })
                    .clip(true);
                r = r.push(container(tile).width(Length::FillPortion(1)));
            }
            for _ in chunk.len()..cols {
                r = r.push(Space::new().width(Length::FillPortion(1)));
            }
            rows.push(r.into());
        }
        col = col.push(Column::with_children(rows).width(Fill).spacing(10));
    }
    col.into()
}

fn character_detail<'a>(app: &'a App) -> El<'a> {
    let pal = app.pal;
    let win_w = app.window_size.width;
    let Some(c) = app
        .characters_page
        .selected_char
        .and_then(|id| app.character(id))
        .or_else(|| app.characters.first())
    else {
        return root(
            app,
            w_empty(
                pal,
                "users",
                "角色不存在",
                "返回角色列表重新选择。",
                Some(w_button(
                    pal,
                    Btn::Secondary,
                    "返回角色列表",
                    Some(Message::BackToCharacters),
                    false,
                    34.0,
                    12.0,
                    12.5,
                    false,
                )),
            ),
        );
    };
    let cid = c.id;
    let img_count: usize = c.groups.iter().map(|g| g.images.len()).sum();
    let avail = win_w - app.sidebar_width() - 80.0 - 32.0;
    let cols = ((avail / 148.0).floor() as usize).clamp(2, 8);

    let crumb = Row::new()
        .spacing(4)
        .align_y(Alignment::Center)
        .push(w_button(
            pal,
            Btn::Ghost,
            "图片素材",
            Some(Message::BackToCharacters),
            false,
            28.0,
            6.0,
            12.5,
            false,
        ))
        .push(t("/", 12.0, Weight::Normal, pal.text_disabled).line_height(1.3))
        .push(t(c.name.clone(), 12.5, Weight::Medium, pal.text_primary).line_height(1.3));

    // ---- 角色头部卡片 ----
    let mut title_row = Row::new()
        .width(Fill)
        .spacing(8)
        .align_y(Alignment::Center)
        .push(t(c.name.clone(), 16.0, Weight::Semibold, pal.text_primary).line_height(1.3));
    if c.archived {
        title_row = title_row.push(w_badge(pal, "已归档", pal.text_secondary, pal.bg_sunken, None));
    }
    title_row = title_row
        .push(hspring())
        .push(w_button(
            pal,
            Btn::Secondary,
            "重命名",
            Some(Message::CharacterRename),
            false,
            30.0,
            10.0,
            12.0,
            false,
        ))
        .push(hgap(6))
        .push(w_button_icon(
            pal,
            Btn::Danger,
            "trash",
            "删除角色",
            Some(Message::CharacterDelete(cid)),
            false,
            30.0,
            10.0,
            12.0,
            false,
        ));
    let mut meta_row = Row::new()
        .width(Fill)
        .spacing(8)
        .align_y(Alignment::Center)
        .push(
            container(
                t(
                    if c.description.is_empty() { "无描述".to_string() } else { c.description.clone() },
                    13.0,
                    Weight::Normal,
                    pal.text_secondary,
                )
                .line_height(1.5),
            )
            .width(Fill),
        );
    for tag in c.tags.iter().take(4) {
        meta_row = meta_row.push(w_badge(pal, *tag, pal.text_secondary, pal.bg_sunken, None));
    }
    let header_card = container(
        Column::new()
            .width(Fill)
            .spacing(10)
            .push(title_row)
            .push(meta_row),
    )
    .width(Fill)
    .padding(Padding::new(16.0))
    .style(move |_| container::Style {
        background: Some(style::solid(pal.bg_surface)),
        border: style::bd(pal.border_default, 1.0, radius::MD),
        ..container::Style::default()
    });

    // ---- 参考图卡片 ----
    let actions_row = Row::new()
        .spacing(6)
        .align_y(Alignment::Center)
        .push(w_button_icon(
            pal,
            Btn::Secondary,
            "upload",
            "上传",
            Some(Message::CharUploadMock),
            false,
            30.0,
            10.0,
            12.0,
            false,
        ))
        .push(w_button_icon(
            pal,
            Btn::Primary,
            "sparkles",
            "生成",
            Some(Message::ImageGenOpen(cid)),
            false,
            30.0,
            12.0,
            12.0,
            false,
        ))
        .push(w_button_icon(
            pal,
            Btn::Secondary,
            "folder-plus",
            "新建分组",
            Some(Message::GroupNew),
            false,
            30.0,
            10.0,
            12.0,
            false,
        ));
    let target = app.char_ui.upload_target_group;
    let mut target_chips: Vec<El<'a>> = Vec::new();
    target_chips.push(w_chip(pal, "未分组", target == 0, Message::CharUploadTarget(0), false));
    for g in c.groups.iter().filter(|g| g.id != 0) {
        target_chips.push(w_chip(
            pal,
            g.name.clone(),
            target == g.id,
            Message::CharUploadTarget(g.id),
            false,
        ));
    }
    let target_row = Row::new()
        .width(Fill)
        .spacing(8)
        .align_y(Alignment::Center)
        .push(t("上传/保存目标分组", 12.0, Weight::Normal, pal.text_muted).line_height(1.3))
        .push(
            scrollable(
                Row::with_children(target_chips)
                    .spacing(6)
                    .align_y(Alignment::Center),
            )
            .direction(style::hbar())
            .style(move |_, st| style::scroll_style(pal, st))
            .width(Fill)
            .height(Length::Fixed(28.0)),
        );

    let refs_head = Row::new()
        .width(Fill)
        .spacing(8)
        .align_y(Alignment::Center)
        .push(t(format!("参考图（{img_count}）"), 14.0, Weight::Semibold, pal.text_primary).line_height(1.3))
        .push(hspring())
        .push(actions_row);

    let mut refs_col = Column::new()
        .width(Fill)
        .spacing(10)
        .push(refs_head)
        .push(target_row)
        .push(
            t(
                "生成由后台模拟执行，结果将进入「AI 生成图片」弹窗的结果预览区；上传与生成均可直接落入所选分组。",
                12.0,
                Weight::Normal,
                pal.text_muted,
            )
            .line_height(1.45),
        );

    // 未分组优先，然后各分组
    if let Some(ung) = c.groups.iter().find(|g| g.id == 0) {
        refs_col = refs_col.push(char_image_section(app, cid, "未分组".into(), 0, &ung.images, cols));
    }
    for g in c.groups.iter().filter(|g| g.id != 0) {
        refs_col = refs_col
            .push(hrule(pal))
            .push(char_image_section(app, cid, g.name.clone(), g.id, &g.images, cols));
    }

    let refs_card = container(refs_col)
        .width(Fill)
        .padding(Padding::new(16.0))
        .style(move |_| container::Style {
            background: Some(style::solid(pal.bg_surface)),
            border: style::bd(pal.border_default, 1.0, radius::MD),
            ..container::Style::default()
        });

    let back = w_button_icon(
        pal,
        Btn::Ghost,
        "arrow-left",
        "返回角色列表",
        Some(Message::BackToCharacters),
        false,
        30.0,
        8.0,
        12.0,
        false,
    );

    let content = Column::new()
        .width(Fill)
        .spacing(12)
        .push(crumb)
        .push(header_card)
        .push(refs_card)
        .push(back);
    root(app, vscroll(pal, content.into()))
}

// ---------------------------------------------------------------------------
// H3-Maker 对齐：项目详情 / 新建任务 / 任务详情（阶段 2 补齐完整制作流程）
// ---------------------------------------------------------------------------

fn project_detail<'a>(app: &'a App) -> El<'a> {
    let pal = app.pal;
    let Some(p) = app
        .selected_project
        .and_then(|id| app.projects.iter().find(|p| p.id == id))
        .or_else(|| app.projects.first())
    else {
        return root(
            app,
            w_empty(
                pal,
                "folder-open",
                "项目不存在",
                "返回项目列表重新选择。",
                Some(w_button(pal, Btn::Secondary, "返回项目", Some(Message::ProjectBack), false, 34.0, 12.0, 12.5, false)),
            ),
        );
    };
    let pid = p.id;
    let crumb = Row::new()
        .spacing(4)
        .align_y(Alignment::Center)
        .push(w_button(pal, Btn::Ghost, "项目", Some(Message::ProjectBack), false, 28.0, 6.0, 12.5, false))
        .push(t("/", 12.0, Weight::Normal, pal.text_disabled).line_height(1.3))
        .push(t(p.name.clone(), 12.5, Weight::Medium, pal.text_primary).line_height(1.3));

    let header_card = container(
        Row::new()
            .width(Fill)
            .spacing(14)
            .align_y(Alignment::Start)
            .push(
                container(art(p.cover_key, Length::Fixed(128.0), Length::Fixed(84.0), ContentFit::Cover))
                    .width(Length::Fixed(128.0))
                    .height(Length::Fixed(84.0))
                    .style(style::fill(pal.bg_sunken))
                    .clip(true),
            )
            .push(
                Column::new()
                    .width(Fill)
                    .spacing(4)
                    .push(t(p.name.clone(), 18.0, Weight::Semibold, pal.text_primary).line_height(1.3))
                    .push(
                        t(
                            if p.description.is_empty() { "无描述".to_string() } else { p.description.clone() },
                            13.0,
                            Weight::Normal,
                            pal.text_secondary,
                        )
                        .line_height(1.5),
                    )
                    .push(t(format!("更新于 {}", p.updated), 12.0, Weight::Normal, pal.text_disabled).line_height(1.3)),
            )
            .push(
                Column::new()
                    .spacing(6)
                    .align_x(Alignment::End)
                    .push(w_button_icon(
                        pal,
                        Btn::Primary,
                        "play",
                        "新建任务",
                        Some(Message::TaskNew(pid)),
                        false,
                        34.0,
                        13.0,
                        12.5,
                        false,
                    ))
                    .push(w_button_icon(
                        pal,
                        Btn::Secondary,
                        "image",
                        "更换封面",
                        Some(Message::ProjectEditCover(pid)),
                        false,
                        32.0,
                        11.0,
                        12.0,
                        false,
                    ))
                    .push(w_button_icon(
                        pal,
                        Btn::Danger,
                        "trash",
                        "删除项目",
                        Some(Message::ProjectDelete(pid)),
                        false,
                        32.0,
                        11.0,
                        12.0,
                        false,
                    )),
            ),
    )
    .width(Fill)
    .padding(Padding::new(16.0))
    .style(move |_| container::Style {
        background: Some(style::solid(pal.bg_surface)),
        border: style::bd(pal.border_default, 1.0, radius::MD),
        ..container::Style::default()
    });

    let tasks_section: El<'a> = if p.tasks.is_empty() {
        w_empty(
            pal,
            "list-tasks",
            "还没有视频制作任务",
            "在项目下新建视频制作任务，选择参考图、参考音频与生成参数。",
            Some(w_button_icon(
                pal,
                Btn::Primary,
                "plus",
                "新建任务",
                Some(Message::TaskNew(pid)),
                false,
                34.0,
                13.0,
                12.5,
                false,
            )),
        )
    } else {
        let mut rows: Vec<El<'a>> = Vec::new();
        for (idx, tsk) in p.tasks.iter().enumerate() {
            let tid = tsk.id;
            if idx > 0 {
                rows.push(hrule(pal));
            }
            let stage_tone = if tsk.stage == "已完成" {
                (pal.success, pal.success_subtle)
            } else {
                (pal.accent, pal.accent_subtle)
            };
            let main_content = Row::new()
                .width(Fill)
                .spacing(10)
                .align_y(Alignment::Center)
                .push(
                    container(icons::icon("clapperboard", 15.0, pal.accent))
                        .width(Length::Fixed(30.0))
                        .height(Length::Fixed(30.0))
                        .center_x(Length::Fixed(30.0))
                        .center_y(Length::Fixed(30.0))
                        .style(move |_| container::Style {
                            background: Some(style::solid(pal.accent_subtle)),
                            border: style::bd(pal.accent_border, 1.0, radius::SM),
                            ..container::Style::default()
                        }),
                )
                .push(
                    Column::new()
                        .width(Fill)
                        .spacing(2)
                        .push(t(tsk.name.clone(), 13.5, Weight::Medium, pal.text_primary).line_height(1.3))
                        .push(
                            t(
                                format!("{} · 更新于 {}", tsk.category, tsk.updated),
                                12.0,
                                Weight::Normal,
                                pal.text_muted,
                            )
                            .line_height(1.35),
                        ),
                );
            let main_btn = button(main_content)
                .on_press(Message::TaskOpen(pid, tid))
                .width(Fill)
                .height(Length::Fixed(56.0))
                .padding(Padding { top: 0.0, bottom: 0.0, left: 8.0, right: 8.0 })
                .style(move |_, status| {
                    use button::Status::*;
                    let hovered = matches!(status, Hovered);
                    button::Style {
                        background: Some(style::solid(if hovered { pal.bg_hover } else { Color::TRANSPARENT })),
                        text_color: pal.text_primary,
                        border: Border::default(),
                        shadow: Shadow::default(),
                        snap: true,
                    }
                });
            let mut row_el = Row::new()
                .width(Fill)
                .spacing(8)
                .align_y(Alignment::Center)
                .push(main_btn);
            if let Some(progress) = tsk.progress {
                row_el = row_el.push(w_badge(
                    pal,
                    format!("{} · {progress}%", tsk.stage),
                    stage_tone.0,
                    stage_tone.1,
                    None,
                ));
            } else {
                row_el = row_el.push(w_badge(pal, tsk.stage, stage_tone.0, stage_tone.1, None));
            }
            row_el = row_el.push(w_icon_button(
                pal,
                Btn::Ghost,
                "trash",
                Some("删除任务"),
                Some(Message::TaskDelete(pid, tid)),
                false,
                30.0,
                15.0,
            ));
            rows.push(row_el.into());
        }
        container(
            Column::new()
                .width(Fill)
                .spacing(0)
                .push(
                    Row::new()
                        .width(Fill)
                        .align_y(Alignment::Center)
                        .push(t(format!("视频制作任务（{}）", p.tasks.len()), 14.0, Weight::Semibold, pal.text_primary).line_height(1.3))
                        .push(hspring()),
                )
                .push(vgap(6))
                .push(Column::with_children(rows).width(Fill).spacing(0)),
        )
        .width(Fill)
        .padding(Padding::new(14.0))
        .style(move |_| container::Style {
            background: Some(style::solid(pal.bg_surface)),
            border: style::bd(pal.border_default, 1.0, radius::MD),
            ..container::Style::default()
        })
        .into()
    };

    let content = Column::new()
        .width(Fill)
        .spacing(12)
        .push(crumb)
        .push(header_card)
        .push(tasks_section);
    root(app, vscroll(pal, content.into()))
}

fn task_create<'a>(app: &'a App) -> El<'a> {
    let pal = app.pal;
    let Some(p) = app
        .selected_project
        .and_then(|id| app.projects.iter().find(|p| p.id == id))
        .or_else(|| app.projects.first())
    else {
        return root(
            app,
            w_empty(
                pal,
                "clapperboard",
                "请先选择项目",
                "视频制作任务必须归属一个项目。",
                Some(w_button(pal, Btn::Secondary, "前往项目", Some(Message::Nav(Page::Projects)), false, 34.0, 12.0, 12.5, false)),
            ),
        );
    };
    let pid = p.id;
    let crumb = Row::new()
        .spacing(4)
        .align_y(Alignment::Center)
        .push(w_button(pal, Btn::Ghost, p.name.clone(), Some(Message::ProjectOpen(pid)), false, 28.0, 6.0, 12.5, false))
        .push(t("/", 12.0, Weight::Normal, pal.text_disabled).line_height(1.3))
        .push(t("新建视频任务", 12.5, Weight::Medium, pal.text_primary).line_height(1.3));

    let categories = [
        ("play", "音频驱动人物唱歌", "使用 Ref2VA 模型，以参考音频驱动人物口型与演唱，支持多参考图锁定人物与场景。"),
        ("users", "视频人物替换", "视觉模型识别人物与出入场，Viggle Remake Swap 保留原动作、场景与音轨。"),
        ("film", "首尾帧参考视频", "FL2VA 模式：以首尾帧参考图生成短视频片段。"),
        ("sliders", "Viggle 编辑", "以参考图与提示词对源视频进行定向编辑。"),
    ];
    let mut cat_col = Column::new().width(Fill).spacing(8);
    for (icon, name, desc) in categories {
        cat_col = cat_col.push(
            container(
                Row::new()
                    .spacing(10)
                    .align_y(Alignment::Start)
                    .push(icons::icon(icon, 16.0, pal.accent))
                    .push(
                        Column::new()
                            .width(Fill)
                            .spacing(2)
                            .push(t(name, 13.0, Weight::Medium, pal.text_primary).line_height(1.3))
                            .push(t(desc, 12.0, Weight::Normal, pal.text_muted).line_height(1.45)),
                    ),
            )
            .width(Fill)
            .padding(Padding::new(12.0))
            .style(move |_| container::Style {
                background: Some(style::solid(pal.bg_sunken)),
                border: style::bd(pal.border_default, 1.0, radius::SM),
                ..container::Style::default()
            }),
        );
    }
    let notice = info_note(
        pal,
        "info",
        "当前阶段已完成导航、项目与图片素材链路对齐；任务创建表单（任务类别、参数预设、参考图 / 参考音频 / 参考视频、水印与字幕样式）将在下一阶段按 H3-Maker 完整接入。",
        pal.info,
        pal.info_subtle,
    );
    let content = Column::new()
        .width(Fill)
        .spacing(12)
        .push(crumb)
        .push(
            Column::new()
                .spacing(4)
                .push(t("新建视频任务", 18.0, Weight::Semibold, pal.text_primary).line_height(1.3))
                .push(t(format!("所属项目：{}", p.name), 13.0, Weight::Normal, pal.text_secondary).line_height(1.4)),
        )
        .push(notice)
        .push(cat_col)
        .push(
            Row::new()
                .spacing(8)
                .align_y(Alignment::Center)
                .push(w_button_icon(
                    pal,
                    Btn::Secondary,
                    "arrow-left",
                    "返回项目",
                    Some(Message::ProjectOpen(pid)),
                    false,
                    34.0,
                    12.0,
                    12.5,
                    false,
                ))
                .push(w_button_icon(
                    pal,
                    Btn::Secondary,
                    "images",
                    "准备角色图片素材",
                    Some(Message::Nav(Page::Characters)),
                    false,
                    34.0,
                    12.0,
                    12.5,
                    false,
                )),
        );
    root(app, vscroll(pal, content.into()))
}

fn task_detail<'a>(app: &'a App) -> El<'a> {
    let pal = app.pal;
    let found = app.selected_task.and_then(|(pid, tid)| {
        app.projects
            .iter()
            .find(|p| p.id == pid)
            .and_then(|p| p.tasks.iter().find(|t| t.id == tid).map(|t| (p, t)))
    });
    let Some((p, tsk)) = found else {
        return root(
            app,
            w_empty(
                pal,
                "list-tasks",
                "任务不存在",
                "返回项目列表重新选择。",
                Some(w_button(pal, Btn::Secondary, "返回项目", Some(Message::Nav(Page::Projects)), false, 34.0, 12.0, 12.5, false)),
            ),
        );
    };
    let pid = p.id;
    let crumb = Row::new()
        .spacing(4)
        .align_y(Alignment::Center)
        .push(w_button(pal, Btn::Ghost, p.name.clone(), Some(Message::ProjectOpen(pid)), false, 28.0, 6.0, 12.5, false))
        .push(t("/", 12.0, Weight::Normal, pal.text_disabled).line_height(1.3))
        .push(t(tsk.name.clone(), 12.5, Weight::Medium, pal.text_primary).line_height(1.3));

    let stages = [
        "音频分析",
        "镜头拆解",
        "生成视频",
        "视频合成",
        "字幕生成",
        "发布",
        "完成",
    ];
    let cur_idx = stages.iter().position(|s| *s == tsk.stage).unwrap_or(0);
    let mut timeline = Row::new().width(Fill).spacing(6).align_y(Alignment::Center);
    for (i, stage) in stages.iter().enumerate() {
        let done = i <= cur_idx || tsk.stage == "已完成";
        let current = i == cur_idx && tsk.stage != "已完成";
        let tone = if current {
            pal.accent
        } else if done {
            pal.success
        } else {
            pal.text_muted
        };
        timeline = timeline.push(
            container(
                Column::new()
                    .width(Fill)
                    .spacing(3)
                    .push(
                        Row::new()
                            .spacing(5)
                            .align_y(Alignment::Center)
                            .push(w_dot(tone, 6.0))
                            .push(t(*stage, 12.0, if current { Weight::Medium } else { Weight::Normal }, tone).line_height(1.3)),
                    )
                    .push(
                        container(Space::new().width(Fill).height(3))
                            .width(Fill)
                            .height(Length::Fixed(3.0))
                            .style(move |_| container::Style {
                                background: Some(style::solid(if done { tone } else { pal.bg_active })),
                                border: Border { color: Color::TRANSPARENT, width: 0.0, radius: radius::FULL.into() },
                                ..container::Style::default()
                            }),
                    ),
            )
            .width(Length::FillPortion(1)),
        );
    }

    let notice = info_note(
        pal,
        "info",
        "当前阶段已完成项目与任务入口、图片素材与 AI 生成链路；任务详情中的歌词时间轴、分镜编辑、逐镜生成 / 重试 / 候选版本、合成与字幕预览、检查与发布将在下一阶段按 H3-Maker 完整接入。",
        pal.info,
        pal.info_subtle,
    );
    let content = Column::new()
        .width(Fill)
        .spacing(12)
        .push(crumb)
        .push(
            Row::new()
                .width(Fill)
                .align_y(Alignment::Center)
                .push(t(tsk.name.clone(), 18.0, Weight::Semibold, pal.text_primary).line_height(1.3))
                .push(hgap(8))
                .push(w_badge(pal, tsk.stage, pal.accent, pal.accent_subtle, None))
                .push(hgap(6))
                .push(t(tsk.category, 12.5, Weight::Normal, pal.text_secondary).line_height(1.3))
                .push(hspring())
                .push(w_button_icon(
                    pal,
                    Btn::Secondary,
                    "arrow-left",
                    "返回项目",
                    Some(Message::ProjectOpen(pid)),
                    false,
                    32.0,
                    12.0,
                    12.0,
                    false,
                )),
        )
        .push(
            container(
                Column::new()
                    .width(Fill)
                    .spacing(10)
                    .push(t("制作阶段", 13.0, Weight::Semibold, pal.text_primary).line_height(1.3))
                    .push(timeline),
            )
            .width(Fill)
            .padding(Padding::new(16.0))
            .style(move |_| container::Style {
                background: Some(style::solid(pal.bg_surface)),
                border: style::bd(pal.border_default, 1.0, radius::MD),
                ..container::Style::default()
            }),
        )
        .push(notice)
        .push(
            t(format!("更新于 {}", tsk.updated), 12.0, Weight::Normal, pal.text_disabled).line_height(1.3),
        );
    root(app, vscroll(pal, content.into()))
}
