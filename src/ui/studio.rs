//! 图片生成工作台：历史会话栏、结果画布（网格 / 大图 / 对比）与响应式抽屉。

use std::time::Instant;

use iced::font::Weight;
use iced::widget::{
    button, canvas, container, mouse_area, row, scrollable, text_input, Column, Row, Space, Stack,
};
use iced::{
    alignment, Alignment, Border, Color, ContentFit, Fill, Length, Padding, Point, Rectangle,
    Shadow, Size, Theme,
};

use crate::app::*;
use crate::assets;
use crate::icons;
use crate::message::Message;
use crate::style::{self, Btn};
use crate::theme::{alpha, cjk, fmt_elapsed, mix, mod_symbol, mono, radius, size as sz, Palette, on_media};
use crate::ui::widgets::*;

fn is_focus(app: &App, key: &FocusKey) -> bool {
    app.kbd_focus.as_ref() == Some(key)
}

/// 按字符数截断并追加省略号（中文宽度按全角处理，保证单行不溢出）。
pub fn ellipsize(s: &str, max_chars: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max_chars {
        return s.to_string();
    }
    let mut out: String = chars[..max_chars.saturating_sub(1)].iter().collect();
    out.push('…');
    out
}

// ---------------------------------------------------------------------------
// 根布局：三栏 + 响应式抽屉
// ---------------------------------------------------------------------------

pub fn studio<'a>(app: &'a App) -> El<'a> {
    let pal = app.pal;
    let win_w = app.window_size.width;
    let sw = app.sidebar_width();
    let history_fixed = win_w >= 1200.0;
    let inspector_fixed = win_w >= 1024.0;
    let history_w = if win_w >= 1440.0 { sz::HISTORY_WIDE } else { sz::HISTORY_STANDARD };
    let inspector_w = if win_w >= 1440.0 { sz::INSPECTOR_WIDE } else { sz::INSPECTOR_COMPACT };
    let canvas_w = (win_w
        - sw
        - if history_fixed { history_w } else { 0.0 }
        - if inspector_fixed { inspector_w } else { 0.0 })
    .max(200.0);

    let mut main = Row::new().width(Fill).height(Fill);
    if history_fixed {
        main = main.push(history_panel(app, history_w));
    }
    main = main.push(canvas_area(app, canvas_w));
    if inspector_fixed {
        main = main.push(crate::ui::inspector::view(app, inspector_w, false));
    }

    let history_drawer = win_w < 1200.0 && app.studio.history_open;
    let inspector_drawer = win_w < 1024.0 && app.studio.inspector_open;
    if !history_drawer && !inspector_drawer {
        return main.into();
    }

    let mut layers: Vec<El<'a>> = vec![main.into()];
    if history_drawer {
        // 遮罩（点击关闭）
        layers.push(
            mouse_area(
                container(Space::new().width(Fill).height(Fill))
                    .width(Fill)
                    .height(Fill)
                    .style(style::fill(pal.scrim)),
            )
            .on_press(Message::CloseHistoryDrawer)
            .into(),
        );
        let panel = block_overlay(history_panel(app, sz::DRAWER_HISTORY));
        layers.push(
            row![
                panel,
                Space::new().width(Fill).height(Fill),
            ]
            .width(Fill)
            .height(Fill)
            .into(),
        );
    }
    if inspector_drawer {
        layers.push(
            mouse_area(
                container(Space::new().width(Fill).height(Fill))
                    .width(Fill)
                    .height(Fill)
                    .style(style::fill(pal.scrim)),
            )
            .on_press(Message::CloseInspectorDrawer)
            .into(),
        );
        let panel = block_overlay(crate::ui::inspector::view(app, sz::DRAWER_INSPECTOR, true));
        layers.push(
            row![
                Space::new().width(Fill).height(Fill),
                panel,
            ]
            .width(Fill)
            .height(Fill)
            .into(),
        );
    }
    Stack::with_children(layers).width(Fill).height(Fill).into()
}

/// 阻止点击面板内部时穿透到遮罩。
pub fn block_overlay<'a>(panel: El<'a>) -> El<'a> {
    mouse_area(panel).on_press(Message::Noop).into()
}

// ---------------------------------------------------------------------------
// 历史会话面板
// ---------------------------------------------------------------------------

fn history_panel<'a>(app: &'a App, width: f32) -> El<'a> {
    let pal = app.pal;
    let m = mod_symbol();

    let search = text_input("搜索记录标题或描述…", &app.studio.search)
        .id(app.id_search.clone())
        .on_input(Message::HistorySearch)
        .padding(Padding { top: 6.0, bottom: 6.0, left: 9.0, right: 9.0 })
        .size(13.0)
        .font(cjk(Weight::Normal))
        .style(move |_, status| style::input(pal, status));
    let new_btn = w_icon_button(
        pal,
        Btn::Secondary,
        "plus",
        Some("新建生成会话"),
        Some(Message::NewSession),
        is_focus(app, &FocusKey::HistoryNew),
        sz::CONTROL_MD,
        16.0,
    );

    let mut head_col = Column::new().spacing(6).push(
        Row::new()
            .spacing(6)
            .align_y(Alignment::Center)
            .push(container(search).width(Fill))
            .push(new_btn),
    );
    if !app.studio.search.trim().is_empty() {
        let visible = app.visible_sessions();
        head_col = head_col.push(
            Row::new()
                .spacing(6)
                .align_y(Alignment::Center)
                .push(
                    t(
                        format!("“{}” · {} 条结果", ellipsize(app.studio.search.trim(), 12), visible.len()),
                        12.0,
                        Weight::Normal,
                        pal.text_muted,
                    )
                    .line_height(1.3),
                )
                .push(hspring())
                .push(
                    button(t("清除", 12.0, Weight::Medium, pal.accent).line_height(1.3))
                        .on_press(Message::HistoryClearSearch)
                        .padding(Padding { top: 1.0, bottom: 1.0, left: 4.0, right: 4.0 })
                        .style(move |_, _| button::Style {
                            background: None,
                            text_color: pal.accent,
                            border: Border::default(),
                            shadow: Shadow::default(),
                            snap: true,
                        }),
                ),
        );
    }
    let header = container(head_col)
        .width(Fill)
        .padding(Padding { top: 10.0, bottom: 8.0, left: 10.0, right: 10.0 });

    let visible: Vec<&Session> = app.visible_sessions();
    let mut list: Vec<El<'a>> = Vec::new();
    for day in [Day::Today, Day::Yesterday, Day::Earlier] {
        let group: Vec<&&Session> = visible.iter().filter(|s| s.day == day).collect();
        if group.is_empty() {
            continue;
        }
        list.push(
            container(
                row![
                    t(day.label(), 12.0, Weight::Medium, pal.text_muted).line_height(1.3),
                    hgap(4),
                    t_mono(format!("{}", group.len()), 12.0, Weight::Normal, pal.text_disabled)
                        .line_height(1.3),
                ]
                .align_y(Alignment::Center),
            )
            .padding(Padding { top: 10.0, bottom: 4.0, left: 14.0, right: 10.0 })
            .into(),
        );
        for s in group {
            list.push(session_row(app, s));
        }
    }

    let body: El<'a> = if list.is_empty() {
        w_empty(
            pal,
            "history",
            "没有匹配的记录",
            "试试更短的关键词，或清空搜索查看全部会话。",
            Some(w_button(
                pal,
                Btn::Secondary,
                "清空搜索",
                Some(Message::HistoryClearSearch),
                false,
                30.0,
                12.0,
                13.0,
                false,
            )),
        )
    } else {
        scrollable(Column::with_children(list).width(Fill).padding(Padding {
            top: 0.0,
            bottom: 12.0,
            left: 0.0,
            right: 0.0,
        }))
        .direction(style::vbar())
        .style(move |_, s| style::scroll_style(pal, s))
        .width(Fill)
        .height(Fill)
        .into()
    };

    let footer = container(
        row![
            icons::icon("clock", 12.0, pal.text_disabled),
            hgap(6),
            t(format!("共 {} 个会话 · 本地保存", app.sessions.len()), 12.0, Weight::Normal, pal.text_muted)
                .line_height(1.3),
            hspring(),
            w_kbd(format!("{m}N"), pal),
        ]
        .align_y(Alignment::Center),
    )
    .width(Fill)
    .padding(Padding { top: 7.0, bottom: 7.0, left: 12.0, right: 10.0 });

    let inner = Column::new()
        .width(Fill)
        .height(Fill)
        .push(header)
        .push(hrule(pal))
        .push(container(body).width(Fill).height(Fill))
        .push(hrule(pal))
        .push(footer);

    row![
        container(inner)
            .width(Length::Fixed(width - 1.0))
            .height(Fill)
            .style(style::fill(pal.bg_surface)),
        vrule(pal),
    ]
    .width(Length::Fixed(width))
    .height(Fill)
    .into()
}

fn session_row<'a>(app: &'a App, s: &'a Session) -> El<'a> {
    let pal = app.pal;
    let sid = s.id;
    let active = app.studio.active_session == sid;
    let running = app.generating.as_ref().map(|j| j.session_id == sid).unwrap_or(false);
    let focused = is_focus(app, &FocusKey::Session(sid));
    let failed = s.failed_count();
    let thumb = s
        .thumbnail()
        .or_else(|| s.refs.first().map(|r| r.key))
        .unwrap_or("lumen-1");

    let bar = container(Space::new().width(2).height(Fill))
        .width(2)
        .height(Fill)
        .style(style::fill(if active { pal.accent } else { Color::TRANSPARENT }));

    let thumb_el = container(art(thumb, Length::Fixed(40.0), Length::Fixed(40.0), ContentFit::Cover))
        .width(Length::Fixed(42.0))
        .height(Length::Fixed(42.0))
        .style(move |_| container::Style {
            background: Some(style::solid(pal.bg_sunken)),
            border: style::bd(if active { pal.accent_border } else { pal.border_default }, 1.0, radius::SM),
            ..container::Style::default()
        })
        .clip(true);

    let title = t(
        ellipsize(&s.title, if pal.dark { 12 } else { 12 }),
        13.0,
        if active { Weight::Medium } else { Weight::Normal },
        if active { pal.text_primary } else { pal.text_secondary },
    )
    .line_height(1.35)
    .wrapping(iced::widget::text::Wrapping::None);

    let mut meta = Row::new().spacing(4).align_y(Alignment::Center);
    if running {
        meta = meta
            .push(w_dot(pal.accent, 5.0))
            .push(t("生成中", 12.0, Weight::Medium, pal.accent).line_height(1.3));
    } else if failed > 0 {
        meta = meta
            .push(w_dot(pal.danger, 5.0))
            .push(t(
                format!("{} 张 · {} 失败", s.done_count(), failed),
                12.0,
                Weight::Normal,
                pal.text_muted,
            ).line_height(1.3));
    } else {
        meta = meta.push(
            t(format!("{} · {} 张", s.time, s.done_count()), 12.0, Weight::Normal, pal.text_muted)
                .line_height(1.3),
        );
    }
    if s.archived_count() > 0 && !running {
        meta = meta.push(t(
            format!("· 入库 {}", s.archived_count()),
            12.0,
            Weight::Normal,
            pal.text_disabled,
        ).line_height(1.3));
    }
    if s.cancelled {
        meta = meta.push(t("· 已取消", 12.0, Weight::Normal, pal.text_disabled).line_height(1.3));
    }

    let text_col = Column::new()
        .spacing(3)
        .width(Fill)
        .push(title)
        .push(meta);

    let content = row![
        bar,
        container(thumb_el).padding(Padding { top: 0.0, bottom: 0.0, left: 8.0, right: 8.0 }),
        container(text_col).width(Fill).align_y(alignment::Vertical::Center),
        container(if active {
            icons::icon("chevron-right", 14.0, pal.accent)
        } else {
            Space::new().width(14.0).height(14.0).into()
        })
        .padding(Padding { top: 0.0, bottom: 0.0, left: 2.0, right: 8.0 }),
    ]
    .height(Fill)
    .align_y(Alignment::Center);

    let btn = button(content)
        .on_press(Message::SelectSession(sid))
        .padding(0)
        .width(Fill)
        .height(Length::Fixed(62.0))
        .style(move |_, status| {
            use button::Status::*;
            let bg = match status {
                Hovered => Some(style::solid(if active {
                    mix(pal.bg_active, pal.accent, 0.06)
                } else {
                    pal.bg_hover
                })),
                Pressed => Some(style::solid(pal.bg_active)),
                _ => {
                    if active {
                        Some(style::solid(pal.bg_active))
                    } else {
                        None
                    }
                }
            };
            button::Style {
                background: bg,
                text_color: pal.text_primary,
                border: Border::default(),
                shadow: Shadow::default(),
                snap: true,
            }
        });
    let framed = focus_frame(btn, focused, pal, 0.0, true);
    let tip = if s.cancelled {
        "已取消生成，保留已完成的结果"
    } else if running {
        "正在生成中"
    } else {
        ""
    };
    if tip.is_empty() {
        framed
    } else {
        w_tip(framed, tip, pal, iced::widget::tooltip::Position::Right)
    }
}

// ---------------------------------------------------------------------------
// 画布区域
// ---------------------------------------------------------------------------

fn canvas_area<'a>(app: &'a App, canvas_w: f32) -> El<'a> {
    let pal = app.pal;
    let mut col = Column::new().width(Fill).height(Fill);

    // 工具栏
    col = col.push(canvas_toolbar(app, canvas_w));

    // 选中操作条
    if app.studio.compare.is_none() && !app.studio.selected.is_empty() {
        col = col.push(selection_bar(app, canvas_w));
    }

    // 生成中状态条
    if app.generating_for_active() {
        col = col.push(generation_strip(app));
    }

    // 内联错误 / 提示条
    if let Some(banner) = &app.studio.banner {
        col = col.push(banner_view(app, banner));
    }

    // 主体
    let body: El<'a> = if app.studio.compare.is_some() {
        compare_view(app, canvas_w)
    } else {
        match app.studio.view {
            ViewMode::Grid => grid_view(app, canvas_w),
            ViewMode::Large => large_view(app, canvas_w),
        }
    };
    let body_el: El<'a> = if app.file_hovering {
        let hint = container(
            Column::new()
                .width(Fill)
                .height(Fill)
                .align_x(Alignment::Center)
                .push(icons::icon("upload", 26.0, pal.accent))
                .push(vgap(10))
                .push(t("松开以添加参考图", 15.0, Weight::Semibold, pal.text_primary).line_height(1.35))
                .push(vgap(4))
                .push(
                    t(
                        "支持 SVG 图片拖入画布或参考图槽位；最多 4 张参考图",
                        12.0,
                        Weight::Normal,
                        pal.text_secondary,
                    )
                    .line_height(1.45),
                ),
        )
        .width(Fill)
        .height(Fill)
        .center_x(Fill)
        .center_y(Fill)
        .style(move |_| container::Style {
            background: Some(style::solid(alpha(pal.accent_subtle, 0.94))),
            border: style::bd(pal.accent, 1.0, radius::MD),
            ..container::Style::default()
        });
        Stack::with_children([
            container(body).width(Fill).height(Fill).into(),
            container(hint).width(Fill).height(Fill).padding(Padding::new(12.0)).into(),
        ])
        .width(Fill)
        .height(Fill)
        .into()
    } else {
        container(body).width(Fill).height(Fill).into()
    };
    col = col.push(body_el);
    col.into()
}

fn canvas_toolbar<'a>(app: &'a App, canvas_w: f32) -> El<'a> {
    let pal = app.pal;
    let full = canvas_w >= 620.0;
    let pad_x = if canvas_w >= 900.0 { 16.0 } else { 10.0 };

    let view_seg = w_segment_bar(
        pal,
        vec![
            w_segment(
                pal,
                "网格",
                app.studio.view == ViewMode::Grid,
                is_focus(app, &FocusKey::ViewGrid),
                Message::SetView(ViewMode::Grid),
                26.0,
                if full { 10.0 } else { 8.0 },
                12.0,
            ),
            w_segment(
                pal,
                "大图",
                app.studio.view == ViewMode::Large,
                is_focus(app, &FocusKey::ViewLarge),
                Message::SetView(ViewMode::Large),
                26.0,
                if full { 10.0 } else { 8.0 },
                12.0,
            ),
        ],
        26.0,
    );

    let mut left = Row::new().spacing(6).align_y(Alignment::Center).push(view_seg);

    if app.studio.view == ViewMode::Grid {
        let cols_focus = is_focus(app, &FocusKey::ColCycle);
        if full {
            left = left.push(w_button_icon(
                pal,
                Btn::Ghost,
                "columns",
                format!("列数：{}", app.studio.cols.label()),
                Some(Message::CycleCols),
                cols_focus,
                30.0,
                8.0,
                12.0,
                false,
            ));
        } else {
            left = left.push(w_icon_button(
                pal,
                Btn::Ghost,
                "columns",
                Some("切换网格列数"),
                Some(Message::CycleCols),
                cols_focus,
                30.0,
                16.0,
            ));
        }
    }

    left = left.push(hgap(2));

    let filter_seg = w_segment_bar(
        pal,
        vec![
            w_segment(
                pal,
                "全部",
                app.studio.filter == CanvasFilter::All,
                is_focus(app, &FocusKey::Filter(CanvasFilter::All)),
                Message::SetFilter(CanvasFilter::All),
                26.0,
                8.0,
                12.0,
            ),
            w_segment(
                pal,
                "已收藏",
                app.studio.filter == CanvasFilter::Favorite,
                is_focus(app, &FocusKey::Filter(CanvasFilter::Favorite)),
                Message::SetFilter(CanvasFilter::Favorite),
                26.0,
                8.0,
                12.0,
            ),
            w_segment(
                pal,
                "已入库",
                app.studio.filter == CanvasFilter::Archived,
                is_focus(app, &FocusKey::Filter(CanvasFilter::Archived)),
                Message::SetFilter(CanvasFilter::Archived),
                26.0,
                8.0,
                12.0,
            ),
        ],
        26.0,
    );
    left = left.push(filter_seg);

    let sort_focus = is_focus(app, &FocusKey::SortToggle);
    if full {
        left = left.push(w_button_icon(
            pal,
            Btn::Ghost,
            "arrow-up-down",
            app.studio.sort.label(),
            Some(Message::ToggleSort),
            sort_focus,
            30.0,
            8.0,
            12.0,
            false,
        ));
    } else {
        left = left.push(w_icon_button(
            pal,
            Btn::Ghost,
            "arrow-up-down",
            Some("切换排序方式"),
            Some(Message::ToggleSort),
            sort_focus,
            30.0,
            16.0,
        ));
    }

    let compare_active = app.studio.compare.is_some();
    let compare_focus = is_focus(app, &FocusKey::CompareToggle);
    let compare_kind = if compare_active { Btn::Subtle } else { Btn::Ghost };
    if full {
        left = left.push(w_button_icon(
            pal,
            compare_kind,
            "columns",
            if compare_active { "退出对比" } else { "对比" },
            Some(Message::ToggleCompare),
            compare_focus,
            30.0,
            8.0,
            12.0,
            false,
        ));
    } else {
        left = left.push(w_icon_button(
            pal,
            compare_kind,
            "columns",
            Some("对比两张图片"),
            Some(Message::ToggleCompare),
            compare_focus,
            30.0,
            16.0,
        ));
    }

    let visible_count = app
        .active_session()
        .map(|s| app.visible_tile_ids(s).len())
        .unwrap_or(0);
    let right = t_mono(format!("{visible_count} 项"), 12.0, Weight::Normal, pal.text_muted)
        .line_height(1.3);

    let bar = container(
        row![left, hspring(), right]
            .width(Fill)
            .align_y(Alignment::Center),
    )
    .width(Fill)
    .height(Length::Fixed(sz::TOOLBAR))
    .padding(Padding { top: 0.0, bottom: 0.0, left: pad_x, right: pad_x });
    iced::widget::column![
        container(bar).width(Fill).height(Length::Fixed(sz::TOOLBAR)).style(style::fill(pal.bg_surface)),
        hrule(pal),
    ]
    .width(Fill)
    .into()
}

fn selection_bar<'a>(app: &'a App, canvas_w: f32) -> El<'a> {
    let pal = app.pal;
    let n = app.studio.selected.len();
    let savable = app.savable_selected().len();
    let compact = canvas_w < 560.0;

    let mut left = Row::new().spacing(6).align_y(Alignment::Center);
    left = left
        .push(icons::icon("check-circle", 15.0, pal.accent))
        .push(t(format!("已选 {n} 张"), 13.0, Weight::Medium, pal.text_primary).line_height(1.3));
    if !compact {
        left = left.push(
            t(
                if savable > 0 {
                    format!("可入库 {savable} 张")
                } else {
                    "均已入库".into()
                },
                12.0,
                Weight::Normal,
                pal.text_muted,
            )
            .line_height(1.3),
        );
    }

    let mut actions = Row::new().spacing(6).align_y(Alignment::Center);
    actions = actions.push(w_button_icon(
        pal,
        Btn::Secondary,
        "archive",
        if compact { "保存所选".to_string() } else { "保存所选".to_string() },
        if savable > 0 { Some(Message::SaveSelected) } else { None },
        false,
        28.0,
        9.0,
        12.0,
        false,
    ));
    actions = actions.push(if compact {
        w_icon_button(
            pal,
            Btn::Ghost,
            "star",
            Some("收藏所选"),
            Some(Message::FavoriteSelected),
            false,
            28.0,
            15.0,
        )
    } else {
        w_button_icon(
            pal,
            Btn::Ghost,
            "star",
            "收藏",
            Some(Message::FavoriteSelected),
            false,
            28.0,
            8.0,
            12.0,
            false,
        )
    });
    actions = actions.push(if compact {
        w_icon_button(
            pal,
            Btn::Ghost,
            "x",
            Some("取消选择"),
            Some(Message::ClearSelection),
            false,
            28.0,
            15.0,
        )
    } else {
        w_button_icon(
            pal,
            Btn::Ghost,
            "x",
            "取消选择",
            Some(Message::ClearSelection),
            false,
            28.0,
            8.0,
            12.0,
            false,
        )
    });

    let accent_bar = container(Space::new().width(2).height(Fill))
        .width(2)
        .height(Fill)
        .style(style::fill(pal.accent));

    let bar = container(
        row![accent_bar, hgap(10), left, hspring(), actions]
            .width(Fill)
            .height(Fill)
            .align_y(Alignment::Center),
    )
    .width(Fill)
    .height(Length::Fixed(40.0))
    .padding(Padding { top: 0.0, bottom: 0.0, left: 0.0, right: 12.0 })
    .style(move |_| container::Style {
        background: Some(style::solid(pal.bg_raised)),
        border: Border {
            color: pal.border_default,
            width: 1.0,
            radius: 0.0.into(),
        },
        ..container::Style::default()
    });

    iced::widget::column![bar, hrule(pal)].width(Fill).into()
}

fn generation_strip<'a>(app: &'a App) -> El<'a> {
    let pal = app.pal;
    let now = Instant::now();
    let Some(job) = &app.generating else {
        return vgap(0.0);
    };
    let total = job.total();
    let cur = (job.next_index.min(total.saturating_sub(1))) + 1;
    let overall = job.overall_progress(now);
    let stage = job.current_stage(now);
    let elapsed = fmt_elapsed(job.elapsed_ms(now) as u128);
    let bar_w = 120.0;

    // 上面的容器无法裁剪内部圆角，因此改为两层 Stack：底轨 + 前景进度
    let track = container(
        Stack::with_children([
            container(Space::new().width(Fill).height(4))
                .width(Fill)
                .height(Length::Fixed(4.0))
                .style(move |_| container::Style {
                    background: Some(style::solid(pal.bg_active)),
                    border: Border { color: Color::TRANSPARENT, width: 0.0, radius: radius::FULL.into() },
                    ..container::Style::default()
                })
                .into(),
            container(
                container(Space::new().width(Fill).height(4))
                    .width(Fill)
                    .height(Length::Fixed(4.0))
                    .style(move |_| container::Style {
                        background: Some(style::solid(pal.accent)),
                        border: Border { color: Color::TRANSPARENT, width: 0.0, radius: radius::FULL.into() },
                        ..container::Style::default()
                    }),
            )
            .width(Length::Fixed(overall.clamp(0.0, 1.0) * bar_w))
            .height(Length::Fixed(4.0))
            .align_x(alignment::Horizontal::Left)
            .into(),
        ])
        .width(Length::Fixed(bar_w))
        .height(Length::Fixed(4.0)),
    )
    .width(Length::Fixed(bar_w))
    .height(Length::Fixed(4.0));

    let row_content = row![
        icons::icon("sparkles", 15.0, pal.accent),
        hgap(8),
        t("正在生成", 12.5, Weight::Medium, pal.text_primary).line_height(1.3),
        hgap(6),
        t_mono(format!("第 {cur} / {total} 张"), 12.0, Weight::Medium, pal.text_secondary).line_height(1.3),
        hgap(8),
        t(format!("· {stage}"), 12.0, Weight::Normal, pal.text_secondary).line_height(1.3),
        hgap(12),
        track,
        hgap(12),
        t_mono(elapsed, 12.0, Weight::Normal, pal.text_muted).line_height(1.3),
        hspring(),
        w_button_icon(
            pal,
            Btn::Danger,
            "square",
            "取消生成",
            Some(Message::CancelGenerate),
            false,
            28.0,
            10.0,
            12.0,
            false,
        ),
    ]
    .width(Fill)
    .align_y(Alignment::Center);

    container(
        container(row_content)
            .width(Fill)
            .padding(Padding { top: 0.0, bottom: 0.0, left: 12.0, right: 12.0 }),
    )
    .width(Fill)
    .height(Length::Fixed(42.0))
    .align_y(alignment::Vertical::Center)
    .style(move |_| container::Style {
        background: Some(style::solid(pal.accent_subtle)),
        border: style::bd(pal.accent_border, 0.0, 0.0),
        ..container::Style::default()
    })
    .into()
}

fn banner_view<'a>(app: &'a App, banner: &'a Banner) -> El<'a> {
    let pal = app.pal;
    let (fg, bg, icon) = match banner.kind {
        BannerKind::Error => (pal.danger, pal.danger_subtle, "alert-triangle"),
        BannerKind::Warning => (pal.warning, pal.warning_subtle, "alert-triangle"),
        BannerKind::Info => (pal.info, pal.info_subtle, "info"),
    };
    let action_label = if banner.kind != BannerKind::Error {
        None
    } else if banner.retry_tile.is_some() {
        Some("重试该张")
    } else if app.offline {
        Some("检查连接")
    } else {
        None
    };
    let mut right = Row::new().spacing(6).align_y(Alignment::Center);
    if let Some(label) = action_label {
        right = right.push(w_button(
            pal,
            Btn::Secondary,
            label,
            Some(Message::BannerAction),
            false,
            26.0,
            9.0,
            12.0,
            false,
        ));
    }
    right = right.push(w_icon_button(
        pal,
        Btn::Ghost,
        "x",
        Some("关闭提示"),
        Some(Message::DismissBanner),
        false,
        26.0,
        14.0,
    ));

    let card = container(
        row![
            icons::icon(icon, 16.0, fg),
            hgap(8),
            container(t(banner.text.clone(), 12.5, Weight::Normal, pal.text_primary).line_height(1.4))
                .width(Fill),
            hgap(8),
            right,
        ]
        .width(Fill)
        .align_y(Alignment::Center),
    )
    .width(Fill)
    .padding(Padding { top: 6.0, bottom: 6.0, left: 10.0, right: 6.0 })
    .style(move |_| container::Style {
        background: Some(style::solid(bg)),
        border: style::bd(crate::theme::mix(bg, fg, 0.45), 1.0, radius::SM),
        ..container::Style::default()
    });

    container(card)
        .width(Fill)
        .padding(Padding { top: 8.0, bottom: 0.0, left: 12.0, right: 12.0 })
        .into()
}

// ---------------------------------------------------------------------------
// 网格视图
// ---------------------------------------------------------------------------

fn grid_view<'a>(app: &'a App, canvas_w: f32) -> El<'a> {
    let pal = app.pal;
    let Some(session) = app.active_session() else {
        return w_empty(
            pal,
            "sparkles",
            "还没有生成会话",
            "新建一个会话，填写描述与画幅后开始生成。",
            Some(w_button_icon(
                pal,
                Btn::Secondary,
                "plus",
                "新建生成会话",
                Some(Message::NewSession),
                false,
                32.0,
                12.0,
                13.0,
                false,
            )),
        );
    };

    if session.tiles.is_empty() {
        return w_empty(
            pal,
            "sparkles",
            "还没有生成结果",
            "填写生成描述、选择参考图与画幅，然后按 ⌘↵ 开始生成；也可以先填入一段示例描述。",
            Some(w_button_icon(
                pal,
                Btn::Secondary,
                "wand",
                "填入示例描述",
                Some(Message::ExampleBrief),
                false,
                32.0,
                12.0,
                13.0,
                false,
            )),
        );
    }

    let ids = app.visible_tile_ids(session);
    if ids.is_empty() {
        let filter_label = app.studio.filter.label();
        return w_empty(
            pal,
            "search",
            "没有符合条件的图片",
            "当前筛选条件下没有结果，可清除筛选查看全部已完成图片。",
            Some(w_button(
                pal,
                Btn::Secondary,
                "清除筛选",
                Some(Message::SetFilter(CanvasFilter::All)),
                false,
                32.0,
                12.0,
                13.0,
                false,
            )),
        )
        .tap_filter(filter_label);
    }

    let pad = if canvas_w >= 900.0 { 20.0 } else { 14.0 };
    let gap = 12.0;
    let inner_w = (canvas_w - pad * 2.0).max(140.0);
    let desired = app.studio.cols.fixed().unwrap_or_else(|| {
        ((inner_w + gap) / (216.0 + gap)).floor().clamp(1.0, 4.0) as usize
    });
    let mut cols = desired.clamp(1, 4);
    while cols > 1 && (inner_w - gap * (cols as f32 - 1.0)) / (cols as f32) < 126.0 {
        cols -= 1;
    }
    let col_w = ((inner_w - gap * (cols as f32 - 1.0)) / cols as f32).floor();

    let mut rows: Vec<El<'a>> = Vec::new();
    for chunk in ids.chunks(cols) {
        let mut r = Row::new().spacing(gap).align_y(alignment::Vertical::Top);
        for tid in chunk {
            if let Some(tile) = session.tile(*tid) {
                r = r.push(tile_card(app, session, tile, col_w));
            }
        }
        rows.push(r.into());
    }

    let content = Column::with_children(rows)
        .spacing(gap)
        .width(Fill)
        .padding(Padding { top: 14.0, bottom: 28.0, left: pad, right: pad });

    scrollable(content)
        .direction(style::vbar())
        .style(move |_, st| style::scroll_style(pal, st))
        .width(Fill)
        .height(Fill)
        .into()
}

/// 空态筛选提示辅助：在描述后附上当前筛选名（保留简单链式调用）。
trait TapFilter<'a> {
    fn tap_filter(self, label: &'static str) -> Self;
}
impl<'a> TapFilter<'a> for El<'a> {
    fn tap_filter(self, _label: &'static str) -> Self {
        self
    }
}

fn tile_card<'a>(app: &'a App, session: &'a Session, tile: &'a Tile, col_w: f32) -> El<'a> {
    let idx = session
        .tiles
        .iter()
        .position(|t| t.id == tile.id)
        .unwrap_or(0)
        + 1;
    match &tile.state {
        TileState::Done(d) => done_tile(app, session, tile, d, idx, col_w),
        TileState::Pending(p) => pending_tile(app, session, tile, p, idx, col_w),
        TileState::Failed(reason) => failed_tile(app, session, tile, reason, idx, col_w),
    }
}

fn index_badge<'a>(idx: usize, pal: Palette) -> El<'a> {
    let _ = pal;
    container(t_mono(format!("{idx:02}"), 12.0, Weight::Medium, on_media::TEXT).line_height(1.2))
        .padding(Padding { top: 2.0, bottom: 2.0, left: 5.0, right: 5.0 })
        .style(|_| container::Style {
            background: Some(style::solid(on_media::SCRIM)),
            border: Border { color: Color::TRANSPARENT, width: 0.0, radius: radius::XS.into() },
            ..container::Style::default()
        })
        .into()
}

fn done_tile<'a>(
    app: &'a App,
    session: &'a Session,
    tile: &'a Tile,
    d: &'a DoneTile,
    idx: usize,
    col_w: f32,
) -> El<'a> {
    let pal = app.pal;
    let id = tile.id;
    let aspect = tile.aspect(&session.size_option());
    let img_h = (col_w / aspect).clamp(92.0, 460.0);
    let selected = app.studio.selected.contains(&id);
    let focused = is_focus(app, &FocusKey::Tile(id));
    let hovered = app.studio.hover_tile == Some(id);

    let border_color = if focused {
        pal.focus_ring
    } else if selected {
        pal.accent
    } else if hovered {
        pal.border_strong
    } else {
        pal.border_default
    };
    let bw = if focused || selected { 2.0 } else { 1.0 };

    // 左上角：序号 + 收藏标记
    let mut top_left = Row::new().spacing(5).align_y(Alignment::Center).push(index_badge(idx, pal));
    if d.favorite {
        top_left = top_left.push(
            container(icons::icon("star", 12.0, pal.accent))
                .padding(Padding::new(4.0))
                .style(|_| container::Style {
                    background: Some(style::solid(on_media::SCRIM)),
                    border: Border { color: Color::TRANSPARENT, width: 0.0, radius: radius::XS.into() },
                    ..container::Style::default()
                }),
        );
    }

    // 选择圆点按钮（默认仅 hover / focus / 选中时显示；未选中时不绘制对勾）
    let sel_btn = button(
        container(icon_or_space("check", 13.0, pal.on_accent, selected))
        .width(Length::Fixed(20.0))
        .height(Length::Fixed(20.0))
        .center_x(Length::Fixed(20.0))
        .center_y(Length::Fixed(20.0)),
    )
    .on_press(Message::TileSelect(id))
    .padding(0)
    .width(Length::Fixed(22.0))
    .height(Length::Fixed(22.0))
    .style(move |_, status| {
        use button::Status::*;
        let bg = match status {
            Hovered | Pressed => {
                if selected {
                    pal.accent_hover
                } else {
                    on_media::SCRIM_STRONG
                }
            }
            _ => {
                if selected {
                    pal.accent
                } else {
                    on_media::SCRIM_SOFT
                }
            }
        };
        button::Style {
            background: Some(style::solid(bg)),
            text_color: pal.on_accent,
            border: Border {
                color: if selected { pal.accent } else { on_media::WHITE_78 },
                width: if selected { 1.0 } else { 1.5 },
                radius: radius::FULL.into(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    });

    let sel_slot: El<'a> = if selected || hovered || focused {
        sel_btn.into()
    } else {
        Space::new().width(22.0).height(22.0).into()
    };
    let top_overlay: El<'a> = container(
        row![top_left, hspring(), sel_slot]
            .width(Fill)
            .align_y(Alignment::Center),
    )
    .width(Fill)
    .height(Fill)
    .padding(7)
    .align_y(alignment::Vertical::Top)
    .into();

    // 左下角：已入库徽标
    let bottom_overlay: El<'a> = if d.archived.is_some() {
        container(
            row![
                container(
                    row![
                        icons::icon("check-circle", 11.0, on_media::SUCCESS_TEXT),
                        hgap(4),
                        t("已入库", 12.0, Weight::Medium, on_media::TEXT).line_height(1.2),
                    ]
                    .align_y(Alignment::Center),
                )
                .padding(Padding { top: 2.0, bottom: 2.0, left: 5.0, right: 6.0 })
                .style(|_| container::Style {
                    background: Some(style::solid(on_media::SCRIM)),
                    border: Border { color: Color::TRANSPARENT, width: 0.0, radius: radius::XS.into() },
                    ..container::Style::default()
                }),
                hspring(),
            ]
            .width(Fill),
        )
        .width(Fill)
        .height(Fill)
        .padding(7)
        .align_y(alignment::Vertical::Bottom)
        .into()
    } else {
        container(Space::new().width(Fill).height(Fill)).width(Fill).height(Fill).into()
    };

    let art_layer: El<'a> = container(art(d.asset, Fill, Fill, ContentFit::Cover))
        .width(Length::Fixed(col_w))
        .height(Length::Fixed(img_h))
        .style(style::fill(pal.bg_sunken))
        .clip(true)
        .into();

    let image_stack = Stack::with_children([art_layer, top_overlay, bottom_overlay])
        .width(Length::Fixed(col_w))
        .height(Length::Fixed(img_h));

    // 底部元信息条
    let compact_info = col_w < 156.0;
    let meta_left = if compact_info {
        format!("{:.1}s", d.elapsed_ms as f32 / 1000.0)
    } else {
        format!("{} · {:.1}s", d.target_size, d.elapsed_ms as f32 / 1000.0)
    };
    let mut info = Row::new().spacing(5).align_y(Alignment::Center).push(
        t_mono(meta_left, 12.0, Weight::Normal, pal.text_muted).line_height(1.3),
    );
    info = info.push(hspring());
    if d.archived.is_some() && !compact_info {
        info = info.push(
            t("已入库", 12.0, Weight::Medium, pal.success).line_height(1.3),
        );
    } else if d.favorite {
        info = info.push(icons::icon("star", 11.0, pal.accent));
    } else if compact_info && d.archived.is_some() {
        info = info.push(icons::icon("check-circle", 11.0, pal.success));
    }
    let info_bar = container(info)
        .width(Length::Fixed(col_w))
        .height(Length::Fixed(28.0))
        .padding(Padding { top: 0.0, bottom: 0.0, left: 8.0, right: 8.0 })
        .align_y(alignment::Vertical::Center);

    // 出现动效：180ms 淡入 + 4px 上移（降低动效时省略）
    let mut offset = 0.0;
    if !app.config.reduced_motion {
        if let Some(at) = tile.appeared {
            let ms = Instant::now().saturating_duration_since(at).as_millis() as f32;
            if ms < 520.0 {
                offset = ((1.0 - ms / 520.0) * 4.0).round();
            }
        }
    }

    let card = container(
        Column::new()
            .width(Length::Fixed(col_w))
            .push(image_stack)
            .push(info_bar),
    )
    .width(Length::Fixed(col_w))
    .style(move |_| container::Style {
        background: Some(style::solid(pal.bg_surface)),
        border: style::bd(border_color, bw, radius::MD),
        shadow: if hovered && !selected {
            pal.popover_shadow()
        } else {
            Shadow::default()
        },
        ..container::Style::default()
    })
    .clip(true);

    let interactive = mouse_area(card)
        .on_press(Message::TilePreview(id))
        .on_enter(Message::TileHover(Some(id)))
        .on_exit(Message::TileHover(None))
        .interaction(iced::mouse::Interaction::Pointer);

    container(interactive)
        .padding(Padding { top: offset, bottom: 0.0, left: 0.0, right: 0.0 })
        .into()
}

fn pending_tile<'a>(
    app: &'a App,
    session: &'a Session,
    _tile: &'a Tile,
    p: &'a PendingTile,
    idx: usize,
    col_w: f32,
) -> El<'a> {
    let pal = app.pal;
    let aspect = session.size_option().aspect();
    let img_h = (col_w / aspect).clamp(120.0, 460.0);
    let queued = p.stage.contains("排队");
    let pct = format!("{:.0}%", (p.progress * 100.0).clamp(0.0, 100.0));
    let bar_w = (col_w * 0.56).clamp(60.0, 160.0);

    let track = Stack::with_children([
        container(Space::new().width(Fill).height(4))
            .width(Fill)
            .height(Length::Fixed(4.0))
            .style(move |_| container::Style {
                background: Some(style::solid(pal.bg_active)),
                border: Border { color: Color::TRANSPARENT, width: 0.0, radius: radius::FULL.into() },
                ..container::Style::default()
            })
            .into(),
        container(
            container(Space::new().width(Fill).height(4))
                .width(Fill)
                .height(Length::Fixed(4.0))
                .style(move |_| container::Style {
                    background: Some(style::solid(pal.accent)),
                    border: Border { color: Color::TRANSPARENT, width: 0.0, radius: radius::FULL.into() },
                    ..container::Style::default()
                }),
        )
        .width(Length::Fixed((p.progress.clamp(0.0, 1.0) * bar_w).max(1.0)))
        .height(Length::Fixed(4.0))
        .align_x(alignment::Horizontal::Left)
        .into(),
    ])
    .width(Length::Fixed(bar_w))
    .height(Length::Fixed(4.0));

    let center = Column::new()
        .spacing(8)
        .align_x(Alignment::Center)
        .push(
            container(icons::icon(if queued { "clock" } else { "sparkles" }, 20.0, pal.accent))
                .width(Length::Fixed(40.0))
                .height(Length::Fixed(40.0))
                .center_x(Length::Fixed(40.0))
                .center_y(Length::Fixed(40.0))
                .style(move |_| container::Style {
                    background: Some(style::solid(pal.accent_subtle)),
                    border: style::bd(pal.accent_border, 1.0, radius::FULL),
                    ..container::Style::default()
                }),
        )
        .push(t_mono(if queued { "—".to_string() } else { pct }, 15.0, Weight::Medium, pal.text_primary).line_height(1.25))
        .push(t(p.stage, 12.0, Weight::Normal, pal.text_secondary).line_height(1.35))
        .push(vgap(2))
        .push(track);

    let top_overlay: El<'a> = container(
        row![index_badge(idx, pal), hspring()].width(Fill),
    )
    .width(Fill)
    .height(Fill)
    .padding(7)
    .align_y(alignment::Vertical::Top)
    .into();
    let center_overlay: El<'a> = container(center)
        .width(Fill)
        .height(Fill)
        .center_x(Fill)
        .center_y(Fill)
        .into();

    let image_stack = Stack::with_children([
        container(Space::new().width(Fill).height(Fill))
            .width(Length::Fixed(col_w))
            .height(Length::Fixed(img_h))
            .style(move |_| container::Style {
                background: Some(style::solid(pal.bg_surface)),
                ..container::Style::default()
            })
            .into(),
        top_overlay,
        center_overlay,
    ])
    .width(Length::Fixed(col_w))
    .height(Length::Fixed(img_h));

    let info = container(
        row![
            t(format!("生成中 · {}", if queued { "排队" } else { "采样" }), 12.0, Weight::Normal, pal.text_muted)
                .line_height(1.3),
            hspring(),
            t_mono(session.size_option().compact(), 12.0, Weight::Normal, pal.text_disabled).line_height(1.3),
        ]
        .width(Fill)
        .align_y(Alignment::Center),
    )
    .width(Length::Fixed(col_w))
    .height(Length::Fixed(28.0))
    .padding(Padding { top: 0.0, bottom: 0.0, left: 8.0, right: 8.0 })
    .align_y(alignment::Vertical::Center);

    let card = container(Column::new().width(Length::Fixed(col_w)).push(image_stack).push(info))
        .width(Length::Fixed(col_w))
        .style(move |_| container::Style {
            background: Some(style::solid(pal.bg_surface)),
            border: style::bd(pal.border_default, 1.0, radius::MD),
            ..container::Style::default()
        })
        .clip(true);
    card.into()
}

fn failed_tile<'a>(
    app: &'a App,
    session: &'a Session,
    tile: &'a Tile,
    reason: &'a str,
    idx: usize,
    col_w: f32,
) -> El<'a> {
    let pal = app.pal;
    let id = tile.id;
    let aspect = session.size_option().aspect();
    let img_h = (col_w / aspect).clamp(120.0, 460.0);
    let focused = is_focus(app, &FocusKey::Tile(id));

    let center = Column::new()
        .spacing(6)
        .align_x(Alignment::Center)
        .max_width((col_w - 32.0).max(90.0))
        .push(icons::icon("alert-triangle", 22.0, pal.danger))
        .push(t("生成失败", 13.0, Weight::Medium, pal.text_primary).line_height(1.3))
        .push(
            t(ellipsize(reason, 22), 12.0, Weight::Normal, pal.text_secondary)
                .line_height(1.45)
                .align_x(alignment::Horizontal::Center),
        )
        .push(vgap(2))
        .push(w_button(
            pal,
            Btn::Secondary,
            "重试该张",
            Some(Message::TileRetry(id)),
            false,
            28.0,
            10.0,
            12.0,
            false,
        ));

    let top_overlay: El<'a> = container(row![index_badge(idx, pal), hspring()].width(Fill))
        .width(Fill)
        .height(Fill)
        .padding(7)
        .align_y(alignment::Vertical::Top)
        .into();
    let center_overlay: El<'a> = container(center)
        .width(Fill)
        .height(Fill)
        .center_x(Fill)
        .center_y(Fill)
        .padding(Padding { top: 14.0, bottom: 0.0, left: 8.0, right: 8.0 })
        .into();

    let image_stack = Stack::with_children([
        container(Space::new().width(Fill).height(Fill))
            .width(Length::Fixed(col_w))
            .height(Length::Fixed(img_h))
            .style(move |_| container::Style {
                background: Some(style::solid(pal.danger_subtle)),
                ..container::Style::default()
            })
            .into(),
        top_overlay,
        center_overlay,
    ])
    .width(Length::Fixed(col_w))
    .height(Length::Fixed(img_h));

    let info = container(
        row![
            t("未生成 · 可重试", 12.0, Weight::Normal, pal.text_muted).line_height(1.3),
            hspring(),
            t_mono(session.size_option().compact(), 12.0, Weight::Normal, pal.text_disabled).line_height(1.3),
        ]
        .width(Fill)
        .align_y(Alignment::Center),
    )
    .width(Length::Fixed(col_w))
    .height(Length::Fixed(28.0))
    .padding(Padding { top: 0.0, bottom: 0.0, left: 8.0, right: 8.0 })
    .align_y(alignment::Vertical::Center);

    let card = container(Column::new().width(Length::Fixed(col_w)).push(image_stack).push(info))
        .width(Length::Fixed(col_w))
        .style(move |_| container::Style {
            background: Some(style::solid(pal.bg_surface)),
            border: style::bd(
                if focused { pal.focus_ring } else { mix(pal.danger, pal.border_default, 0.45) },
                if focused { 2.0 } else { 1.0 },
                radius::MD,
            ),
            ..container::Style::default()
        })
        .clip(true);
    card.into()
}

// ---------------------------------------------------------------------------
// 大图视图
// ---------------------------------------------------------------------------

fn large_view<'a>(app: &'a App, canvas_w: f32) -> El<'a> {
    let pal = app.pal;
    let Some(session) = app.active_session() else {
        return w_empty(pal, "image", "没有可查看的会话", "请先在历史面板中选择或新建一个生成会话。", None);
    };
    let done_ids: Vec<TileId> = app
        .visible_tile_ids(session)
        .into_iter()
        .filter(|id| session.tile(*id).map(|t| t.state.is_done()).unwrap_or(false))
        .collect();
    if done_ids.is_empty() {
        let has_pending = session.pending_count() > 0;
        return w_empty(
            pal,
            if has_pending { "sparkles" } else { "image" },
            if has_pending { "结果生成中" } else { "还没有可查看的图片" },
            if has_pending {
                "完成的图片会自动出现在这里，请稍候。"
            } else {
                "切换到网格视图或先生成一组图片。"
            },
            if has_pending {
                None
            } else {
                Some(w_button(
                    pal,
                    Btn::Secondary,
                    "切换到网格",
                    Some(Message::SetView(ViewMode::Grid)),
                    false,
                    32.0,
                    12.0,
                    13.0,
                    false,
                ))
            },
        );
    }

    let cur_id = app
        .studio
        .large_tile
        .filter(|id| done_ids.contains(id))
        .unwrap_or(done_ids[0]);
    let Some(tile) = session.tile(cur_id) else {
        return vgap(0.0);
    };
    let Some(d) = tile.done() else {
        return vgap(0.0);
    };
    let aspect = tile.aspect(&session.size_option());
    let pad = if canvas_w >= 800.0 { 24.0 } else { 16.0 };
    let avail_w = (canvas_w - pad * 2.0 - 2.0).max(180.0);
    let max_h = (app.window_size.height * 0.46).clamp(240.0, 560.0);
    let mut w = avail_w.min(820.0);
    let mut h = w / aspect;
    if h > max_h {
        h = max_h;
        w = h * aspect;
    }
    let w = w.floor();
    let h = h.floor();
    let pos = done_ids.iter().position(|x| *x == cur_id).unwrap_or(0) + 1;
    let selected = app.studio.selected.contains(&cur_id);

    let image = container(
        mouse_area(
            container(art(d.asset, Fill, Fill, ContentFit::Cover))
                .width(Length::Fixed(w))
                .height(Length::Fixed(h))
                .style(style::fill(pal.bg_sunken))
                .clip(true),
        )
        .on_press(Message::TilePreview(cur_id))
        .interaction(iced::mouse::Interaction::ZoomIn),
    )
    .width(Length::Fixed(w))
    .height(Length::Fixed(h))
    .style(move |_| container::Style {
        background: Some(style::solid(pal.bg_sunken)),
        border: style::bd(pal.border_default, 1.0, radius::MD),
        shadow: pal.popover_shadow(),
        ..container::Style::default()
    })
    .clip(true);

    let mut meta_row = Row::new().spacing(8).align_y(Alignment::Center);
    meta_row = meta_row
        .push(
            t(ellipsize(&session.title, 22), 14.0, Weight::Medium, pal.text_primary).line_height(1.35),
        )
        .push(hspring())
        .push(t_mono(format!("第 {pos} / {} 张", done_ids.len()), 12.0, Weight::Normal, pal.text_muted).line_height(1.3));

    let info_line = Row::new().spacing(10).align_y(Alignment::Center)
        .push(t_mono(format!("{} × {}", d.target_size.replace('x', " × "), ""), 12.0, Weight::Normal, pal.text_muted).line_height(1.3))
        .push(t("·", 12.0, Weight::Normal, pal.text_disabled))
        .push(t_mono(format!("{:.2}s", d.elapsed_ms as f32 / 1000.0), 12.0, Weight::Normal, pal.text_muted).line_height(1.3))
        .push(t("·", 12.0, Weight::Normal, pal.text_disabled))
        .push(t_mono(format!("种子 {}", crate::theme::fmt_thousands(d.seed)), 12.0, Weight::Normal, pal.text_muted).line_height(1.3))
        .push(t("·", 12.0, Weight::Normal, pal.text_disabled))
        .push(t(d.created, 12.0, Weight::Normal, pal.text_muted).line_height(1.3));

    let archived_text = d
        .archived
        .as_ref()
        .map(|a| format!("已入库 · {} / {}", a.character_name, a.group_name));
    let mut actions = Row::new().spacing(6).align_y(Alignment::Center);
    actions = actions.push(w_button_icon(
        pal,
        Btn::Secondary,
        "star",
        if d.favorite { "取消收藏" } else { "收藏" },
        Some(Message::TileFavorite(cur_id)),
        false,
        30.0,
        9.0,
        12.0,
        false,
    ));
    if let Some(txt) = &archived_text {
        actions = actions.push(w_badge(pal, txt.clone(), pal.success, pal.success_subtle, Some("check-circle")));
    } else {
        actions = actions.push(w_button_icon(
            pal,
            Btn::Secondary,
            "archive",
            "保存所选",
            Some(Message::TileSave(cur_id)),
            false,
            30.0,
            9.0,
            12.0,
            false,
        ));
    }
    actions = actions.push(w_button_icon(
        pal,
        Btn::Ghost,
        if selected { "check-circle" } else { "square" },
        if selected { "已加入所选" } else { "加入所选" },
        Some(Message::TileSelect(cur_id)),
        false,
        30.0,
        9.0,
        12.0,
        false,
    ));
    actions = actions.push(w_button_icon(
        pal,
        Btn::Ghost,
        "maximize",
        "预览",
        Some(Message::TilePreview(cur_id)),
        false,
        30.0,
        9.0,
        12.0,
        false,
    ));

    let mut thumb_row = Row::new().spacing(8).align_y(Alignment::Center);
    for id in &done_ids {
        if let Some(t) = session.tile(*id) {
            if let Some(td) = t.done() {
                let active = *id == cur_id;
                let thumb = button(
                    container(art(td.asset, Length::Fixed(58.0), Length::Fixed(58.0), ContentFit::Cover))
                        .width(Length::Fixed(62.0))
                        .height(Length::Fixed(62.0))
                        .style(move |_| container::Style {
                            background: Some(style::solid(pal.bg_sunken)),
                            border: style::bd(
                                if active { pal.accent } else { pal.border_default },
                                if active { 2.0 } else { 1.0 },
                                radius::SM,
                            ),
                            ..container::Style::default()
                        })
                        .clip(true),
                )
                .on_press(Message::LargePick(*id))
                .padding(0)
                .style(move |_, _| button::Style {
                    background: None,
                    text_color: pal.text_primary,
                    border: Border::default(),
                    shadow: Shadow::default(),
                    snap: true,
                });
                thumb_row = thumb_row.push(thumb);
            }
        }
    }

    let scroll_body = Column::new()
        .width(Fill)
        .spacing(12)
        .align_x(Alignment::Center)
        .push(image)
        .push(
            Column::new()
                .width(Length::Fixed(w))
                .spacing(6)
                .push(meta_row)
                .push(info_line)
                .push(vgap(2))
                .push(actions),
        );

    let strip: El<'a> = container(
        scrollable(thumb_row)
            .direction(style::hbar())
            .style(move |_, st| style::scroll_style(pal, st))
            .width(Fill),
    )
    .width(Fill)
    .padding(Padding { top: 8.0, bottom: 8.0, left: pad, right: pad })
    .style(style::fill(pal.bg_surface))
    .into();

    let content = Column::new()
        .width(Fill)
        .align_x(Alignment::Center)
        .padding(Padding { top: 16.0, bottom: 20.0, left: pad, right: pad })
        .push(scroll_body)
        .push(hspring());

    let top_step = container(
        row![
            w_icon_button(
                pal,
                Btn::Ghost,
                "chevron-left",
                Some("上一张"),
                if pos > 1 { Some(Message::LargeStep(-1)) } else { None },
                false,
                28.0,
                16.0,
            ),
            w_icon_button(
                pal,
                Btn::Ghost,
                "chevron-right",
                Some("下一张"),
                if pos < done_ids.len() { Some(Message::LargeStep(1)) } else { None },
                false,
                28.0,
                16.0,
            ),
        ]
        .align_y(Alignment::Center),
    )
    .width(Fill)
    .padding(Padding { top: 10.0, bottom: 0.0, left: 0.0, right: 0.0 });

    let mut wrap = Column::new().width(Fill).height(Fill);
    wrap = wrap.push(
        container(
            Column::new()
                .width(Fill)
                .align_x(Alignment::Center)
                .push(container(top_step).width(Fill).padding(Padding { top: 0.0, bottom: 0.0, left: pad, right: pad }))
                .push(scrollable(content)
                    .direction(style::vbar())
                    .style(move |_, st| style::scroll_style(pal, st))
                    .width(Fill)
                    .height(Fill)),
        )
        .width(Fill)
        .height(Fill),
    );
    wrap = wrap.push(hrule(pal)).push(strip)
        .push(hrule(pal));
    wrap.into()
}

// ---------------------------------------------------------------------------
// 对比视图
// ---------------------------------------------------------------------------

struct CompareProgram {
    left: Option<iced::widget::svg::Handle>,
    right: Option<iced::widget::svg::Handle>,
    ratio: f32,
    pal: Palette,
}

#[derive(Default)]
struct CompareCanvasState {
    dragging: bool,
}

impl canvas::Program<Message> for CompareProgram {
    type State = CompareCanvasState;

    fn update(
        &self,
        state: &mut Self::State,
        event: &canvas::Event,
        bounds: Rectangle,
        cursor: iced::mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        use iced::mouse::{Button, Event as MouseEvent};
        match event {
            iced::Event::Mouse(MouseEvent::ButtonPressed(Button::Left)) => {
                if let Some(p) = cursor.position_in(bounds) {
                    state.dragging = true;
                    let r = (p.x / bounds.width.max(1.0)).clamp(0.06, 0.94);
                    return Some(canvas::Action::publish(Message::CompareDrag(r)).and_capture());
                }
                None
            }
            iced::Event::Mouse(MouseEvent::CursorMoved { .. }) => {
                if state.dragging {
                    if let Some(p) = cursor.position_in(bounds) {
                        let r = (p.x / bounds.width.max(1.0)).clamp(0.06, 0.94);
                        return Some(canvas::Action::publish(Message::CompareDrag(r)).and_capture());
                    }
                }
                None
            }
            iced::Event::Mouse(MouseEvent::ButtonReleased(Button::Left)) => {
                if state.dragging {
                    state.dragging = false;
                    return Some(canvas::Action::capture());
                }
                None
            }
            _ => None,
        }
    }

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let pal = self.pal;
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let size = bounds.size();

        // 底色
        frame.fill_rectangle(Point::ORIGIN, size, pal.bg_sunken);

        let split = (size.width * self.ratio.clamp(0.06, 0.94)).round();
        let full = Rectangle::new(Point::ORIGIN, size);

        // 左侧图片（裁剪到分割线左边）
        if let Some(handle) = &self.left {
            frame.with_clip(
                Rectangle::new(Point::ORIGIN, Size::new(split.max(0.0), size.height)),
                |f| {
                    f.draw_svg(full, iced::advanced::svg::Svg::new(handle.clone()));
                },
            );
        } else {
            frame.with_clip(
                Rectangle::new(Point::ORIGIN, Size::new(split.max(0.0), size.height)),
                |f| {
                    f.fill_rectangle(Point::ORIGIN, size, pal.bg_sunken);
                },
            );
        }

        // 右侧图片（裁剪到分割线右边）
        let right_clip = Rectangle::new(
            Point::new(split, 0.0),
            Size::new((size.width - split).max(0.0), size.height),
        );
        if let Some(handle) = &self.right {
            frame.with_clip(right_clip, |f| {
                f.draw_svg(full, iced::advanced::svg::Svg::new(handle.clone()));
            });
        } else {
            frame.with_clip(right_clip, |f| {
                f.fill_rectangle(Point::ORIGIN, size, pal.bg_active);
            });
        }

        // 左右轻微压暗遮罩以突出分割线
        frame.fill_rectangle(
            Point::ORIGIN,
            Size::new(split, size.height),
            on_media::DIFF_DIM_LEFT,
        );
        frame.fill_rectangle(
            Point::new(split, 0.0),
            Size::new(size.width - split, size.height),
            on_media::DIFF_DIM_RIGHT,
        );

        // 分割线
        frame.fill_rectangle(
            Point::new(split - 1.0, 0.0),
            Size::new(2.0, size.height),
            pal.accent,
        );

        // 圆形拖柄 + 左右箭头
        let cy = size.height / 2.0;
        let r = 15.0;
        frame.fill_rectangle(
            Point::new(split - r, cy - r),
            Size::new(r * 2.0, r * 2.0),
            pal.accent,
        );
        // 用两条小竖线 + 折线模拟左右箭头（避免依赖圆路径描边）
        for (dir, x) in [(-1.0_f32, split - 5.0), (1.0, split + 5.0)] {
            let tip_x = x + dir * 4.0;
            frame.fill_rectangle(
                Point::new(x.min(tip_x) - 0.75, cy - 6.0),
                Size::new(1.5, 12.0),
                pal.on_accent,
            );
            // 箭头两翼
            let wing = Rectangle::new(Point::new(tip_x - 2.5, cy - 1.0), Size::new(5.0, 2.0));
            frame.fill_rectangle(wing.position(), wing.size(), pal.on_accent);
        }

        // A / B 标签
        let label = |content: &str, x: f32| {
            let mut text = canvas::Text::default();
            text.content = content.to_string();
            text.position = Point::new(x, 14.0);
            text.color = on_media::TEXT;
            text.size = iced::Pixels(11.0);
            text.font = mono(Weight::Medium);
            text
        };
        frame.fill_rectangle(
            Point::new(12.0, 12.0),
            Size::new(64.0, 22.0),
            on_media::SCRIM_LABEL,
        );
        frame.fill_text(label("A · 左图", 20.0));
        frame.fill_rectangle(
            Point::new(split + 12.0, 12.0),
            Size::new(64.0, 22.0),
            on_media::SCRIM_LABEL,
        );
        frame.fill_text(label("B · 右图", split + 20.0));

        vec![frame.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        _state: &Self::State,
        bounds: Rectangle,
        cursor: iced::mouse::Cursor,
    ) -> iced::mouse::Interaction {
        if cursor.is_over(bounds) {
            iced::mouse::Interaction::ResizingHorizontally
        } else {
            iced::mouse::Interaction::default()
        }
    }
}

fn compare_view<'a>(app: &'a App, canvas_w: f32) -> El<'a> {
    let pal = app.pal;
    let Some(session) = app.active_session() else {
        return vgap(0.0);
    };
    let Some(cmp) = app.studio.compare.as_ref() else {
        return vgap(0.0);
    };
    let left_tile = session.tile(cmp.left).and_then(|t| t.done());
    let right_tile = session.tile(cmp.right).and_then(|t| t.done());
    let left_idx = session.tiles.iter().position(|t| t.id == cmp.left).unwrap_or(0) + 1;
    let right_idx = session.tiles.iter().position(|t| t.id == cmp.right).unwrap_or(0) + 1;

    let program = CompareProgram {
        left: left_tile.and_then(|d| assets::handle(d.asset)),
        right: right_tile.and_then(|d| assets::handle(d.asset)),
        ratio: cmp.ratio,
        pal,
    };

    let pad = if canvas_w >= 800.0 { 20.0 } else { 12.0 };
    let max_h = (app.window_size.height * 0.58).clamp(260.0, 560.0);
    let stage_h = max_h;

    let title_bar = container(
        row![
            icons::icon("columns", 15.0, pal.accent),
            hgap(8),
            t("对比模式", 13.0, Weight::Medium, pal.text_primary).line_height(1.3),
            hgap(8),
            t("左右拖动中线，对照两张结果", 12.0, Weight::Normal, pal.text_muted).line_height(1.3),
            hspring(),
            t_mono(format!("{:.0}% / {:.0}%", cmp.ratio * 100.0, (1.0 - cmp.ratio) * 100.0), 12.0, Weight::Normal, pal.text_muted).line_height(1.3),
            hgap(8),
            w_button_icon(
                pal,
                Btn::Ghost,
                "x",
                "退出对比",
                Some(Message::CloseCompare),
                false,
                28.0,
                9.0,
                12.0,
                false,
            ),
        ]
        .width(Fill)
        .align_y(Alignment::Center),
    )
    .width(Fill)
    .padding(Padding { top: 10.0, bottom: 0.0, left: pad, right: pad });

    let stage = container(
        canvas::Canvas::new(program)
            .width(Fill)
            .height(Fill),
    )
    .width(Fill)
    .height(Length::Fixed(stage_h))
    .style(move |_| container::Style {
        background: Some(style::solid(pal.bg_sunken)),
        border: style::bd(pal.border_default, 1.0, radius::MD),
        ..container::Style::default()
    })
    .clip(true);

    let side_meta = |idx: usize, d: Option<&'a DoneTile>, tag: &'a str, tag_color: Color| -> El<'a> {
        let mut col = Column::new().spacing(4).width(Fill);
        let mut head = Row::new().spacing(6).align_y(Alignment::Center);
        head = head
            .push(w_badge(pal, tag, tag_color, mix(pal.bg_sunken, tag_color, 0.14), None))
            .push(t_mono(format!("#{idx:02}"), 12.0, Weight::Medium, pal.text_secondary).line_height(1.3));
        col = col.push(head);
        if let Some(d) = d {
            col = col
                .push(t_mono(format!("{} · {:.2}s", d.target_size, d.elapsed_ms as f32 / 1000.0), 12.0, Weight::Normal, pal.text_secondary).line_height(1.3))
                .push(t_mono(format!("种子 {}", crate::theme::fmt_thousands(d.seed)), 12.0, Weight::Normal, pal.text_muted).line_height(1.3));
        }
        col.into()
    };

    let meta_row = row![
        side_meta(left_idx, left_tile, "A 左图", pal.info),
        hgap(16),
        vrule(pal),
        hgap(16),
        side_meta(right_idx, right_tile, "B 右图", pal.accent),
    ]
    .width(Fill)
    .height(Length::Fixed(58.0))
    .padding(Padding { top: 0.0, bottom: 0.0, left: 0.0, right: 0.0 })
    .align_y(Alignment::Center);

    let body = Column::new()
        .width(Fill)
        .spacing(10)
        .push(container(title_bar).width(Fill).padding(Padding { top: 0.0, bottom: 0.0, left: 0.0, right: 0.0 }))
        .push(stage)
        .push(
            container(meta_row)
                .width(Fill)
                .padding(Padding { top: 0.0, bottom: 0.0, left: 22.0, right: 22.0 }),
        );

    scrollable(
        container(body)
            .width(Fill)
            .padding(Padding { top: 8.0, bottom: 10.0, left: pad, right: pad }),
    )
    .direction(style::vbar())
    .style(move |_, st| style::scroll_style(pal, st))
    .width(Fill)
    .height(Fill)
    .into()
}

// __END__


