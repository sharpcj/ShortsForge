//! 时间驱动逻辑：生成进度、扩写、保存、Toast 自动消失、自动化脚本与截图落盘。

use std::time::Instant;

use iced::widget::text_editor;
use iced::{window, Size, Task};

use crate::app::{
    App, ArchiveRef, Banner, BannerKind, CanvasFilter, CompareState, DoneTile, ExpandState,
    GenCandidate, GenExpand, Modal, Notification, SaveStatus, TileId, TileState, ToastAction,
    ToastKind, ViewMode,
};
use crate::auto::AutoStep;
use crate::message::Message;
use crate::model::{self, Group, LibImage};

/// 生成占位瓦片与批次结束后的统一收尾。
pub fn tick(app: &mut App, now: Instant) -> Task<Message> {
    progress_generation(app, now);
    progress_expand(app, now);
    progress_save(app, now);
    progress_image_gen(app, now);
    expire_toasts(app, now);
    let auto_task = drive_auto(app, now);
    auto_task
}

// ---------------------------------------------------------------------------
// 生成进度
// ---------------------------------------------------------------------------

fn progress_generation(app: &mut App, now: Instant) {
    if app.generating.is_none() {
        return;
    }

    // 1. 找出本 tick 内完成的图片，并推进任务游标
    let mut completed: Vec<(usize, TileId, u32)> = Vec::new();
    let mut session_id = 0u64;
    let mut fail_index: Option<usize> = None;
    let mut batch_done = false;

    if let Some(job) = app.generating.as_mut() {
        session_id = job.session_id;
        fail_index = job.fail_index;
        let elapsed = job.elapsed_ms(now);
        while job.next_index < job.tile_ids.len() {
            let end = job.image_started_offset_ms + job.per_image_ms;
            if elapsed >= end {
                let idx = job.next_index;
                let tid = job.tile_ids[idx];
                let dur = (end - job.image_started_offset_ms) as u32;
                completed.push((idx, tid, dur));
                job.next_index += 1;
                job.image_started_offset_ms = end;
            } else {
                break;
            }
        }
        batch_done = job.next_index >= job.tile_ids.len();
    }

    // 2. 写入完成 / 失败瓦片
    let mut failed_now: Option<(usize, TileId)> = None;
    for (idx, tid, dur) in &completed {
        if fail_index == Some(*idx) {
            if let Some(s) = app.session_mut(session_id) {
                if let Some(t) = s.tile_mut(*tid) {
                    t.state = TileState::Failed("引擎返回超时，未返回图片".into());
                }
            }
            failed_now = Some((*idx, *tid));
            continue;
        }
        let (pool, size_value) = match app.session(session_id) {
            Some(s) => {
                let size = s.size_option();
                (model::pool_for(&s.brief_text(), &s.prompt_text(), size), size.value)
            }
            None => (&model::POOL_FALLBACK[..], "1024x1024"),
        };
        let seed = app.next_seed();
        let asset = pool[(seed as usize + *idx) % pool.len()];
        if let Some(s) = app.session_mut(session_id) {
            if let Some(t) = s.tile_mut(*tid) {
                t.state = TileState::Done(DoneTile {
                    asset,
                    favorite: false,
                    archived: None,
                    seed,
                    elapsed_ms: *dur,
                    created: "刚刚",
                    target_size: size_value,
                });
                t.appeared = Some(now);
            }
        }
    }

    // 失败瓦片立即给出顶部内联错误条（仅当该会话处于激活状态）
    if let Some((idx, tid)) = failed_now {
        if app.studio.active_session == session_id {
            app.studio.banner = Some(Banner {
                kind: BannerKind::Error,
                text: format!(
                    "第 {} 张生成失败：引擎返回超时，未返回图片。可重试该张，不影响其他结果。",
                    idx + 1
                ),
                retry_tile: Some(tid),
            });
        }
    }

    // 3. 同步正在生成的占位瓦片进度
    sync_pending(app, now);

    // 4. 整批完成收尾
    if batch_done {
        let Some(job) = app.generating.take() else {
            return;
        };
        let total = job.total();
        let failed_count = fail_index.map(|_| 1).unwrap_or(0);
        let done_count = total.saturating_sub(failed_count);
        let session_id = job.session_id;

        let mut title_for_note = "生成会话".to_string();
        if let Some(s) = app.session_mut(session_id) {
            if !job.retry {
                s.cancelled = false;
                if s.title.trim().is_empty() || s.title.starts_with("未命名生成") {
                    let brief = s.brief_text();
                    let prompt = s.prompt_text();
                    let src = if !brief.trim().is_empty() { brief } else { prompt };
                    s.title = auto_title(&src);
                }
            }
            title_for_note = s.title.clone();
        }

        if job.retry {
            if failed_now.is_none() {
                if let Some(b) = app.studio.banner.as_ref() {
                    if app.studio.active_session == session_id
                        && b.retry_tile.map(|t| job.tile_ids.contains(&t)).unwrap_or(false)
                    {
                        app.studio.banner = None;
                    }
                }
                app.push_toast(ToastKind::Success, "重试成功，已生成 1 张图片", None);
                push_note(
                    app,
                    "check-circle",
                    &format!("「{title_for_note}」重试成功"),
                    "失败的那一张已重新生成，可继续筛选或保存。",
                    ToastKind::Success,
                );
            } else {
                app.push_toast(ToastKind::Error, "重试失败，请稍后再试", None);
            }
        } else if failed_count > 0 && done_count > 0 {
            app.push_toast(
                ToastKind::Info,
                format!("已生成 {done_count} 张，{failed_count} 张失败"),
                None,
            );
            push_note(
                app,
                "alert-triangle",
                &format!("「{title_for_note}」有 {failed_count} 张失败"),
                &format!("成功 {done_count} 张；失败原因：引擎返回超时。可在画布中重试该张。"),
                ToastKind::Error,
            );
        } else if failed_count > 0 && done_count == 0 {
            app.push_toast(ToastKind::Error, "生成失败，请检查引擎后重试", None);
            push_note(
                app,
                "alert-triangle",
                &format!("「{title_for_note}」生成失败"),
                "引擎返回超时，未返回图片。可重试，或到任务中心查看记录。",
                ToastKind::Error,
            );
        } else {
            app.push_toast(
                ToastKind::Success,
                format!("已生成 {done_count} 张图片"),
                None,
            );
            push_note(
                app,
                "sparkles",
                &format!("「{title_for_note}」已生成 {done_count} 张"),
                "结果已加入当前画布，可选择满意的图片保存到角色分组。",
                ToastKind::Success,
            );
        }
    }
}

fn sync_pending(app: &mut App, now: Instant) {
    let Some(job) = app.generating.as_ref() else {
        return;
    };
    let cur = job.next_index;
    let prog = job.current_progress(now);
    let stage = job.current_stage(now);
    let ids = job.tile_ids.clone();
    let sid = job.session_id;
    if let Some(s) = app.session_mut(sid) {
        for (i, tid) in ids.iter().enumerate() {
            if let Some(t) = s.tile_mut(*tid) {
                if let TileState::Pending(p) = &mut t.state {
                    if i == cur {
                        p.progress = prog;
                        p.stage = stage;
                    } else if i > cur {
                        p.progress = 0.0;
                        p.stage = "排队等待中";
                    }
                }
            }
        }
    }
}

/// 默认标题：取描述前 14 个字符 + 省略号。
pub fn auto_title(src: &str) -> String {
    let clean: String = src
        .chars()
        .filter(|c| !c.is_control())
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let clean = clean.trim();
    let chars: Vec<char> = clean.chars().collect();
    if chars.is_empty() {
        return "未命名生成".into();
    }
    let take = 14.min(chars.len());
    let mut out: String = chars[..take].iter().collect();
    if chars.len() > take {
        out.push('…');
    }
    out
}

fn push_note(
    app: &mut App,
    icon: &'static str,
    title: &str,
    body: &str,
    tone: ToastKind,
) {
    let id = app.next_id();
    app.notifications.insert(
        0,
        Notification {
            id,
            icon,
            title: title.to_string(),
            body: body.to_string(),
            time: "刚刚",
            read: false,
            tone,
        },
    );
    app.notifications.truncate(8);
}

// ---------------------------------------------------------------------------
// AI 扩写
// ---------------------------------------------------------------------------

fn progress_expand(app: &mut App, now: Instant) {
    if app.expand != ExpandState::Loading {
        return;
    }
    let wait_ms = if fast_mode() { 500 } else { 1200 };
    let elapsed = app
        .expand_started
        .map(|t| now.saturating_duration_since(t).as_millis() as u64)
        .unwrap_or(0);
    if elapsed < wait_ms {
        return;
    }
    if app.offline {
        app.expand = ExpandState::Failed("引擎离线，无法扩写；恢复连接后重试。".into());
        app.expand_started = None;
        return;
    }
    if app.fail_expand_once {
        app.fail_expand_once = false;
        app.expand = ExpandState::Failed("扩写服务暂时不可用，请重试。".into());
        app.expand_started = None;
        return;
    }
    let sid = app.expand_session.unwrap_or(app.studio.active_session);
    if let Some(s) = app.session_mut(sid) {
        let size = s.size_option();
        let text = model::build_expanded_prompt(&s.brief_text(), &s.refs, size);
        s.prompt = text_editor::Content::with_text(&text);
    }
    app.expand = ExpandState::Idle;
    app.expand_started = None;
    app.expand_session = None;
}

fn fast_mode() -> bool {
    std::env::var("SF_FAST").ok().as_deref() == Some("1")
}

// ---------------------------------------------------------------------------
// 角色详情 · AI 生成图片弹窗（模拟 H3-Maker Worker 异步执行）
// ---------------------------------------------------------------------------

fn progress_image_gen(app: &mut App, now: Instant) {
    let wait_expand = if fast_mode() { 500 } else { 1200 };
    let wait_gen = if fast_mode() { 900 } else { 1800 };

    // 1) AI 提示词扩写
    let due_expand = app
        .image_gen
        .as_ref()
        .map(|s| {
            s.expand == GenExpand::Loading
                && s.expand_started
                    .map(|t| now.saturating_duration_since(t).as_millis() as u64 >= wait_expand)
                    .unwrap_or(false)
        })
        .unwrap_or(false);
    if due_expand {
        if app.fail_expand_once {
            app.fail_expand_once = false;
            if let Some(s) = app.image_gen.as_mut() {
                s.expand = GenExpand::Failed("扩写服务暂时不可用，请重试。".into());
                s.expand_started = None;
            }
        } else if let Some(s) = app.image_gen.as_mut() {
            let brief = s.brief.text();
            let refs = s.refs.clone();
            let size = model::size_option(s.size);
            let prompt = model::build_expanded_prompt(&brief, &refs, size);
            s.prompt = text_editor::Content::with_text(&prompt);
            s.expand = GenExpand::Idle;
            s.expand_started = None;
        }
    }

    // 2) 生成图片候选（返回后进入「生成结果预览」）
    let due_gen = app
        .image_gen
        .as_ref()
        .map(|s| {
            s.generating
                && s.gen_started
                    .map(|t| now.saturating_duration_since(t).as_millis() as u64 >= wait_gen)
                    .unwrap_or(false)
        })
        .unwrap_or(false);
    if due_gen {
        let count = app
            .image_gen
            .as_ref()
            .map(|s| s.count.clamp(1, 4) as usize)
            .unwrap_or(1);
        let seed = app.next_seed();
        let ids: Vec<u64> = (0..count).map(|_| app.next_id()).collect();
        if let Some(s) = app.image_gen.as_mut() {
            let brief = s.brief.text();
            let prompt = s.prompt.text();
            let size = model::size_option(s.size);
            let pool = model::pool_for(&brief, &prompt, size);
            let mut candidates = Vec::new();
            for (i, id) in ids.into_iter().enumerate() {
                let key = pool[(seed as usize + i) % pool.len().max(1)];
                candidates.push(GenCandidate {
                    id,
                    key,
                    selected: false,
                });
            }
            s.candidates = candidates;
            s.generating = false;
            s.gen_started = None;
        }
    }

    // 3) 保存选中的候选图到角色分组
    let due_save = app
        .image_gen
        .as_ref()
        .map(|s| {
            s.saving
                && s.save_started
                    .map(|t| now.saturating_duration_since(t).as_millis() as u64 >= 500)
                    .unwrap_or(false)
        })
        .unwrap_or(false);
    if due_save {
        if app.fail_save_once {
            app.fail_save_once = false;
            if let Some(s) = app.image_gen.as_mut() {
                s.saving = false;
                s.save_started = None;
            }
            app.push_toast(ToastKind::Error, "保存失败：目标分组暂时不可用，请重试。".to_string(), None);
        } else {
            let (char_id, group_id, selected_keys) = match app.image_gen.as_ref() {
                Some(s) => (
                    s.character_id,
                    s.save_group_id,
                    s.candidates
                        .iter()
                        .filter(|c| c.selected)
                        .map(|c| c.key)
                        .collect::<Vec<_>>(),
                ),
                None => (0, 0, Vec::new()),
            };
            let ids: Vec<u64> = (0..selected_keys.len()).map(|_| app.next_id()).collect();
            let char_name = app
                .character(char_id)
                .map(|c| c.name.clone())
                .unwrap_or_default();
            let mut saved = 0usize;
            if let Some(c) = app.characters.iter_mut().find(|c| c.id == char_id) {
                if !c.groups.iter().any(|g| g.id == 0) {
                    c.groups.insert(0, Group { id: 0, name: "未分组".into(), images: Vec::new() });
                }
                let target = if c.groups.iter().any(|g| g.id == group_id) { group_id } else { 0 };
                let has_primary = c.groups.iter().any(|g| g.images.iter().any(|i| i.is_primary));
                if let Some(g) = c.groups.iter_mut().find(|g| g.id == target) {
                    for (idx, key) in selected_keys.iter().enumerate() {
                        let id = ids[idx];
                        g.images.push(LibImage {
                            id,
                            key,
                            title: format!("AI 生成 · {}", selected_keys.len()),
                            archived: true,
                            source: model::ImageSource::Generated,
                            is_primary: !has_primary && idx == 0,
                        });
                        saved += 1;
                    }
                }
            }
            if let Some(s) = app.image_gen.as_mut() {
                s.candidates.retain(|c| !c.selected);
                s.saving = false;
                s.save_started = None;
                if saved > 0 {
                    s.save_notice = Some(format!("已保存 {saved} 张图片到「{char_name}」"));
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 保存所选
// ---------------------------------------------------------------------------

fn progress_save(app: &mut App, now: Instant) {
    if app.save_pending.is_none() {
        return;
    }
    let elapsed = app
        .save_started
        .map(|t| now.saturating_duration_since(t).as_millis() as u64)
        .unwrap_or(0);
    if elapsed < 500 {
        return;
    }
    let pending = app.save_pending.take().unwrap();
    app.save_started = None;

    if pending.offline || app.offline {
        if let Some(save) = app.save.as_mut() {
            save.status = SaveStatus::Idle;
            save.error = Some("引擎离线，无法保存。请检查连接后重试。".into());
        }
        return;
    }
    if pending.fail {
        if let Some(save) = app.save.as_mut() {
            save.status = SaveStatus::Idle;
            save.error = Some("保存失败：目标分组暂时不可用，请重试。".into());
        }
        return;
    }
    complete_save(app, pending.picked, pending.char_id, pending.group_id);
}

fn complete_save(app: &mut App, picked: Vec<TileId>, char_id: u64, group_id: Option<u64>) {
    // 解析角色名
    let Some(char_name) = app.character(char_id).map(|c| c.name.clone()) else {
        if let Some(save) = app.save.as_mut() {
            save.status = SaveStatus::Idle;
            save.error = Some("目标角色不存在，请重新选择后再保存。".into());
        }
        return;
    };

    // 解析或补齐「未分组」
    let mut gid = group_id.filter(|g| {
        app.character(char_id)
            .map(|c| c.groups.iter().any(|x| x.id == *g))
            .unwrap_or(false)
    });
    if gid.is_none() {
        let existing = app
            .character(char_id)
            .and_then(|c| c.groups.iter().find(|g| g.name == "未分组").map(|g| g.id));
        gid = match existing {
            Some(id) => Some(id),
            None => {
                let new_id = app.next_id();
                if let Some(c) = app.characters.iter_mut().find(|c| c.id == char_id) {
                    c.groups.push(Group { id: new_id, name: "未分组".into(), images: Vec::new() });
                }
                Some(new_id)
            }
        };
    }
    let gid = gid.unwrap();
    let group_name = app
        .character(char_id)
        .and_then(|c| c.groups.iter().find(|g| g.id == gid).map(|g| g.name.clone()))
        .unwrap_or_else(|| "未分组".into());

    // 标记瓦片已入库
    let session_title = app
        .active_session()
        .map(|s| s.title.clone())
        .unwrap_or_else(|| "生成会话".into());
    let mut assets: Vec<&'static str> = Vec::new();
    if let Some(s) = app.active_session_mut() {
        for tid in &picked {
            if let Some(t) = s.tile_mut(*tid) {
                if let Some(d) = t.done_mut() {
                    d.archived = Some(ArchiveRef {
                        character_id: char_id,
                        character_name: char_name.clone(),
                        group_id: gid,
                        group_name: group_name.clone(),
                        saved_at: "刚刚",
                    });
                    assets.push(d.asset);
                }
            }
        }
    }
    let saved_n = assets.len();

    // 写入角色库
    if let Some(c) = app.characters.iter_mut().find(|c| c.id == char_id) {
        if let Some(g) = c.groups.iter_mut().find(|g| g.id == gid) {
            for (i, key) in assets.iter().enumerate() {
                g.images.insert(
                    0,
                    LibImage {
                        id: 0,
                        key,
                        title: format!("{} · 入库 {}", session_title, i + 1),
                        archived: true,
                        source: model::ImageSource::Generated,
                        is_primary: false,
                    },
                );
            }
        }
    }

    // 关闭对话框并恢复焦点
    app.save = None;
    app.save_pending = None;
    app.preview = None;
    app.modal = Modal::None;
    app.studio.selected.clear();
    app.studio.compare = None;

    if saved_n > 0 {
        app.push_toast(
            ToastKind::Success,
            format!("已保存 {saved_n} 张到 {char_name} / {group_name}"),
            Some(ToastAction::ViewGroup { char_id, group_id: gid }),
        );
        push_note(
            app,
            "archive",
            &format!("已保存 {saved_n} 张图片到 {char_name} / {group_name}"),
            &format!("来自会话「{session_title}」，可在图片素材页查看分组。"),
            ToastKind::Success,
        );
    }

    // 全部已入库时给出轻量提示（内联信息条，不遮挡结果）
    let all_archived = app
        .active_session()
        .map(|s| {
            !s.tiles.is_empty()
                && s.tiles.iter().all(|t| {
                    t.done().map(|d| d.archived.is_some()).unwrap_or(false)
                })
        })
        .unwrap_or(false);
    if all_archived {
        app.studio.banner = Some(Banner {
            kind: BannerKind::Info,
            text: "当前结果已全部入库，可在图片素材页查看。".into(),
            retry_tile: None,
        });
    } else if app
        .studio
        .banner
        .as_ref()
        .map(|b| b.kind == BannerKind::Info)
        .unwrap_or(false)
    {
        app.studio.banner = None;
    }
    let ret = app.focus_return.take();
    let _ = crate::update::apply_focus(app, ret);
}

// ---------------------------------------------------------------------------
// Toast 过期
// ---------------------------------------------------------------------------

fn expire_toasts(app: &mut App, now: Instant) {
    app.toasts.retain(|t| match t.auto_dismiss_ms {
        Some(ms) => now.saturating_duration_since(t.created).as_millis() < ms as u128,
        None => true,
    });
}

// ---------------------------------------------------------------------------
// 截图保存
// ---------------------------------------------------------------------------

pub fn handle_screenshot(app: &mut App, shot: window::Screenshot) {
    let dir = std::env::var("SF_SCREENSHOT_DIR")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| {
            "/private/var/folders/fn/b49qw_sx20bc8vf9dt7jn1b80000gp/T/opencode/shots".to_string()
        });
    let _ = std::fs::create_dir_all(&dir);
    let name = app
        .auto
        .as_ref()
        .and_then(|a| a.shot_name.clone())
        .unwrap_or_else(|| "shot".to_string());
    let path = format!("{dir}/{name}.png");
    let result = (|| -> Result<(), String> {
        let file = std::fs::File::create(&path).map_err(|e| e.to_string())?;
        let w = std::io::BufWriter::new(file);
        let mut enc = png::Encoder::new(w, shot.size.width, shot.size.height);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut writer = enc.write_header().map_err(|e| e.to_string())?;
        writer.write_image_data(&shot.rgba).map_err(|e| e.to_string())?;
        Ok(())
    })();
    match result {
        Ok(()) => eprintln!(
            "SHOT saved {path} {}x{} scale {}",
            shot.size.width, shot.size.height, shot.scale_factor
        ),
        Err(e) => eprintln!("SHOT failed {path}: {e}"),
    }
    if let Some(a) = app.auto.as_mut() {
        a.awaiting_shot = false;
        a.shot_name = None;
    }
}

// ---------------------------------------------------------------------------
// 自动化脚本驱动
// ---------------------------------------------------------------------------

fn drive_auto(app: &mut App, _now: Instant) -> Task<Message> {
    let mut tasks: Vec<Task<Message>> = Vec::new();
    if app.auto.is_none() || app.window.is_none() {
        return Task::none();
    }

    for _ in 0..6 {
        let Some(auto) = app.auto.as_ref() else {
            break;
        };
        if auto.done() {
            app.auto = None;
            break;
        }
        if auto.awaiting_shot {
            break;
        }
        if auto.wait > 0 {
            if let Some(a) = app.auto.as_mut() {
                a.wait -= 1;
            }
            break;
        }
        let Some(step) = auto.current().cloned() else {
            break;
        };
        if let Some(a) = app.auto.as_mut() {
            a.advance();
        }
        match step {
            AutoStep::Wait(n) => {
                if let Some(a) = app.auto.as_mut() {
                    a.wait = n;
                }
                break;
            }
            AutoStep::Shot(name) => {
                if let Some(a) = app.auto.as_mut() {
                    a.awaiting_shot = true;
                    a.shot_name = Some(name);
                }
                if let Some(id) = app.window {
                    tasks.push(window::screenshot(id).map(Message::Screenshot));
                }
                break;
            }
            AutoStep::Quit => {
                eprintln!("AUTO quit");
                tasks.push(iced::exit());
                break;
            }
            AutoStep::Size(w, h) => {
                let size = Size::new(w, h);
                app.window_size = size;
                app.kbd_focus = None;
                if let Some(id) = app.window {
                    tasks.push(window::resize(id, size));
                }
                if let Some(a) = app.auto.as_mut() {
                    a.wait = 10;
                }
            }
            AutoStep::Theme(mode) => {
                app.config.theme = mode;
                app.refresh_palette();
                if let Some(a) = app.auto.as_mut() {
                    a.wait = 1;
                }
            }
            AutoStep::Page(p) => {
                tasks.push(crate::update::update(app, Message::Nav(p)));
            }
            AutoStep::Session(i) => {
                if let Some(sid) = app.sessions.get(i).map(|s| s.id) {
                    tasks.push(crate::update::update(app, Message::SelectSession(sid)));
                }
            }
            AutoStep::NewSession => {
                tasks.push(crate::update::update(app, Message::NewSession));
            }
            AutoStep::ExampleBrief => {
                tasks.push(crate::update::update(app, Message::ExampleBrief));
            }
            AutoStep::Count(n) => {
                tasks.push(crate::update::update(app, Message::SetCount(n)));
            }
            AutoStep::SizeOpt(v) => {
                let found = crate::model::SIZES
                    .iter()
                    .find(|s| s.value == v.as_str())
                    .map(|s| s.value);
                if let Some(v) = found {
                    tasks.push(crate::update::update(app, Message::SizePick(v)));
                }
            }
            AutoStep::Generate => {
                tasks.push(crate::update::update(app, Message::Generate));
            }
            AutoStep::Cancel => {
                tasks.push(crate::update::update(app, Message::CancelGenerate));
            }
            AutoStep::Open(name) => match name.as_str() {
                "palette" => tasks.push(crate::update::update(app, Message::OpenPalette)),
                "shortcuts" => tasks.push(crate::update::update(app, Message::OpenShortcuts)),
                "theme" => tasks.push(crate::update::update(app, Message::OpenThemeMenu)),
                "bell" => tasks.push(crate::update::update(app, Message::OpenBellMenu)),
                "preview" => {
                    if let Some(tid) = crate::update::done_visible_ids(app).first().copied() {
                        tasks.push(crate::update::update(app, Message::TilePreview(tid)));
                    }
                }
                "save" => {
                    let ids = crate::update::done_visible_ids(app);
                    let savable: Vec<TileId> = ids
                        .into_iter()
                        .filter(|tid| {
                            app.active_session()
                                .and_then(|s| s.tile(*tid))
                                .and_then(|t| t.done())
                                .map(|d| d.archived.is_none())
                                .unwrap_or(false)
                        })
                        .take(2)
                        .collect();
                    app.studio.selected = savable;
                    tasks.push(crate::update::update(app, Message::SaveSelected));
                }
                "picker" => tasks.push(crate::update::update(app, Message::RefSlot(0))),
                "history" => tasks.push(crate::update::update(app, Message::OpenHistoryDrawer)),
                "inspector" => tasks.push(crate::update::update(app, Message::OpenInspectorDrawer)),
                other => eprintln!("AUTO: 未知模态 `{other}`"),
            },
            AutoStep::Confirm => {
                tasks.push(crate::update::update(app, Message::SaveConfirm));
            }
            AutoStep::Key(name) => {
                let msg = match name.as_str() {
                    "n" => Some(Message::KeyMod('n')),
                    "modk" => Some(Message::KeyMod('k')),
                    "modb" => Some(Message::KeyMod('b')),
                    "moda" => Some(Message::KeyMod('a')),
                    "mods" => Some(Message::KeyMod('s')),
                    "modenter" => Some(Message::KeyModEnter),
                    "esc" => Some(Message::KeyEscape),
                    "enter" => Some(Message::KeyActivate),
                    "space" => Some(Message::KeySpace),
                    "b" => Some(Message::KeyFavorite),
                    "delete" => Some(Message::KeyDelete),
                    "altleft" => Some(Message::KeyRefMove(-1)),
                    "altright" => Some(Message::KeyRefMove(1)),
                    "tab" => Some(Message::KeyTab(false)),
                    "backtab" => Some(Message::KeyTab(true)),
                    "left" => Some(Message::KeyArrow(-1)),
                    "right" => Some(Message::KeyArrow(1)),
                    "question" => Some(Message::KeyHelp),
                    d if d.len() == 1 && d.chars().all(|c| c.is_ascii_digit()) => {
                        d.parse::<u8>().ok().map(Message::KeyDigit)
                    }
                    other => {
                        eprintln!("AUTO: 未知按键 `{other}`");
                        None
                    }
                };
                if let Some(m) = msg {
                    tasks.push(crate::update::update(app, m));
                }
            }
            AutoStep::HoverFile(path) => {
                tasks.push(crate::update::update(
                    app,
                    Message::WindowEvent(window::Event::FileHovered(std::path::PathBuf::from(path))),
                ));
            }
            AutoStep::Drop(path) => {
                tasks.push(crate::update::update(
                    app,
                    Message::WindowEvent(window::Event::FileDropped(std::path::PathBuf::from(path))),
                ));
            }
            AutoStep::Act(name) => {
                let msg = match name.as_str() {
                    "newgroup" => Some(Message::GroupNew),
                    "renamechar" => Some(Message::CharacterRename),
                    "renamegroup" => {
                        let gid = app.characters_page.selected_group;
                        if gid != 0 {
                            Some(Message::GroupRename(gid))
                        } else {
                            None
                        }
                    }
                    "deletegroup" => {
                        let gid = app.characters_page.selected_group;
                        if gid != 0 {
                            Some(Message::GroupDelete(gid))
                        } else {
                            None
                        }
                    }
                    "nameconfirm" => Some(Message::NameConfirm),
                    "newproject" => Some(Message::ProjectNewDialog),
                    "newchar" => Some(Message::NewCharacterDialog),
                    "projectfirst" => app.projects.first().map(|p| Message::ProjectOpen(p.id)),
                    "projectpicker" => Some(Message::ProjectPickerOpen),
                    "tasknewfirst" => app.projects.first().map(|p| Message::TaskNew(p.id)),
                    "taskfirst" => app
                        .projects
                        .iter()
                        .find_map(|p| p.tasks.first().map(|t| Message::TaskOpen(p.id, t.id))),
                    "genexample" => {
                        if let Some(cid) = app.characters_page.selected_char.or_else(|| app.characters.first().map(|c| c.id)) {
                            let t = crate::update::update(app, Message::ImageGenOpen(cid));
                            if let Some(g) = app.image_gen.as_mut() {
                                g.brief = text_editor::Content::with_text(
                                    "保留 <Picture 1> 中人物的五官与发型，换装为白色针织长裙，海边日落时拍摄。",
                                );
                                g.prompt = text_editor::Content::with_text(
                                    "参考 <Picture 1> 的人物五官与发型保持一致；白色针织长裙，海边日落逆光，35mm 胶片质感，浅景深。",
                                );
                                g.count = 2;
                            }
                            tasks.push(t);
                        }
                        None
                    }
                    "genexpand" => Some(Message::GenExpandPrompt),
                    "gengenerate" => Some(Message::GenGenerate),
                    "genselectall" => Some(Message::GenSelectAllCandidates),
                    "gensave" => Some(Message::GenSaveSelected),
                    "genscroll" => None,
                    "namecancel" => Some(Message::NameCancel),
                    other if other.starts_with("openchar:") => {
                        let idx: usize = other["openchar:".len()..].parse().unwrap_or(0);
                        app.characters.get(idx).map(|c| Message::OpenCharacter(c.id))
                    }
                    other if other.starts_with("nameinput:") => {
                        Some(Message::NameInput(other["nameinput:".len()..].to_string()))
                    }
                    other => {
                        eprintln!("AUTO: 未知管理动作 `{other}`");
                        None
                    }
                };
                if let Some(m) = msg {
                    tasks.push(crate::update::update(app, m));
                } else if name == "genscroll" {
                    tasks.push(iced::widget::operation::snap_to_end(app.id_gen.clone()));
                }
            }
            AutoStep::RefDrag(action) => {
                let (kind, arg) = action.split_once(':').unwrap_or((action.as_str(), ""));
                let msg = match kind {
                    "refpress" => arg.parse::<usize>().ok().map(Message::RefDragStart),
                    "refdrop" => arg.parse::<usize>().ok().map(Message::RefDrop),
                    "refhover" => Some(if arg == "none" {
                        Message::SlotHover(None)
                    } else if let Ok(i) = arg.parse::<usize>() {
                        Message::SlotHover(Some(i))
                    } else {
                        Message::Noop
                    }),
                    "refcancel" => Some(Message::RefDragCancel),
                    _ => None,
                };
                if let Some(m) = msg {
                    tasks.push(crate::update::update(app, m));
                }
            }
            AutoStep::Focus(name) => {
                use crate::app::FocusKey;
                let key = match name.as_str() {
                    "title" => Some(FocusKey::TitleEdit),
                    "slot" => Some(FocusKey::Slot(0)),
                    "upload" => Some(FocusKey::UploadMock),
                    "scene" => Some(FocusKey::Scene(0)),
                    "generate" => Some(FocusKey::GenerateBtn),
                    "size" => Some(FocusKey::SizeTrigger),
                    "theme" => Some(FocusKey::ThemeButton),
                    "tile" => app
                        .active_session()
                        .and_then(|s| app.visible_tile_ids(s).first().copied())
                        .map(FocusKey::Tile),
                    other => {
                        eprintln!("AUTO: 未知焦点 `{other}`");
                        None
                    }
                };
                if let Some(k) = key {
                    tasks.push(crate::update::update(app, Message::Focus(k)));
                }
            }
            AutoStep::Fail(name) => {
                let msg = match name.as_str() {
                    "tile" => Some(Message::ToggleFailTileOnce),
                    "expand" => Some(Message::ToggleFailExpandOnce),
                    "save" => Some(Message::ToggleFailSaveOnce),
                    _ => None,
                };
                if let Some(m) = msg {
                    tasks.push(crate::update::update(app, m));
                } else {
                    eprintln!("AUTO: 未知失败模拟 `{name}`");
                }
            }
            AutoStep::Close => {
                tasks.push(crate::update::update(app, Message::KeyEscape));
            }
            AutoStep::Compare => {
                let ids = crate::update::done_visible_ids(app);
                if ids.len() >= 2 {
                    app.studio.view = ViewMode::Grid;
                    app.studio.selected = vec![ids[0], ids[1]];
                    app.studio.compare = Some(CompareState { ratio: 0.5, left: ids[0], right: ids[1] });
                }
                if let Some(a) = app.auto.as_mut() {
                    a.wait = 1;
                }
            }
            AutoStep::Select(list) => {
                let ids = crate::update::done_visible_ids(app);
                let mut picked = Vec::new();
                for part in list.split('|').flat_map(|p| p.split(';')) {
                    if let Ok(idx) = part.trim().parse::<usize>() {
                        if let Some(tid) = ids.get(idx) {
                            picked.push(*tid);
                        }
                    }
                }
                app.studio.selected = picked;
                if let Some(a) = app.auto.as_mut() {
                    a.wait = 1;
                }
            }
            AutoStep::Filter(f) => {
                let filter = match f.as_str() {
                    "fav" | "favorite" => CanvasFilter::Favorite,
                    "archived" => CanvasFilter::Archived,
                    _ => CanvasFilter::All,
                };
                tasks.push(crate::update::update(app, Message::SetFilter(filter)));
            }
            AutoStep::Expand => {
                tasks.push(crate::update::update(app, Message::ExpandPrompt));
            }
            AutoStep::Offline(b) => {
                tasks.push(crate::update::update(app, Message::SetOffline(b)));
            }
        }
    }
    Task::batch(tasks)
}
