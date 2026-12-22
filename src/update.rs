//! 主更新函数：所有 [`Message`] 的状态迁移与副作用（Task）都在这里集中处理。

use std::time::Instant;

use iced::widget::{operation, text_editor};
use iced::{window, Task};

use crate::app::*;
use crate::keys;
use crate::message::Message;
use crate::model::{self, Character, Group, LibImage};
use crate::ticker;
use crate::theme::ThemeMode;

pub use crate::keys::apply_focus;

// ---------------------------------------------------------------------------
// 入口
// ---------------------------------------------------------------------------

pub fn update(app: &mut App, message: Message) -> Task<Message> {
    // 键盘 / 焦点消息优先交给键盘模块
    if let Some(task) = keys::try_handle(app, &message) {
        return task;
    }

    match message {
        // ---- 窗口 / 系统 ----
        Message::WindowId(id) => {
            app.window = id;
            match id {
                Some(id) => window::size(id).map(Message::WindowSize),
                None => Task::none(),
            }
        }
        Message::WindowSize(size) => {
            if (app.window_size.width - size.width).abs() > 0.5
                || (app.window_size.height - size.height).abs() > 0.5
            {
                app.window_size = size;
                keys::probe_task(app)
            } else {
                Task::none()
            }
        }
        Message::WindowResized(size) => {
            app.window_size = size;
            keys::probe_task(app)
        }
        Message::WindowEvent(event) => match event {
            window::Event::FileHovered(_) => {
                if app.page == Page::Studio && app.modal == Modal::None {
                    app.file_hovering = true;
                }
                Task::none()
            }
            window::Event::FilesHoveredLeft => {
                app.file_hovering = false;
                Task::none()
            }
            window::Event::FileDropped(path) => {
                app.file_hovering = false;
                handle_file_drop(app, path)
            }
            _ => Task::none(),
        }
        Message::SystemTheme(mode) => {
            app.system_dark = mode == iced::theme::Mode::Dark;
            let before = app.pal.dark;
            app.refresh_palette();
            if before != app.pal.dark {
                keys::probe_task(app)
            } else {
                Task::none()
            }
        }
        Message::Tick(now) => ticker::tick(app, now),
        Message::Screenshot(shot) => {
            ticker::handle_screenshot(app, shot);
            Task::none()
        }

        // ---- 外壳 ----
        Message::Nav(page) => {
            app.page = page;
            app.modal = Modal::None;
            app.studio.open_menu = InspectorMenu::None;
            app.studio.history_open = false;
            app.studio.inspector_open = false;
            app.studio.compare = None;
            app.studio.banner = None;
            app.kbd_focus = None;
            app.focus_return = None;
            app.file_hovering = false;
            if page == Page::Characters {
                if app.characters_page.selected_char.is_none() {
                    app.characters_page.selected_char = app.characters.first().map(|c| c.id);
                }
            }
            Task::none()
        }
        Message::SidebarToggle => {
            app.config.sidebar_collapsed = !app.config.sidebar_collapsed;
            app.config.save();
            keys::probe_task(app)
        }
        Message::OpenPalette => {
            app.focus_return = app.kbd_focus.clone();
            app.modal = Modal::Palette;
            app.palette_query.clear();
            app.palette_index = 0;
            operation::focus(app.id_palette.clone())
        }
        Message::OpenShortcuts => {
            app.focus_return = app.kbd_focus.clone();
            app.modal = Modal::Shortcuts;
            apply_focus(app, Some(FocusKey::ShortcutsClose))
        }
        Message::CloseShortcuts => {
            if app.modal == Modal::Shortcuts {
                app.modal = Modal::None;
                keys::restore_focus(app)
            } else {
                Task::none()
            }
        }
        Message::OpenThemeMenu => {
            if app.modal == Modal::ThemeMenu {
                app.modal = Modal::None;
                return keys::restore_focus(app);
            }
            if app.modal == Modal::None {
                app.focus_return = app.kbd_focus.clone();
                app.modal = Modal::ThemeMenu;
                return apply_focus(app, Some(FocusKey::ThemeOption(app.config.theme)));
            }
            Task::none()
        }
        Message::CloseThemeMenu => {
            if app.modal == Modal::ThemeMenu {
                app.modal = Modal::None;
                keys::restore_focus(app)
            } else {
                Task::none()
            }
        }
        Message::OpenBellMenu => {
            if app.modal == Modal::BellMenu {
                app.modal = Modal::None;
                return keys::restore_focus(app);
            }
            if app.modal == Modal::None {
                app.focus_return = app.kbd_focus.clone();
                app.modal = Modal::BellMenu;
                return apply_focus(app, Some(FocusKey::BellAllRead));
            }
            Task::none()
        }
        Message::CloseBellMenu => {
            if app.modal == Modal::BellMenu {
                app.modal = Modal::None;
                keys::restore_focus(app)
            } else {
                Task::none()
            }
        }
        Message::SetThemeMode(mode) => {
            app.config.theme = mode;
            app.refresh_palette();
            app.config.save();
            if app.modal == Modal::ThemeMenu {
                app.modal = Modal::None;
                return keys::restore_focus(app);
            }
            Task::none()
        }
        Message::ToggleReducedMotion => {
            app.config.reduced_motion = !app.config.reduced_motion;
            app.config.save();
            let label = if app.config.reduced_motion {
                "已开启减少动效"
            } else {
                "已关闭减少动效"
            };
            app.push_toast(ToastKind::Info, label, None);
            Task::none()
        }
        Message::ReadNotification(id) => {
            if let Some(n) = app.notifications.iter_mut().find(|n| n.id == id) {
                n.read = true;
            }
            Task::none()
        }
        Message::ReadAllNotifications | Message::BellReadAll => {
            for n in &mut app.notifications {
                n.read = true;
            }
            Task::none()
        }

        // ---- 历史会话 ----
        Message::HistorySearch(q) => {
            app.studio.search = q.chars().take(60).collect();
            Task::none()
        }
        Message::HistoryClearSearch => {
            app.studio.search.clear();
            Task::none()
        }
        Message::NewSession => new_session(app),
        Message::SelectSession(id) => {
            if app.session(id).is_none() {
                return Task::none();
            }
            app.studio.active_session = id;
            app.studio.selected.clear();
            app.studio.compare = None;
            app.studio.large_tile = None;
            app.studio.open_menu = InspectorMenu::None;
            app.studio.banner = None;
            app.studio.filter = CanvasFilter::All;
            app.studio.view = ViewMode::Grid;
            app.studio.history_open = false;
            app.studio.ref_cursor = 0;
            app.studio.hover_tile = None;
            app.studio.hover_slot = None;
            app.page = Page::Studio;
            app.modal = Modal::None;
            app.preview = None;
            app.kbd_focus = None;
            app.focus_return = None;
            Task::none()
        }
        Message::OpenHistoryDrawer => {
            if app.window_size.width >= 1200.0 {
                return Task::none();
            }
            if app.studio.history_open {
                app.studio.history_open = false;
                keys::restore_focus(app)
            } else {
                app.focus_return = app.kbd_focus.clone();
                app.studio.history_open = true;
                app.studio.inspector_open = false;
                app.studio.open_menu = InspectorMenu::None;
                Task::none()
            }
        }
        Message::CloseHistoryDrawer => {
            app.studio.history_open = false;
            keys::restore_focus(app)
        }

        // ---- 画布工具 ----
        Message::SetView(v) => {
            app.studio.view = v;
            app.studio.compare = None;
            if v == ViewMode::Large && app.studio.large_tile.is_none() {
                app.studio.large_tile = app
                    .active_session()
                    .and_then(|s| app.visible_tile_ids(s).into_iter().find(|id| {
                        s.tile(*id).map(|t| t.state.is_done()).unwrap_or(false)
                    }));
            }
            Task::none()
        }
        Message::CycleCols => {
            app.studio.cols = app.studio.cols.next();
            Task::none()
        }
        Message::SetCols(cols) => {
            app.studio.cols = cols;
            Task::none()
        }
        Message::SetFilter(filter) => {
            if app.studio.filter != filter {
                app.studio.filter = filter;
                app.studio.compare = None;
                app.studio.selected.clear();
                app.studio.large_tile = None;
            }
            Task::none()
        }
        Message::ToggleSort => {
            app.studio.sort = match app.studio.sort {
                SortMode::Newest => SortMode::Slowest,
                SortMode::Slowest => SortMode::Newest,
            };
            Task::none()
        }
        Message::ToggleCompare => toggle_compare(app),
        Message::CompareDrag(ratio) => {
            if let Some(c) = app.studio.compare.as_mut() {
                c.ratio = ratio.clamp(0.06, 0.94);
            }
            Task::none()
        }
        Message::CloseCompare => {
            app.studio.compare = None;
            keys::restore_focus(app)
        }
        Message::ClearSelection => {
            app.studio.selected.clear();
            Task::none()
        }
        Message::SelectAllVisible => {
            let ids: Vec<TileId> = match app.active_session() {
                Some(s) => app
                    .visible_tile_ids(s)
                    .into_iter()
                    .filter(|id| s.tile(*id).map(|t| t.state.is_done()).unwrap_or(false))
                    .collect(),
                None => Vec::new(),
            };
            if ids.is_empty() {
                app.push_toast(ToastKind::Info, "当前画布没有可选择的已完成图片", None);
            } else {
                app.studio.selected = ids;
            }
            Task::none()
        }
        Message::SaveSelected => {
            let savable = app.savable_selected();
            if savable.is_empty() {
                let msg = if app.studio.selected.is_empty() {
                    "请先选择要保存的图片（点击瓦片左上角选择圆点）"
                } else {
                    "所选图片均已入库，无需重复保存"
                };
                app.push_toast(ToastKind::Info, msg, None);
                return Task::none();
            }
            open_save_for(app, savable)
        }
        Message::FavoriteSelected => {
            let ids: Vec<TileId> = app
                .active_selected_tiles()
                .into_iter()
                .filter(|(_, t)| t.done().is_some())
                .map(|(id, _)| id)
                .collect();
            if ids.is_empty() {
                app.push_toast(ToastKind::Info, "所选项目中没有可收藏的图片", None);
                return Task::none();
            }
            let make_fav = ids
                .iter()
                .any(|id| app.active_session().and_then(|s| s.tile(*id)).and_then(|t| t.done()).map(|d| !d.favorite).unwrap_or(false));
            if let Some(s) = app.active_session_mut() {
                for id in &ids {
                    if let Some(t) = s.tile_mut(*id) {
                        if let Some(d) = t.done_mut() {
                            d.favorite = make_fav;
                        }
                    }
                }
            }
            app.push_toast(
                ToastKind::Success,
                if make_fav {
                    format!("已收藏 {} 张图片", ids.len())
                } else {
                    format!("已取消收藏 {} 张图片", ids.len())
                },
                None,
            );
            Task::none()
        }

        // ---- 瓦片 / 预览 ----
        Message::TilePreview(id) => {
            let is_done = app
                .active_session()
                .and_then(|s| s.tile(id))
                .map(|t| t.state.is_done())
                .unwrap_or(false);
            if !is_done {
                return Task::none();
            }
            app.focus_return = Some(FocusKey::Tile(id));
            app.preview = Some(PreviewState { tile_id: id, zoomed: false });
            app.modal = Modal::Preview;
            apply_focus(app, Some(FocusKey::PreviewFavorite))
        }
        Message::TileSelect(id) => {
            let is_done = app
                .active_session()
                .and_then(|s| s.tile(id))
                .map(|t| t.state.is_done())
                .unwrap_or(false);
            if !is_done {
                return Task::none();
            }
            toggle_selected(app, id);
            Task::none()
        }
        Message::TileRetry(id) => retry_tile(app, id),
        Message::TileFavorite(id) => {
            let mut changed = None;
            if let Some(s) = app.active_session_mut() {
                if let Some(t) = s.tile_mut(id) {
                    if let Some(d) = t.done_mut() {
                        d.favorite = !d.favorite;
                        changed = Some(d.favorite);
                    }
                }
            }
            if let Some(fav) = changed {
                app.push_toast(
                    ToastKind::Success,
                    if fav { "已收藏" } else { "已取消收藏" },
                    None,
                );
            }
            Task::none()
        }
        Message::TileHover(id) => {
            app.studio.hover_tile = id;
            Task::none()
        }
        Message::LargePick(id) => {
            app.studio.large_tile = Some(id);
            Task::none()
        }
        Message::LargeStep(dir) => {
            let Some(s) = app.active_session() else { return Task::none() };
            let ids = app.visible_tile_ids(s);
            if ids.is_empty() {
                return Task::none();
            }
            let cur = app
                .studio
                .large_tile
                .and_then(|id| ids.iter().position(|x| *x == id))
                .unwrap_or(0) as isize;
            let next = (cur + dir).clamp(0, ids.len() as isize - 1) as usize;
            app.studio.large_tile = Some(ids[next]);
            Task::none()
        }
        Message::SlotHover(i) => {
            app.studio.hover_slot = i;
            if let (Some(from), Some(to)) = (app.studio.drag_slot, i) {
                if from != to {
                    let len = app.active_session().map(|s| s.refs.len()).unwrap_or(0);
                    let mut swapped = false;
                    if from < len && to < len {
                        if let Some(sess) = app.active_session_mut() {
                            sess.refs.swap(from, to);
                            swapped = true;
                        }
                    }
                    if swapped {
                        app.studio.ref_cursor = to;
                        app.studio.drag_slot = Some(to);
                        app.studio.drag_moved = true;
                    }
                }
            }
            Task::none()
        }
        Message::RefDragStart(i) => {
            let len = app.active_session().map(|s| s.refs.len()).unwrap_or(0);
            if i < len {
                app.studio.drag_slot = Some(i);
                app.studio.drag_moved = false;
            }
            Task::none()
        }
        Message::RefDrop(i) => {
            let Some(from) = app.studio.drag_slot.take() else {
                return Task::none();
            };
            let moved = app.studio.drag_moved;
            app.studio.drag_moved = false;
            if !moved && from == i {
                open_picker(app, i)
            } else {
                Task::none()
            }
        }
        Message::RefDragCancel => {
            app.studio.drag_slot = None;
            app.studio.drag_moved = false;
            Task::none()
        }
        Message::TileSave(id) => open_save_for(app, vec![id]),

        Message::PreviewClose => {
            app.preview = None;
            app.modal = if app.save.is_some() { Modal::Save } else { Modal::None };
            if app.modal == Modal::None {
                keys::restore_focus(app)
            } else {
                Task::none()
            }
        }
        Message::PreviewPrev => preview_step(app, -1),
        Message::PreviewNext => preview_step(app, 1),
        Message::PreviewToggleZoom => {
            if let Some(p) = app.preview.as_mut() {
                p.zoomed = !p.zoomed;
            }
            Task::none()
        }
        Message::PreviewFavorite => {
            let Some(tid) = app.preview.as_ref().map(|p| p.tile_id) else {
                return Task::none();
            };
            let mut fav_now = None;
            if let Some(s) = app.active_session_mut() {
                if let Some(t) = s.tile_mut(tid) {
                    if let Some(d) = t.done_mut() {
                        d.favorite = !d.favorite;
                        fav_now = Some(d.favorite);
                    }
                }
            }
            if let Some(f) = fav_now {
                app.push_toast(
                    ToastKind::Success,
                    if f { "已收藏" } else { "已取消收藏" },
                    None,
                );
            }
            Task::none()
        }
        Message::PreviewSave => {
            let Some(tid) = app.preview.as_ref().map(|p| p.tile_id) else {
                return Task::none();
            };
            let archived = app
                .active_session()
                .and_then(|s| s.tile(tid))
                .and_then(|t| t.done())
                .and_then(|d| d.archived.clone());
            if let Some(ar) = archived {
                app.push_toast(
                    ToastKind::Info,
                    format!("该图片已入库到 {} / {}", ar.character_name, ar.group_name),
                    None,
                );
                return Task::none();
            }
            open_save_for(app, vec![tid])
        }

        // ---- 检查器 ----
        Message::OpenInspectorDrawer => {
            if app.window_size.width >= 1024.0 {
                return Task::none();
            }
            if app.studio.inspector_open {
                app.studio.inspector_open = false;
                keys::restore_focus(app)
            } else {
                app.focus_return = app.kbd_focus.clone();
                app.studio.inspector_open = true;
                app.studio.history_open = false;
                app.studio.open_menu = InspectorMenu::None;
                Task::none()
            }
        }
        Message::CloseInspectorDrawer => {
            app.studio.inspector_open = false;
            app.studio.open_menu = InspectorMenu::None;
            keys::restore_focus(app)
        }
        Message::ToggleMenu(menu) => {
            if app.studio.open_menu == menu {
                app.studio.open_menu = InspectorMenu::None;
            } else {
                app.studio.open_menu = menu;
            }
            Task::none()
        }
        Message::CloseMenu => {
            app.studio.open_menu = InspectorMenu::None;
            Task::none()
        }
        Message::TitleChanged(s) => {
            let s: String = s.chars().take(40).collect();
            if let Some(sess) = app.active_session_mut() {
                sess.title = s;
            }
            Task::none()
        }
        Message::TitleSubmit => apply_focus(app, None),
        Message::CharPick(id) => {
            let first_group = app
                .character(id)
                .and_then(|c| c.groups.first().map(|g| g.id));
            let existing_group_ok = app
                .active_session()
                .and_then(|s| s.group_id)
                .map(|g| {
                    app.character(id)
                        .map(|c| c.groups.iter().any(|x| x.id == g))
                        .unwrap_or(false)
                })
                .unwrap_or(false);
            if let Some(sess) = app.active_session_mut() {
                sess.character_id = Some(id);
                if !existing_group_ok {
                    sess.group_id = first_group;
                }
            }
            app.studio.open_menu = InspectorMenu::None;
            Task::none()
        }
        Message::GroupPick(gid) => {
            let cid = app.active_session().and_then(|s| s.character_id);
            let ok = cid
                .map(|c| app_char_group_exists(app, c, gid))
                .unwrap_or(false);
            if ok {
                if let Some(sess) = app.active_session_mut() {
                    sess.group_id = Some(gid);
                }
            }
            app.studio.open_menu = InspectorMenu::None;
            Task::none()
        }
        Message::NewCharacter => {
            let id = app.next_id();
            let prefix = format!("新角色 {}", app.characters.len() + 1);
            let gid = app.next_id();
            app.characters.push(Character {
                id,
                name: prefix.clone(),
                role: "自定义角色".into(),
                description: String::new(),
                tags: vec!["角色"],
                archived: false,
                groups: vec![Group { id: gid, name: "未分组".into(), images: Vec::new() }],
            });
            if let Some(sess) = app.active_session_mut() {
                sess.character_id = Some(id);
                sess.group_id = Some(gid);
            }
            app.characters_page.selected_char = Some(id);
            app.characters_page.selected_group = 0;
            app.studio.open_menu = InspectorMenu::None;
            app.push_toast(ToastKind::Success, format!("已创建角色「{prefix}」并设为当前目标"), None);
            Task::none()
        }
        Message::RefSlot(i) => open_picker(app, i),
        Message::RefRemove(i) => {
            let removed = if let Some(sess) = app.active_session_mut() {
                if i < sess.refs.len() {
                    Some(sess.refs.remove(i).title)
                } else {
                    None
                }
            } else {
                None
            };
            if let Some(title) = removed {
                app.push_toast(ToastKind::Info, format!("已移除参考图「{title}」"), None);
            }
            if let Some(c) = app.studio.ref_cursor.checked_sub(1) {
                let len = app.active_session().map(|s| s.refs.len()).unwrap_or(0);
                app.studio.ref_cursor = c.min(len.saturating_sub(1));
            }
            app.studio.hover_slot = None;
            Task::none()
        }
        Message::RefMove(i, delta) => {
            if let Some(sess) = app.active_session_mut() {
                let len = sess.refs.len() as isize;
                let j = i as isize + delta;
                if i < len as usize && j >= 0 && j < len {
                    sess.refs.swap(i, j as usize);
                    app.studio.ref_cursor = j as usize;
                }
            }
            Task::none()
        }
        Message::UploadMock => {
            let len = app.active_session().map(|s| s.refs.len()).unwrap_or(0);
            if len >= model::MAX_REFS {
                app.push_toast(ToastKind::Info, "最多 4 张参考图，请先移除一张再上传", None);
                return Task::none();
            }
            let idx = app.studio.upload_counter;
            app.studio.upload_counter += 1;
            let key = model::mock_upload_key(idx);
            if let Some(sess) = app.active_session_mut() {
                sess.refs.push(RefImage {
                    key,
                    title: format!("本地上传 · mock_{:02}.png", idx + 1),
                    uploaded: true,
                    file: None,
                });
                app.studio.ref_cursor = sess.refs.len().saturating_sub(1);
            }
            app.push_toast(ToastKind::Success, "已添加 1 张模拟上传的参考图", None);
            Task::none()
        }
        Message::BriefAction(action) => {
            let focus = apply_editor_action(app, EditorKind::Brief, action);
            focus
        }
        Message::PromptAction(action) => {
            let focus = apply_editor_action(app, EditorKind::Prompt, action);
            focus
        }
        Message::ApplyScene(idx) => {
            let Some(scene) = model::SCENES.get(idx) else {
                return Task::none();
            };
            let text = scene.text;
            let label = scene.label;
            if let Some(sess) = app.active_session_mut() {
                sess.prompt = text_editor::Content::with_text(text);
            }
            app.studio.open_menu = InspectorMenu::None;
            app.push_toast(
                ToastKind::Info,
                format!("已填入「{label}」到最终提示词，可继续编辑后生成"),
                None,
            );
            keys::focus_text_end(app, FocusKey::PromptEditor)
        }
        Message::ExpandPrompt => expand_prompt(app),
        Message::SizePick(value) => {
            let found = model::SIZES.iter().find(|s| s.value == value).map(|s| s.value);
            if let Some(v) = found {
                if let Some(sess) = app.active_session_mut() {
                    sess.size = v;
                }
            }
            app.studio.open_menu = InspectorMenu::None;
            Task::none()
        }
        Message::SetCount(n) => {
            let n = n.clamp(model::MIN_COUNT, model::MAX_COUNT);
            if let Some(sess) = app.active_session_mut() {
                sess.count = n;
            }
            Task::none()
        }
        Message::Generate => start_generate(app),
        Message::CancelGenerate => cancel_generate(app),
        Message::ExampleBrief => {
            let example = "雪夜街角的人像，戴暖色毛线帽与橙色围巾，身后是模糊的城市灯火与飘落的雪，柔和暖灯，35mm 胶片质感。";
            if let Some(sess) = app.active_session_mut() {
                if sess.title.trim().is_empty() || sess.title.starts_with("未命名生成") {
                    sess.title = "雪夜人像 · 暖灯与围巾".into();
                }
                sess.brief = text_editor::Content::with_text(example);
            }
            app.brief_limit_hit = false;
            app.push_toast(ToastKind::Info, "已填入示例描述", None);
            keys::focus_text_end(app, FocusKey::BriefEditor)
        }
        Message::DismissBanner => {
            app.studio.banner = None;
            app.studio.open_menu = InspectorMenu::None;
            Task::none()
        }
        Message::BannerAction => {
            let retry = app.studio.banner.as_ref().and_then(|b| b.retry_tile);
            match retry {
                Some(tid) => retry_tile(app, tid),
                None => {
                    app.studio.banner = None;
                    if app.offline {
                        update(app, Message::CheckConnection)
                    } else {
                        Task::none()
                    }
                }
            }
        }
        Message::CheckConnection => {
            app.offline = false;
            app.push_toast(ToastKind::Success, "已恢复引擎连接", None);
            Task::none()
        }

        // ---- 参考图选择器 ----
        Message::PickerChar(id) => {
            if let Some(p) = app.picker.as_mut() {
                p.char_id = id;
                p.group_id = 0;
                p.picked.clear();
            }
            Task::none()
        }
        Message::PickerGroup(g) => {
            if let Some(p) = app.picker.as_mut() {
                p.group_id = g;
            }
            Task::none()
        }
        Message::PickerQuery(q) => {
            if let Some(p) = app.picker.as_mut() {
                p.query = q.chars().take(40).collect();
            }
            Task::none()
        }
        Message::PickerToggle(key) => {
            let cap = picker_capacity(app);
            if let Some(p) = app.picker.as_mut() {
                if let Some(pos) = p.picked.iter().position(|k| *k == key) {
                    p.picked.remove(pos);
                } else if p.picked.len() >= cap {
                    app.push_toast(ToastKind::Info, format!("最多选择 {cap} 张参考图"), None);
                } else {
                    p.picked.push(key);
                }
            }
            Task::none()
        }
        Message::PickerUpload => {
            let cap = picker_capacity(app);
            let idx = app.studio.upload_counter;
            let key = model::mock_upload_key(idx);
            let mut added = false;
            if let Some(p) = app.picker.as_mut() {
                if p.picked.len() < cap {
                    if p.picked.contains(&key) {
                        // 换一个尚未被选中的占位图
                        for off in 1..5 {
                            let k = model::mock_upload_key(idx + off);
                            if !p.picked.contains(&k) {
                                p.picked.push(k);
                                app.studio.upload_counter += off + 1;
                                added = true;
                                break;
                            }
                        }
                    } else {
                        p.picked.push(key);
                        app.studio.upload_counter += 1;
                        added = true;
                    }
                }
            }
            if added {
                app.push_toast(ToastKind::Success, "已添加 1 张模拟上传的参考图", None);
            } else {
                app.push_toast(ToastKind::Info, format!("最多选择 {cap} 张参考图"), None);
            }
            Task::none()
        }
        Message::PickerConfirm => confirm_picker(app),
        Message::PickerCancel => {
            let for_gen = app.picker.as_ref().map(|p| p.for_gen).unwrap_or(false);
            app.picker = None;
            if for_gen && app.image_gen.is_some() {
                app.modal = Modal::ImageGen;
                Task::none()
            } else {
                app.modal = Modal::None;
                keys::restore_focus(app)
            }
        }

        // ---- 保存所选 ----
        Message::SaveRemove(tid) => {
            if let Some(save) = app.save.as_mut() {
                if save.status == SaveStatus::Saving {
                    return Task::none();
                }
                save.picked.retain(|x| *x != tid);
                save.error = None;
            }
            Task::none()
        }
        Message::SaveChar(id) => {
            let first_group = app.character(id).and_then(|c| c.groups.first().map(|g| g.id));
            if let Some(save) = app.save.as_mut() {
                save.char_id = Some(id);
                save.group_id = first_group;
                save.error = None;
            }
            Task::none()
        }
        Message::SaveGroup(gid) => {
            if let Some(save) = app.save.as_mut() {
                save.group_id = Some(gid);
                save.error = None;
            }
            Task::none()
        }
        Message::SaveConfirm => save_confirm(app),
        Message::SaveCancel => {
            let saving = app
                .save
                .as_ref()
                .map(|s| s.status == SaveStatus::Saving)
                .unwrap_or(false);
            if saving {
                return Task::none();
            }
            app.save = None;
            app.save_pending = None;
            if app.preview.is_some() {
                app.modal = Modal::Preview;
                apply_focus(app, Some(FocusKey::PreviewFavorite))
            } else {
                app.modal = Modal::None;
                keys::restore_focus(app)
            }
        }

        // ---- Toast / 通知 ----
        Message::ToastDismiss(id) => {
            app.dismiss_toast(id);
            Task::none()
        }
        Message::ToastAction(action) => match action {
            ToastAction::ViewGroup { char_id, group_id } => {
                app.page = Page::Characters;
                app.characters_page.selected_char = Some(char_id);
                app.characters_page.selected_group = group_id;
                app.modal = Modal::None;
                app.kbd_focus = None;
                Task::none()
            }
        },

        // ---- 命令面板 ----
        Message::PaletteQuery(q) => {
            app.palette_query = q.chars().take(60).collect();
            app.palette_index = 0;
            Task::none()
        }
        Message::PaletteHover(idx) => {
            app.palette_index = idx;
            Task::none()
        }
        Message::PaletteMove(d) => {
            let len = app.palette_items().len();
            if len > 0 {
                let cur = app.palette_index.min(len - 1) as isize;
                let next = (cur + d).rem_euclid(len as isize) as usize;
                app.palette_index = next;
            }
            Task::none()
        }
        Message::PaletteRun(idx) => run_palette(app, idx),

        // ---- 其他页面 / 设置 ----
        Message::GroupNew => {
            let Some(cid) = app
                .characters_page
                .selected_char
                .filter(|id| app.character(*id).is_some())
                .or_else(|| app.characters.first().map(|c| c.id))
            else {
                app.push_toast(ToastKind::Info, "请先新建角色，再创建分组", None);
                return Task::none();
            };
            let Some(c) = app.character(cid) else {
                return Task::none();
            };
            let named = c.groups.iter().filter(|g| g.id != 0).count();
            let value = format!("新分组 {}", named + 1);
            open_name_dialog(
                app,
                NameKind::NewGroup(cid),
                "新建分组",
                "folder-plus",
                "输入分组名称",
                value,
            )
        }
        Message::GroupRename(gid) => {
            let found = app
                .characters_page
                .selected_char
                .and_then(|cid| app.character(cid))
                .or_else(|| app.characters.first())
                .and_then(|c| {
                    c.groups
                        .iter()
                        .find(|g| g.id == gid)
                        .map(|g| (c.id, g.name.clone()))
                });
            let Some((cid, value)) = found else {
                return Task::none();
            };
            open_name_dialog(
                app,
                NameKind::RenameGroup(cid, gid),
                "重命名分组",
                "folder",
                "输入分组名称",
                value,
            )
        }
        Message::GroupDelete(gid) => {
            if gid == 0 {
                return Task::none();
            }
            let info = app.characters.iter().find_map(|c| {
                c.groups
                    .iter()
                    .find(|g| g.id == gid)
                    .map(|g| (c.id, g.name.clone(), g.images.len()))
            });
            let Some((cid, name, count)) = info else {
                return Task::none();
            };
            // 与 H3-Maker 一致：删除分组时组内图片移入「未分组」，不会删除图片。
            if let Some(c) = app.characters.iter_mut().find(|c| c.id == cid) {
                let moved: Vec<LibImage> = c
                    .groups
                    .iter()
                    .find(|g| g.id == gid)
                    .map(|g| g.images.clone())
                    .unwrap_or_default();
                c.groups.retain(|g| g.id != gid);
                if !c.groups.iter().any(|g| g.id == 0) {
                    c.groups.insert(0, Group { id: 0, name: "未分组".into(), images: Vec::new() });
                }
                if let Some(ung) = c.groups.iter_mut().find(|g| g.id == 0) {
                    ung.images.extend(moved);
                }
            }
            if app.characters_page.selected_group == gid {
                app.characters_page.selected_group = 0;
            }
            app.char_ui.upload_target_group = 0;
            let suffix = if count > 0 {
                format!("，{count} 张图片已移入未分组")
            } else {
                String::new()
            };
            app.push_toast(ToastKind::Success, format!("已删除分组「{name}」{suffix}"), None);
            Task::none()
        }
        Message::CharacterRename => {
            let found = app
                .characters_page
                .selected_char
                .and_then(|id| app.character(id))
                .or_else(|| app.characters.first())
                .map(|c| (c.id, c.name.clone()));
            let Some((cid, value)) = found else {
                return Task::none();
            };
            open_name_dialog(
                app,
                NameKind::RenameCharacter(cid),
                "重命名角色",
                "users",
                "输入角色名称",
                value,
            )
        }
        Message::NameInput(v) => {
            if let Some(d) = app.name_dialog.as_mut() {
                d.value = v.chars().take(30).collect();
            }
            Task::none()
        }
        Message::NameCancel => {
            app.name_dialog = None;
            app.modal = Modal::None;
            keys::restore_focus(app)
        }
        Message::NameConfirm => {
            let Some(d) = app.name_dialog.take() else {
                return Task::none();
            };
            let name = d.value.trim().to_string();
            if name.is_empty() {
                app.name_dialog = Some(d);
                app.push_toast(ToastKind::Info, "名称不能为空", None);
                return Task::none();
            }
            match d.kind {
                NameKind::NewGroup(cid) => {
                    let gid = app.next_id();
                    if let Some(c) = app.characters.iter_mut().find(|c| c.id == cid) {
                        c.groups.push(Group {
                            id: gid,
                            name: name.clone(),
                            images: Vec::new(),
                        });
                    }
                    app.characters_page.selected_char = Some(cid);
                    app.characters_page.selected_group = gid;
                    app.push_toast(ToastKind::Success, format!("已创建分组「{name}」"), None);
                }
                NameKind::RenameGroup(cid, gid) => {
                    if let Some(g) = app
                        .characters
                        .iter_mut()
                        .find(|c| c.id == cid)
                        .and_then(|c| c.groups.iter_mut().find(|g| g.id == gid))
                    {
                        g.name = name.clone();
                    }
                    app.push_toast(ToastKind::Success, format!("已将分组重命名为「{name}」"), None);
                }
                NameKind::RenameCharacter(cid) => {
                    if let Some(c) = app.characters.iter_mut().find(|c| c.id == cid) {
                        c.name = name.clone();
                    }
                    app.push_toast(ToastKind::Success, format!("已将角色重命名为「{name}」"), None);
                }
            }
            app.name_dialog = None;
            app.modal = Modal::None;
            keys::restore_focus(app)
        }
        // ---- H3-Maker 对齐：角色详情 / 图片生成弹窗 / 项目 ----
        Message::OpenCharacter(id) => {
            if app.character(id).is_none() {
                return Task::none();
            }
            app.characters_page.selected_char = Some(id);
            app.characters_page.selected_group = 0;
            app.char_ui.upload_target_group = 0;
            app.page = Page::CharacterDetail;
            app.modal = Modal::None;
            app.kbd_focus = None;
            app.text_active = None;
            Task::none()
        }
        Message::BackToCharacters => {
            app.page = Page::Characters;
            app.kbd_focus = None;
            app.text_active = None;
            Task::none()
        }
        Message::CharacterDelete(cid) => {
            let Some(c) = app.character(cid) else {
                return Task::none();
            };
            let name = c.name.clone();
            app.characters.retain(|c| c.id != cid);
            if app.characters_page.selected_char == Some(cid) {
                app.characters_page.selected_char = app.characters.first().map(|c| c.id);
            }
            app.page = Page::Characters;
            app.push_toast(ToastKind::Success, format!("已删除角色「{name}」"), None);
            Task::none()
        }
        Message::NewCharacterDialog => {
            app.focus_return = app.kbd_focus.clone();
            app.new_character = Some(NewCharacterState {
                name: String::new(),
                description: String::new(),
                error: None,
            });
            app.modal = Modal::NewCharacter;
            operation::focus(app.id_new_char.clone())
        }
        Message::NewCharacterName(v) => {
            if let Some(d) = app.new_character.as_mut() {
                d.name = v.chars().take(60).collect();
                d.error = None;
            }
            Task::none()
        }
        Message::NewCharacterDesc(v) => {
            if let Some(d) = app.new_character.as_mut() {
                d.description = v.chars().take(200).collect();
            }
            Task::none()
        }
        Message::NewCharacterConfirm => {
            let Some(d) = app.new_character.as_ref() else {
                return Task::none();
            };
            let name = d.name.trim().to_string();
            if name.is_empty() {
                if let Some(d) = app.new_character.as_mut() {
                    d.error = Some("请输入角色名称".into());
                }
                return Task::none();
            }
            let description = d.description.trim().to_string();
            let id = app.next_id();
            app.characters.insert(
                0,
                Character {
                    id,
                    name: name.clone(),
                    role: "自定义角色".into(),
                    description,
                    tags: vec!["角色"],
                    archived: false,
                    groups: vec![Group { id: 0, name: "未分组".into(), images: Vec::new() }],
                },
            );
            app.characters_page.selected_char = Some(id);
            app.new_character = None;
            app.modal = Modal::None;
            app.push_toast(ToastKind::Success, format!("已创建角色「{name}」"), None);
            keys::restore_focus(app)
        }
        Message::NewCharacterCancel => {
            app.new_character = None;
            app.modal = Modal::None;
            keys::restore_focus(app)
        }
        Message::CharUploadTarget(gid) => {
            app.char_ui.upload_target_group = gid;
            Task::none()
        }
        Message::CharUploadMock => {
            let Some(cid) = app.characters_page.selected_char else {
                return Task::none();
            };
            let target = app.char_ui.upload_target_group;
            let counter = app.char_ui.upload_counter;
            let key = model::mock_upload_key(counter);
            app.char_ui.upload_counter += 1;
            let img_id = app.next_id();
            let title = format!("本地上传 · mock_{:02}.png", counter + 1);
            let mut added = false;
            if let Some(c) = app.characters.iter_mut().find(|c| c.id == cid) {
                if !c.groups.iter().any(|g| g.id == 0) {
                    c.groups.insert(0, Group { id: 0, name: "未分组".into(), images: Vec::new() });
                }
                let gid = if c.groups.iter().any(|g| g.id == target) { target } else { 0 };
                if let Some(g) = c.groups.iter_mut().find(|g| g.id == gid) {
                    g.images.push(LibImage {
                        id: img_id,
                        key,
                        title: title.clone(),
                        archived: true,
                        source: model::ImageSource::Uploaded,
                        is_primary: false,
                    });
                    added = true;
                }
            }
            if added {
                app.push_toast(ToastKind::Success, format!("已上传参考图「{title}」"), None);
            }
            Task::none()
        }
        Message::ImagePrimary(_cid, img_id) => {
            for c in &mut app.characters {
                for g in &mut c.groups {
                    for img in &mut g.images {
                        img.is_primary = img.id == img_id;
                    }
                }
            }
            app.push_toast(ToastKind::Success, "已设为主图", None);
            Task::none()
        }
        Message::ImageMoveOpen(cid, img_id) => {
            let current = app
                .character(cid)
                .and_then(|c| {
                    c.groups
                        .iter()
                        .find(|g| g.images.iter().any(|i| i.id == img_id))
                        .map(|g| g.id)
                })
                .unwrap_or(0);
            app.focus_return = app.kbd_focus.clone();
            app.move_image = Some(MoveImageState {
                character_id: cid,
                image_id: img_id,
                target_group_id: current,
            });
            app.modal = Modal::MoveImage;
            Task::none()
        }
        Message::ImageMoveTarget(gid) => {
            if let Some(m) = app.move_image.as_mut() {
                m.target_group_id = gid;
            }
            Task::none()
        }
        Message::ImageMoveConfirm => {
            let Some(m) = app.move_image.take() else {
                return Task::none();
            };
            let mut moved_ok = false;
            let mut target_name = "未分组".to_string();
            if let Some(c) = app.characters.iter_mut().find(|c| c.id == m.character_id) {
                if !c.groups.iter().any(|g| g.id == 0) {
                    c.groups.insert(0, Group { id: 0, name: "未分组".into(), images: Vec::new() });
                }
                let target_exists = c.groups.iter().any(|g| g.id == m.target_group_id);
                let gid = if target_exists { m.target_group_id } else { 0 };
                let mut img: Option<LibImage> = None;
                for g in &mut c.groups {
                    if let Some(pos) = g.images.iter().position(|i| i.id == m.image_id) {
                        img = Some(g.images.remove(pos));
                        break;
                    }
                }
                if let Some(img) = img {
                    if let Some(g) = c.groups.iter_mut().find(|g| g.id == gid) {
                        target_name = g.name.clone();
                        g.images.push(img);
                        moved_ok = true;
                    }
                }
            }
            app.modal = Modal::None;
            if moved_ok {
                app.push_toast(ToastKind::Success, format!("已移动到「{target_name}」"), None);
            }
            keys::restore_focus(app)
        }
        Message::ImageMoveCancel => {
            app.move_image = None;
            app.modal = Modal::None;
            keys::restore_focus(app)
        }
        Message::ImageDelete(cid, img_id) => {
            let mut was_primary = false;
            if let Some(c) = app.characters.iter_mut().find(|c| c.id == cid) {
                for g in &mut c.groups {
                    if let Some(pos) = g.images.iter().position(|i| i.id == img_id) {
                        was_primary = g.images[pos].is_primary;
                        g.images.remove(pos);
                        break;
                    }
                }
                if was_primary && !c.groups.iter().any(|g| g.images.iter().any(|i| i.is_primary)) {
                    'outer: for g in &mut c.groups {
                        for img in &mut g.images {
                            img.is_primary = true;
                            break 'outer;
                        }
                    }
                }
            }
            app.push_toast(ToastKind::Info, "已删除参考图", None);
            Task::none()
        }
        Message::ImagePreviewOpen(cid, img_id) => {
            let found = app.character(cid).and_then(|c| {
                let cname = c.name.clone();
                c.groups.iter().find_map(|g| {
                    g.images
                        .iter()
                        .find(|i| i.id == img_id)
                        .map(|i| (i.key, i.title.clone(), cname.clone(), g.name.clone()))
                })
            });
            let Some((key, title, cname, group_name)) = found else {
                return Task::none();
            };
            app.focus_return = app.kbd_focus.clone();
            app.image_preview = Some(ImagePreviewState {
                key,
                file: None,
                title,
                subtitle: format!("{cname} · {group_name}"),
            });
            app.modal = Modal::ImagePreview;
            Task::none()
        }
        Message::ImagePreviewClose => {
            app.image_preview = None;
            if app.image_gen.is_some() {
                app.modal = Modal::ImageGen;
                Task::none()
            } else {
                app.modal = Modal::None;
                keys::restore_focus(app)
            }
        }
        Message::ImageGenOpen(cid) => {
            let Some(c) = app.character(cid) else {
                return Task::none();
            };
            let target = app.char_ui.upload_target_group;
            let gid = if c.groups.iter().any(|g| g.id == target) { target } else { 0 };
            app.focus_return = app.kbd_focus.clone();
            app.image_gen = Some(ImageGenState {
                character_id: cid,
                save_group_id: gid,
                brief: text_editor::Content::new(),
                prompt: text_editor::Content::new(),
                size: "1024x1024",
                count: 1,
                refs: Vec::new(),
                generating: false,
                gen_started: None,
                expand: GenExpand::Idle,
                expand_started: None,
                candidates: Vec::new(),
                saving: false,
                save_started: None,
                save_notice: None,
                size_menu_open: false,
            });
            app.modal = Modal::ImageGen;
            Task::none()
        }
        Message::ImageGenClose => {
            if let Some(state) = app.image_gen.as_ref() {
                if state.generating || state.saving {
                    return Task::none();
                }
            }
            app.image_gen = None;
            app.modal = Modal::None;
            keys::restore_focus(app)
        }
        Message::GenBriefAction(action) => {
            if let Some(state) = app.image_gen.as_mut() {
                state.brief.perform(action);
                let text = state.brief.text();
                if text.chars().count() > model::MAX_BRIEF_CHARS {
                    let truncated: String = text.chars().take(model::MAX_BRIEF_CHARS).collect();
                    state.brief = text_editor::Content::with_text(&truncated);
                }
            }
            Task::none()
        }
        Message::GenPromptAction(action) => {
            if let Some(state) = app.image_gen.as_mut() {
                state.prompt.perform(action);
            }
            Task::none()
        }
        Message::GenApplyScene(idx) => {
            if let Some(state) = app.image_gen.as_mut() {
                if let Some(sc) = model::SCENES.get(idx) {
                    state.brief = text_editor::Content::with_text(sc.text);
                    if state.expand == GenExpand::Failed(String::new()) {
                        state.expand = GenExpand::Idle;
                    }
                    state.expand = GenExpand::Idle;
                }
            }
            Task::none()
        }
        Message::GenExpandPrompt => {
            if app.offline {
                if let Some(state) = app.image_gen.as_mut() {
                    state.expand = GenExpand::Failed("引擎离线，无法扩写；恢复连接后重试。".into());
                }
                return Task::none();
            }
            if let Some(state) = app.image_gen.as_mut() {
                if state.brief.text().trim().is_empty() || state.expand == GenExpand::Loading {
                    return Task::none();
                }
                state.expand = GenExpand::Loading;
                state.expand_started = Some(Instant::now());
            }
            Task::none()
        }
        Message::GenRefPickOpen => {
            let Some(state) = app.image_gen.as_ref() else {
                return Task::none();
            };
            let char_id = state.character_id;
            let picked: Vec<&'static str> = state
                .refs
                .iter()
                .filter(|r| !r.uploaded)
                .map(|r| r.key)
                .collect();
            app.picker = Some(PickerState {
                replace: None,
                char_id,
                group_id: 0,
                query: String::new(),
                picked,
                for_gen: true,
            });
            app.modal = Modal::RefPicker;
            apply_focus(app, Some(FocusKey::PickerSearch))
        }
        Message::GenUploadRef => {
            let counter = app.char_ui.upload_counter;
            app.char_ui.upload_counter += 1;
            let key = model::mock_upload_key(counter);
            if let Some(state) = app.image_gen.as_mut() {
                if state.refs.len() >= model::MAX_REFS {
                    return Task::none();
                }
                state.refs.push(RefImage {
                    key,
                    title: format!("本地上传 · mock_{:02}.png", counter + 1),
                    uploaded: true,
                    file: None,
                });
            }
            Task::none()
        }
        Message::GenRefRemove(i) => {
            if let Some(state) = app.image_gen.as_mut() {
                if i < state.refs.len() {
                    state.refs.remove(i);
                }
            }
            Task::none()
        }
        Message::GenSizeMenuToggle => {
            if let Some(state) = app.image_gen.as_mut() {
                state.size_menu_open = !state.size_menu_open;
            }
            Task::none()
        }
        Message::GenSizePick(v) => {
            if model::SIZES.iter().any(|s| s.value == v) {
                if let Some(state) = app.image_gen.as_mut() {
                    state.size = v;
                    state.size_menu_open = false;
                }
            }
            Task::none()
        }
        Message::GenCount(n) => {
            if matches!(n, 1 | 2 | 4) {
                if let Some(state) = app.image_gen.as_mut() {
                    state.count = n;
                }
            }
            Task::none()
        }
        Message::GenGenerate => {
            if app.offline {
                app.push_toast(ToastKind::Error, "引擎离线，无法生成。请先恢复连接", None);
                return Task::none();
            }
            let Some(state) = app.image_gen.as_mut() else {
                return Task::none();
            };
            if state.generating || state.saving {
                return Task::none();
            }
            if state.prompt.text().trim().is_empty() {
                app.push_toast(ToastKind::Info, "请先填写提示词", None);
                return Task::none();
            }
            state.generating = true;
            state.gen_started = Some(Instant::now());
            state.candidates.clear();
            state.save_notice = None;
            state.size_menu_open = false;
            Task::none()
        }
        Message::GenToggleCandidate(id) => {
            if let Some(state) = app.image_gen.as_mut() {
                if let Some(c) = state.candidates.iter_mut().find(|c| c.id == id) {
                    c.selected = !c.selected;
                }
            }
            Task::none()
        }
        Message::GenSelectAllCandidates => {
            if let Some(state) = app.image_gen.as_mut() {
                let all = !state.candidates.is_empty() && state.candidates.iter().all(|c| c.selected);
                for c in &mut state.candidates {
                    c.selected = !all;
                }
            }
            Task::none()
        }
        Message::GenSaveGroup(gid) => {
            if let Some(state) = app.image_gen.as_mut() {
                state.save_group_id = gid;
            }
            Task::none()
        }
        Message::GenSaveSelected => {
            if app.offline {
                app.push_toast(ToastKind::Error, "引擎离线，无法保存。请先恢复连接", None);
                return Task::none();
            }
            if let Some(state) = app.image_gen.as_mut() {
                let any = state.candidates.iter().any(|c| c.selected);
                if !any || state.saving {
                    return Task::none();
                }
                state.saving = true;
                state.save_started = Some(Instant::now());
                state.save_notice = None;
            }
            Task::none()
        }
        Message::GenPreviewCandidate(id) => {
            let found = app
                .image_gen
                .as_ref()
                .and_then(|s| s.candidates.iter().find(|c| c.id == id).map(|c| c.key));
            if let Some(key) = found {
                app.focus_return = app.kbd_focus.clone();
                app.image_preview = Some(ImagePreviewState {
                    key,
                    file: None,
                    title: "生成结果预览".into(),
                    subtitle: "MiniMax H3 Image · AI 生成".into(),
                });
                app.modal = Modal::ImagePreview;
            }
            Task::none()
        }
        Message::ProjectNewDialog => {
            app.focus_return = app.kbd_focus.clone();
            app.project_dialog = Some(ProjectDialogState {
                mode: ProjectDialogMode::Create,
                name: String::new(),
                description: String::new(),
                cover_key: None,
                error: None,
            });
            app.modal = Modal::ProjectDialog;
            operation::focus(app.id_project_name.clone())
        }
        Message::ProjectEditCover(pid) => {
            let Some(p) = app.projects.iter().find(|p| p.id == pid) else {
                return Task::none();
            };
            app.focus_return = app.kbd_focus.clone();
            app.project_dialog = Some(ProjectDialogState {
                mode: ProjectDialogMode::EditCover(pid),
                name: p.name.clone(),
                description: p.description.clone(),
                cover_key: Some(p.cover_key),
                error: None,
            });
            app.modal = Modal::ProjectDialog;
            Task::none()
        }
        Message::ProjectDialogName(v) => {
            if let Some(d) = app.project_dialog.as_mut() {
                d.name = v.chars().take(60).collect();
                d.error = None;
            }
            Task::none()
        }
        Message::ProjectDialogDesc(v) => {
            if let Some(d) = app.project_dialog.as_mut() {
                d.description = v.chars().take(200).collect();
            }
            Task::none()
        }
        Message::ProjectDialogCover(key) => {
            if let Some(d) = app.project_dialog.as_mut() {
                d.cover_key = Some(key);
                d.error = None;
            }
            Task::none()
        }
        Message::ProjectDialogCancel => {
            app.project_dialog = None;
            app.modal = Modal::None;
            keys::restore_focus(app)
        }
        Message::ProjectDialogConfirm => {
            let Some(d) = app.project_dialog.take() else {
                return Task::none();
            };
            match d.mode {
                ProjectDialogMode::Create => {
                    let name = d.name.trim().to_string();
                    if name.is_empty() {
                        app.project_dialog = Some(ProjectDialogState { error: Some("请输入项目名称".into()), ..d });
                        return Task::none();
                    }
                    let Some(cover) = d.cover_key else {
                        app.project_dialog = Some(ProjectDialogState { error: Some("请选择封面图片".into()), ..d });
                        return Task::none();
                    };
                    let id = app.next_id();
                    app.projects.insert(
                        0,
                        Project {
                            id,
                            name: name.clone(),
                            description: d.description.trim().to_string(),
                            cover_key: cover,
                            updated: "刚刚",
                            tasks: Vec::new(),
                        },
                    );
                    app.project_dialog = None;
                    app.modal = Modal::None;
                    app.push_toast(ToastKind::Success, format!("已创建项目「{name}」"), None);
                    keys::restore_focus(app)
                }
                ProjectDialogMode::EditCover(pid) => {
                    if let (Some(p), Some(cover)) = (
                        app.projects.iter_mut().find(|p| p.id == pid),
                        d.cover_key,
                    ) {
                        p.cover_key = cover;
                    }
                    app.project_dialog = None;
                    app.modal = Modal::None;
                    app.push_toast(ToastKind::Success, "已更新项目封面", None);
                    keys::restore_focus(app)
                }
            }
        }
        Message::ProjectOpen(id) => {
            if app.projects.iter().any(|p| p.id == id) {
                app.selected_project = Some(id);
                app.page = Page::ProjectDetail;
                app.kbd_focus = None;
                app.text_active = None;
            }
            Task::none()
        }
        Message::ProjectBack => {
            app.page = Page::Projects;
            app.selected_project = None;
            Task::none()
        }
        Message::ProjectDelete(id) => {
            let name = app
                .projects
                .iter()
                .find(|p| p.id == id)
                .map(|p| p.name.clone())
                .unwrap_or_default();
            app.projects.retain(|p| p.id != id);
            if app.selected_project == Some(id) {
                app.selected_project = None;
            }
            app.page = Page::Projects;
            app.push_toast(ToastKind::Info, format!("已删除项目「{name}」"), None);
            Task::none()
        }
        Message::TaskOpen(pid, tid) => {
            if app
                .projects
                .iter()
                .find(|p| p.id == pid)
                .map(|p| p.tasks.iter().any(|t| t.id == tid))
                .unwrap_or(false)
            {
                app.selected_project = Some(pid);
                app.selected_task = Some((pid, tid));
                app.page = Page::TaskDetail;
                app.kbd_focus = None;
            }
            Task::none()
        }
        Message::TaskNew(pid) => {
            if app.projects.iter().any(|p| p.id == pid) {
                app.selected_project = Some(pid);
                app.page = Page::TaskCreate;
                app.kbd_focus = None;
            }
            Task::none()
        }
        Message::TaskDelete(pid, tid) => {
            if let Some(p) = app.projects.iter_mut().find(|p| p.id == pid) {
                let name = p
                    .tasks
                    .iter()
                    .find(|t| t.id == tid)
                    .map(|t| t.name.clone())
                    .unwrap_or_default();
                p.tasks.retain(|t| t.id != tid);
                app.push_toast(ToastKind::Info, format!("已删除任务「{name}」"), None);
            }
            Task::none()
        }
        Message::ProjectPickerOpen => {
            if app.projects.is_empty() {
                app.page = Page::Projects;
                return Task::none();
            }
            app.focus_return = app.kbd_focus.clone();
            app.project_picker_open = true;
            app.modal = Modal::ProjectPicker;
            Task::none()
        }
        Message::ProjectPickerClose => {
            app.project_picker_open = false;
            app.modal = Modal::None;
            keys::restore_focus(app)
        }
        Message::ProjectPickerChoose(pid) => {
            app.project_picker_open = false;
            app.modal = Modal::None;
            if app.projects.iter().any(|p| p.id == pid) {
                app.selected_project = Some(pid);
                app.page = Page::TaskCreate;
                app.kbd_focus = None;
            }
            Task::none()
        }
        Message::CharactersSelectChar(id) => {
            app.characters_page.selected_char = Some(id);
            app.characters_page.selected_group = 0;
            Task::none()
        }
        Message::CharactersSelectGroup(g) => {
            app.characters_page.selected_group = g;
            Task::none()
        }
        Message::SetOffline(b) => {
            app.offline = b;
            if b {
                app.push_toast(
                    ToastKind::Error,
                    "已切换为离线模拟：生成与保存暂不可用，可随时恢复",
                    None,
                );
            } else {
                app.push_toast(ToastKind::Success, "已恢复引擎连接", None);
            }
            Task::none()
        }
        Message::ToggleFailSaveOnce => {
            app.fail_save_once = !app.fail_save_once;
            let on = app.fail_save_once;
            app.push_toast(
                ToastKind::Info,
                if on { "已开启：下一次保存将模拟失败一次" } else { "已关闭「保存失败一次」模拟" },
                None,
            );
            Task::none()
        }
        Message::ToggleFailExpandOnce => {
            app.fail_expand_once = !app.fail_expand_once;
            let on = app.fail_expand_once;
            app.push_toast(
                ToastKind::Info,
                if on { "已开启：下一次 AI 扩写将模拟失败一次" } else { "已关闭「扩写失败一次」模拟" },
                None,
            );
            Task::none()
        }
        Message::ToggleFailTileOnce => {
            app.fail_tile_once = !app.fail_tile_once;
            let on = app.fail_tile_once;
            app.push_toast(
                ToastKind::Info,
                if on { "已开启：下一批生成将有 1 张瓦片模拟失败" } else { "已关闭「瓦片失败一次」模拟" },
                None,
            );
            Task::none()
        }
        Message::SettingsReset => {
            app.config = crate::theme::Config::default();
            app.refresh_palette();
            app.config.save();
            app.offline = false;
            app.fail_save_once = false;
            app.fail_expand_once = false;
            app.fail_tile_once = false;
            app.push_toast(ToastKind::Success, "已恢复默认设置", None);
            Task::none()
        }
        Message::SettingsOpenEngine => update(app, Message::CheckConnection),
        Message::GoStudioWithExample => {
            app.page = Page::Studio;
            update(app, Message::ExampleBrief)
        }

        Message::ActivateFocus => {
            if let Some(key) = app.kbd_focus.clone() {
                keys::activate(app, key)
            } else {
                Task::none()
            }
        }
        Message::FocusProbe => keys::probe_task(app),
        Message::FocusProbed(_, _) | Message::Focus(_) | Message::FocusTab(_) | Message::Blur => {
            Task::none()
        }
        Message::KeyEscape
        | Message::KeyActivate
        | Message::KeyFavorite
        | Message::KeyDelete
        | Message::KeyRefMove(_)
        | Message::KeyHelp
        | Message::KeySpace
        | Message::KeyArrow(_)
        | Message::KeyMod(_)
        | Message::KeyModEnter
        | Message::KeyDigit(_)
        | Message::KeyTab(_) => Task::none(),
        Message::Noop => Task::none(),
    }
}

// ---------------------------------------------------------------------------
// 辅助实现
// ---------------------------------------------------------------------------

fn app_char_group_exists(app: &App, cid: u64, gid: u64) -> bool {
    app.character(cid)
        .map(|c| c.groups.iter().any(|g| g.id == gid))
        .unwrap_or(false)
}

fn new_session(app: &mut App) -> Task<Message> {
    let id = app.next_id();
    let sess = Session {
        id,
        title: "未命名生成".into(),
        day: Day::Today,
        time: "刚刚",
        brief: text_editor::Content::new(),
        prompt: text_editor::Content::new(),
        size: "1024x1024",
        count: 4,
        refs: Vec::new(),
        character_id: None,
        group_id: None,
        tiles: Vec::new(),
        batch_seq: 0,
        cancelled: false,
        info_dismissed: false,
        seed_counter: 0,
    };
    app.sessions.insert(0, sess);
    app.studio.active_session = id;
    app.studio.selected.clear();
    app.studio.compare = None;
    app.studio.large_tile = None;
    app.studio.open_menu = InspectorMenu::None;
    app.studio.banner = None;
    app.studio.filter = CanvasFilter::All;
    app.studio.view = ViewMode::Grid;
    app.studio.history_open = false;
    app.studio.ref_cursor = 0;
    app.studio.hover_tile = None;
    app.studio.hover_slot = None;
    app.page = Page::Studio;
    app.modal = Modal::None;
    app.kbd_focus = None;
    keys::focus_text_end(app, FocusKey::BriefEditor)
}

fn toggle_selected(app: &mut App, id: TileId) {
    if let Some(pos) = app.studio.selected.iter().position(|x| *x == id) {
        app.studio.selected.remove(pos);
    } else {
        app.studio.selected.push(id);
    }
    if let Some(cmp) = app.studio.compare.clone() {
        let s = app.studio.selected.clone();
        if s.len() < 2 {
            app.studio.compare = None;
        } else {
            app.studio.compare = Some(CompareState { ratio: cmp.ratio, left: s[0], right: s[1] });
        }
    }
}

fn preview_step(app: &mut App, dir: isize) -> Task<Message> {
    let Some(cur) = app.preview.as_ref().map(|p| p.tile_id) else {
        return Task::none();
    };
    let Some(s) = app.active_session() else { return Task::none() };
    let mut ids = app.visible_tile_ids(s);
    ids.retain(|id| s.tile(*id).map(|t| t.state.is_done()).unwrap_or(false));
    if ids.is_empty() {
        return Task::none();
    }
    let pos = ids.iter().position(|x| *x == cur).unwrap_or(0) as isize;
    let next = (pos + dir).rem_euclid(ids.len() as isize) as usize;
    if let Some(p) = app.preview.as_mut() {
        p.tile_id = ids[next];
        p.zoomed = false;
    }
    if let Some(f) = app.kbd_focus.as_mut() {
        if matches!(f, FocusKey::Tile(_)) {
            *f = FocusKey::Tile(ids[next]);
        }
    }
    Task::none()
}

fn open_name_dialog(
    app: &mut App,
    kind: NameKind,
    title: &str,
    icon: &'static str,
    placeholder: &'static str,
    value: String,
) -> Task<Message> {
    app.focus_return = app.kbd_focus.clone();
    app.name_dialog = Some(NameDialogState {
        kind,
        title: title.to_string(),
        icon,
        placeholder,
        value,
    });
    app.modal = Modal::NameDialog;
    apply_focus(app, Some(FocusKey::NameInput))
}

fn open_save_for(app: &mut App, tiles: Vec<TileId>) -> Task<Message> {
    if tiles.is_empty() {
        return Task::none();
    }
    let sess_char = app.active_session().and_then(|s| s.character_id);
    let sess_group = app.active_session().and_then(|s| s.group_id);
    let char_id = sess_char
        .filter(|c| app.character(*c).is_some())
        .or_else(|| app.characters.first().map(|c| c.id));
    let group_id = char_id.and_then(|cid| {
        let c = app.character(cid)?;
        sess_group
            .filter(|g| c.groups.iter().any(|x| x.id == *g))
            .or_else(|| c.groups.first().map(|g| g.id))
    });
    if app.modal != Modal::Preview && app.modal != Modal::Save {
        app.focus_return = app.kbd_focus.clone();
    }
    app.save = Some(SaveState {
        picked: tiles,
        char_id,
        group_id,
        status: SaveStatus::Idle,
        error: None,
    });
    app.save_pending = None;
    app.save_started = None;
    app.modal = Modal::Save;
    // 默认焦点落在主操作上：⌘S 后直接 Enter 即可保存；Tab 再进入角色 / 分组选择
    apply_focus(app, Some(FocusKey::SaveConfirm))
}

fn picker_capacity(app: &App) -> usize {
    let refs_len = app.active_session().map(|s| s.refs.len()).unwrap_or(0);
    let replacing = app.picker.as_ref().map(|p| p.replace.is_some()).unwrap_or(false);
    let base = if replacing { refs_len.saturating_sub(1) } else { refs_len };
    model::MAX_REFS.saturating_sub(base)
}

fn open_picker(app: &mut App, slot: usize) -> Task<Message> {
    let (refs_len, sess_char) = match app.active_session() {
        Some(s) => (s.refs.len(), s.character_id),
        None => return Task::none(),
    };
    let replace = if slot < refs_len {
        Some(slot)
    } else if refs_len >= model::MAX_REFS {
        Some(refs_len - 1)
    } else {
        None
    };
    let char_id = sess_char
        .filter(|c| app.character(*c).is_some())
        .or_else(|| app.characters.first().map(|c| c.id))
        .unwrap_or(0);
    app.focus_return = app.kbd_focus.clone();
    app.picker = Some(PickerState {
        replace,
        char_id,
        group_id: 0,
        query: String::new(),
        picked: Vec::new(),
        for_gen: false,
    });
    app.modal = Modal::RefPicker;
    apply_focus(app, Some(FocusKey::PickerSearch))
}

fn ref_title(app: &App, key: &str) -> String {
    for c in &app.characters {
        for g in &c.groups {
            for img in &g.images {
                if img.key == key {
                    return img.title.clone();
                }
            }
        }
    }
    "已选参考图".into()
}

fn confirm_picker(app: &mut App) -> Task<Message> {
    let Some(p) = app.picker.take() else {
        return Task::none();
    };
    let picked = p.picked.clone();
    if p.for_gen {
        let mut library_refs: Vec<RefImage> = picked
            .iter()
            .map(|key| RefImage {
                key,
                title: ref_title(app, key),
                uploaded: false,
                file: None,
            })
            .collect();
        if let Some(state) = app.image_gen.as_mut() {
            for r in state.refs.iter().filter(|r| r.uploaded) {
                library_refs.push(r.clone());
            }
            library_refs.truncate(model::MAX_REFS);
            state.refs = library_refs;
        }
        app.modal = if app.image_gen.is_some() { Modal::ImageGen } else { Modal::None };
        return Task::none();
    }
    let mut titles: Vec<String> = Vec::new();
    for key in &picked {
        titles.push(ref_title(app, key));
    }
    if let Some(sess) = app.active_session_mut() {
        match p.replace {
            Some(i) => {
                if let Some(first) = picked.first() {
                    let title = titles.first().cloned().unwrap_or_else(|| "已选参考图".into());
                    if i < sess.refs.len() {
                        sess.refs[i] = RefImage { key: first, title, uploaded: false, file: None };
                    }
                }
            }
            None => {
                for (key, title) in picked.iter().zip(titles.iter()) {
                    if sess.refs.len() < model::MAX_REFS {
                        sess.refs.push(RefImage { key, title: title.clone(), uploaded: false, file: None });
                    }
                }
            }
        }
    }
    app.modal = Modal::None;
    app.studio.open_menu = InspectorMenu::None;
    if !picked.is_empty() {
        app.push_toast(ToastKind::Success, format!("已更新 {} 张参考图", picked.len()), None);
    }
    keys::restore_focus(app)
}

enum EditorKind {
    Brief,
    Prompt,
}

fn apply_editor_action(app: &mut App, kind: EditorKind, action: text_editor::Action) -> Task<Message> {
    let key = match kind {
        EditorKind::Brief => FocusKey::BriefEditor,
        EditorKind::Prompt => FocusKey::PromptEditor,
    };
    let is_edit = matches!(
        action,
        text_editor::Action::Edit(text_editor::Edit::Insert(_))
            | text_editor::Action::Edit(text_editor::Edit::Paste(_))
            | text_editor::Action::Edit(text_editor::Edit::Backspace)
            | text_editor::Action::Edit(text_editor::Edit::Delete)
    );
    let mut hit_limit = false;
    if let Some(sess) = app.sessions.iter_mut().find(|s| s.id == app.studio.active_session) {
        match kind {
            EditorKind::Brief => {
                let before = sess.brief.text();
                sess.brief.perform(action);
                if sess.brief_chars() > model::MAX_BRIEF_CHARS {
                    let truncated: String = before.chars().take(model::MAX_BRIEF_CHARS).collect();
                    sess.brief = text_editor::Content::with_text(&truncated);
                    hit_limit = true;
                }
            }
            EditorKind::Prompt => {
                sess.prompt.perform(action);
            }
        }
    }
    app.brief_limit_hit = hit_limit && matches!(kind, EditorKind::Brief);
    if hit_limit {
        app.push_toast(
            ToastKind::Warning,
            format!("生成描述最多 {} 个字符，超出部分已截断", model::MAX_BRIEF_CHARS),
            None,
        );
    }
    if is_edit && app.kbd_focus.as_ref() != Some(&key) {
        app.kbd_focus = Some(key.clone());
        app.text_active = Some(key);
    }
    Task::none()
}

fn expand_prompt(app: &mut App) -> Task<Message> {
    if app.expand == ExpandState::Loading {
        return Task::none();
    }
    let brief_empty = app
        .active_session()
        .map(|s| s.brief_text().trim().is_empty())
        .unwrap_or(true);
    if brief_empty {
        app.push_toast(ToastKind::Info, "请先填写生成描述，再使用 AI 扩写", None);
        return Task::none();
    }
    if app.offline {
        app.expand = ExpandState::Failed("引擎离线，无法扩写；恢复连接后重试。".into());
        app.expand_started = None;
        app.expand_session = Some(app.studio.active_session);
        return Task::none();
    }
    app.expand = ExpandState::Loading;
    app.expand_started = Some(Instant::now());
    app.expand_session = Some(app.studio.active_session);
    app.studio.open_menu = InspectorMenu::None;
    Task::none()
}

fn start_generate(app: &mut App) -> Task<Message> {
    if app.generating.is_some() {
        app.push_toast(
            ToastKind::Info,
            "已有生成任务进行中，请等待完成或先取消当前生成",
            None,
        );
        return Task::none();
    }
    if app.offline {
        app.push_toast(ToastKind::Error, "引擎离线，无法生成。请在设置或命令面板中恢复连接", None);
        return Task::none();
    }
    let can = app
        .active_session()
        .map(|s| s.can_generate_input())
        .unwrap_or(false);
    if !can {
        app.push_toast(ToastKind::Info, "请先填写生成描述或最终提示词", None);
        return Task::none();
    }
    let now = Instant::now();
    let sid = app.studio.active_session;
    let count = app
        .active_session()
        .map(|s| s.count.clamp(model::MIN_COUNT, model::MAX_COUNT))
        .unwrap_or(1) as usize;

    let mut ids = Vec::with_capacity(count);
    let mut batch = 0u32;
    for i in 0..count {
        let id = app.next_id();
        ids.push(id);
        if let Some(sess) = app.sessions.iter_mut().find(|s| s.id == sid) {
            batch = sess.batch_seq + 1;
            sess.tiles.push(Tile {
                id,
                batch,
                state: TileState::Pending(PendingTile {
                    progress: if i == 0 { 0.0 } else { 0.0 },
                    stage: "解析参考图与描述",
                }),
                appeared: None,
            });
        }
    }
    if let Some(sess) = app.sessions.iter_mut().find(|s| s.id == sid) {
        sess.batch_seq = batch;
        sess.cancelled = false;
    }
    let fail_index = if app.fail_tile_once {
        app.fail_tile_once = false;
        Some(count.saturating_sub(1))
    } else {
        None
    };
    app.generating = Some(GenJob {
        session_id: sid,
        tile_ids: ids,
        next_index: 0,
        started: now,
        image_started_offset_ms: 0,
        per_image_ms: app.per_image_ms,
        fail_index,
        retry: false,
        batch,
    });
    app.studio.banner = None;
    app.studio.open_menu = InspectorMenu::None;
    app.studio.compare = None;
    app.studio.selected.clear();
    app.studio.large_tile = None;
    app.studio.filter = CanvasFilter::All;
    app.studio.view = ViewMode::Grid;
    // 清除真实输入焦点，避免 FocusProbe 把残留焦点写回 text_active 并阻断全局快捷键
    apply_focus(app, None)
}

fn retry_tile(app: &mut App, id: TileId) -> Task<Message> {
    if app.generating.is_some() {
        app.push_toast(ToastKind::Info, "已有生成任务进行中，请等待完成后再重试", None);
        return Task::none();
    }
    if app.offline {
        app.push_toast(ToastKind::Error, "引擎离线，无法重试。请先恢复连接", None);
        return Task::none();
    }
    let sid = app.studio.active_session;
    let is_failed = app
        .active_session()
        .and_then(|s| s.tile(id))
        .map(|t| t.state.is_failed())
        .unwrap_or(false);
    if !is_failed {
        return Task::none();
    }
    let now = Instant::now();
    let per = app.per_image_ms + 200;
    let mut batch = 1;
    if let Some(sess) = app.sessions.iter_mut().find(|s| s.id == sid) {
        batch = sess.batch_seq + 1;
        sess.batch_seq = batch;
        if let Some(t) = sess.tiles.iter_mut().find(|t| t.id == id) {
            t.batch = batch;
            t.state = TileState::Pending(PendingTile {
                progress: 0.0,
                stage: "解析参考图与描述",
            });
            t.appeared = None;
        }
    }
    app.generating = Some(GenJob {
        session_id: sid,
        tile_ids: vec![id],
        next_index: 0,
        started: now,
        image_started_offset_ms: 0,
        per_image_ms: per,
        fail_index: None,
        retry: true,
        batch,
    });
    app.studio.banner = None;
    app.studio.open_menu = InspectorMenu::None;
    app.studio.filter = CanvasFilter::All;
    app.push_toast(ToastKind::Info, "已开始重试失败的那张图片", None);
    Task::none()
}

fn cancel_generate(app: &mut App) -> Task<Message> {
    let Some(job) = app.generating.take() else {
        return Task::none();
    };
    let sid = job.session_id;
    let remaining: Vec<TileId> = job.tile_ids[job.next_index.min(job.tile_ids.len())..].to_vec();
    let mut removed = 0usize;
    if let Some(sess) = app.sessions.iter_mut().find(|s| s.id == sid) {
        let before = sess.tiles.len();
        sess.tiles.retain(|t| !remaining.contains(&t.id));
        removed = before - sess.tiles.len();
        if !job.retry {
            sess.cancelled = true;
        }
    }
    if app.studio.active_session == sid {
        app.studio.selected.retain(|id| !remaining.contains(id));
        if app.studio.large_tile.map(|x| remaining.contains(&x)).unwrap_or(false) {
            app.studio.large_tile = None;
        }
        app.studio.compare = None;
    }
    let kept = job.tile_ids.len().saturating_sub(removed);
    if job.retry {
        app.push_toast(ToastKind::Info, "已取消重试，可稍后再次重试该张", None);
    } else {
        app.push_toast(
            ToastKind::Info,
            format!("已取消生成，保留已完成的 {kept} 张（本机已停止等待，远端引擎可能仍在执行）"),
            None,
        );
    }
    Task::none()
}

fn toggle_compare(app: &mut App) -> Task<Message> {
    if app.studio.compare.is_some() {
        app.studio.compare = None;
        return Task::none();
    }
    let ids: Vec<TileId> = match app.active_session() {
        Some(s) => app
            .visible_tile_ids(s)
            .into_iter()
            .filter(|id| s.tile(*id).map(|t| t.state.is_done()).unwrap_or(false))
            .collect(),
        None => Vec::new(),
    };
    if ids.len() < 2 {
        app.push_toast(ToastKind::Info, "对比模式需要至少 2 张已完成图片", None);
        return Task::none();
    }
    app.studio.view = ViewMode::Grid;
    app.focus_return = app.kbd_focus.clone();
    app.studio.compare = Some(CompareState { ratio: 0.5, left: ids[0], right: ids[1] });
    app.studio.selected = ids;
    Task::none()
}

fn save_confirm(app: &mut App) -> Task<Message> {
    let Some(save) = app.save.as_ref() else {
        return Task::none();
    };
    if save.status == SaveStatus::Saving {
        return Task::none();
    }
    let picked = save.picked.clone();
    let char_id = save.char_id;
    let group_id = save.group_id;
    if picked.is_empty() {
        if let Some(s) = app.save.as_mut() {
            s.error = Some("请至少保留一张待保存的图片，或取消本次保存。".into());
        }
        return Task::none();
    }
    let Some(cid) = char_id.filter(|c| app.character(*c).is_some()) else {
        if let Some(s) = app.save.as_mut() {
            s.error = Some("请先选择目标角色。".into());
        }
        return Task::none();
    };
    if app.offline {
        if let Some(s) = app.save.as_mut() {
            s.status = SaveStatus::Idle;
            s.error = Some("引擎离线，无法保存。请检查连接后重试。".into());
        }
        return Task::none();
    }
    let fail = if app.fail_save_once {
        app.fail_save_once = false;
        true
    } else {
        false
    };
    if let Some(s) = app.save.as_mut() {
        s.status = SaveStatus::Saving;
        s.error = None;
    }
    app.save_started = Some(Instant::now());
    app.save_pending = Some(SavePending {
        picked,
        char_id: cid,
        group_id,
        fail,
        offline: app.offline,
    });
    Task::none()
}

/// 处理拖入窗口的文件：SVG 作为真实参考图加入；其他格式给出明确的原型边界提示。
fn handle_file_drop(app: &mut App, path: std::path::PathBuf) -> Task<Message> {
    if app.page != Page::Studio || app.modal != Modal::None {
        return Task::none();
    }
    let len = app.active_session().map(|s| s.refs.len()).unwrap_or(0);
    if len >= model::MAX_REFS {
        app.push_toast(ToastKind::Info, "最多 4 张参考图，请先移除一张再拖入", None);
        return Task::none();
    }
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let name = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("拖入的参考图")
        .to_string();
    if ext != "svg" {
        app.push_toast(
            ToastKind::Info,
            "原型阶段仅支持拖入 SVG 图片；其他格式请使用「上传模拟图」",
            None,
        );
        return Task::none();
    }
    match std::fs::metadata(&path) {
        Ok(meta) if meta.is_file() && meta.len() <= 4 * 1024 * 1024 => {
            let handle = iced::widget::svg::Handle::from_path(&path);
            let new_len = if let Some(sess) = app.active_session_mut() {
                sess.refs.push(RefImage {
                    key: "studio-1",
                    title: name.clone(),
                    uploaded: true,
                    file: Some(handle),
                });
                sess.refs.len()
            } else {
                0
            };
            app.studio.ref_cursor = new_len.saturating_sub(1);
            app.push_toast(ToastKind::Success, format!("已添加参考图「{name}」"), None);
        }
        Ok(_) => app.push_toast(ToastKind::Error, "无法添加：文件为空或超过 4MB", None),
        Err(_) => app.push_toast(ToastKind::Error, "无法添加：文件不可读取", None),
    }
    Task::none()
}

fn run_palette(app: &mut App, idx: usize) -> Task<Message> {
    let items = app.palette_items();
    let Some(item) = items.get(idx).map(|it| it.cmd) else {
        return Task::none();
    };
    if app.modal == Modal::Palette {
        app.modal = Modal::None;
    }
    let unfocus = apply_focus(app, None);
    let task = match item {
        PaletteCmd::Page(p) => {
            app.kbd_focus = None;
            app.focus_return = None;
            update(app, Message::Nav(p))
        }
        PaletteCmd::NewProject => {
            app.focus_return = None;
            app.kbd_focus = None;
            update(app, Message::ProjectNewDialog)
        }
        PaletteCmd::NewCharacter => {
            app.focus_return = None;
            app.kbd_focus = None;
            update(app, Message::NewCharacterDialog)
        }
        PaletteCmd::ToggleTheme => {
            let target = if app.is_dark() { ThemeMode::Light } else { ThemeMode::Dark };
            app.config.theme = target;
            app.refresh_palette();
            app.config.save();
            keys::restore_focus(app)
        }
        PaletteCmd::OpenShortcuts => {
            app.modal = Modal::Shortcuts;
            Task::none()
        }
        PaletteCmd::OpenSettingsMock => {
            app.kbd_focus = None;
            app.focus_return = None;
            update(app, Message::Nav(Page::Settings))
        }
        PaletteCmd::SetOffline(b) => update(app, Message::SetOffline(b)),
    };
    Task::batch([unfocus, task])
}

/// 当前会话中按筛选 / 排序后仍可见的已完成瓦片 id。
/// 供自动化脚本（`SF_AUTO`）选择保存 / 预览 / 对比目标。
pub fn done_visible_ids(app: &App) -> Vec<TileId> {
    let Some(session) = app.active_session() else {
        return Vec::new();
    };
    app.visible_tile_ids(session)
        .into_iter()
        .filter(|id| session.tile(*id).map(|t| t.state.is_done()).unwrap_or(false))
        .collect()
}


