//! 左侧导航栏：品牌区 + 「我的音乐」分组 + 导航行。
//!
//! 行高、间距、图标尺寸全部来自 `theme`，选中态用 `SURFACE_SELECTED`，
//! 图标在选中时变成强调色 —— 和官方客户端一样，强调色只出现在「当前项」上。

use gpui::prelude::*;
use gpui::{
    div, img, px, svg, AnyElement, ClickEvent, Context, IntoElement, MouseButton, MouseDownEvent,
};

use crate::app::{Nav, QueueOrigin, Root};
use crate::ui::{icons, theme};
use sodam_core::models::PlaylistItem;

/// 导航项的图标名（Lucide 线性图标）。
fn icon_name(nav: Nav) -> &'static str {
    match nav {
        Nav::Home => "house",
        Nav::Scenes => "radio",
        Nav::Search => "search",
        Nav::Liked => "heart",
        Nav::Library => "list-music",
        Nav::Artist | Nav::Album => "search",
        Nav::Settings => "settings",
        Nav::Lyrics => "music",
    }
}

fn nav_row(
    nav: Nav,
    label: String,
    selected: bool,
    playlist_menu: bool,
    cx: &mut Context<Root>,
) -> AnyElement {
    let foreground = if selected {
        theme::text()
    } else {
        theme::text_muted()
    };
    let icon_color = if selected {
        theme::accent()
    } else {
        theme::text_muted()
    };
    let mut row = div()
        .id(("nav", nav as usize))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(theme::space::MD))
        .h(theme::nav_row())
        .px(px(theme::space::MD))
        .rounded(px(theme::radius::ROW))
        .cursor_pointer()
        .when(selected, |this| this.bg(theme::surface_selected()))
        .when(!selected, |this| {
            this.hover(|style| style.bg(theme::surface_hover()))
        })
        .text_color(foreground)
        .text_size(theme::Text::Body.size())
        .on_click(cx.listener(move |root, _event: &ClickEvent, _window, cx| {
            root.sidebar_menu = None;
            // 未登录时只放行「设置」，其他入口都拦回去（登录在设置 → 账户）
            if root.settings.cookie.trim().is_empty() && nav != Nav::Settings {
                root.set_nav(Nav::Settings, cx);
                root.set_status("请先在「设置 → 账户」扫码登录", &[]);
                return;
            }
            if nav == Nav::Home {
                root.activate_recommendation(cx);
            } else {
                root.set_nav(nav, cx);
            }
        }));
    if playlist_menu {
        row = row.on_mouse_down(
            MouseButton::Right,
            cx.listener(|root, event: &MouseDownEvent, _window, cx| {
                root.song_menu = None;
                root.playlist_picker = None;
                root.quality_menu = None;
                root.sidebar_menu = Some(event.position);
                cx.notify();
            }),
        );
    }
    row.child(
        svg()
            .path(icons::path(icon_name(nav)))
            .size(px(theme::ICON))
            .flex_none()
            .text_color(icon_color),
    )
    .child(div().min_w_0().truncate().child(label))
    .into_any_element()
}

fn playlist_nav_row(
    playlist: &PlaylistItem,
    active: bool,
    cx: &mut Context<Root>,
) -> AnyElement {
    let id = playlist.id.clone();
    let title = playlist.title.clone();
    div()
        .id(gpui::ElementId::Name(
            format!("sidebar-playlist-{}", playlist.id).into(),
        ))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(theme::space::SM))
        .h(px(32.0))
        .ml(px(theme::space::SM))
        .pl(px(theme::space::MD))
        .pr(px(theme::space::MD))
        .rounded(px(theme::radius::ROW))
        .cursor_pointer()
        .when(active, |this| this.bg(theme::surface_selected()))
        .when(!active, |this| {
            this.hover(|style| style.bg(theme::surface_hover()))
        })
        .on_click(cx.listener(move |root, _event: &ClickEvent, _window, cx| {
            root.sidebar_menu = None;
            if root.nav != Nav::Library {
                root.set_nav(Nav::Library, cx);
            }
            root.open_playlist(id.clone(), Some(title.clone()), cx);
        }))
        .child(
            svg()
                .path(icons::path("list-music"))
                .size(px(theme::ICON_SM))
                .flex_none()
                .text_color(if active {
                    theme::accent()
                } else {
                    theme::text_faint()
                }),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .truncate()
                .text_size(theme::Text::Small.size())
                .text_color(if active {
                    theme::text()
                } else {
                    theme::text_muted()
                })
                .child(playlist.title.clone()),
        )
        .into_any_element()
}

fn section_label(text: &str) -> impl IntoElement {
    div()
        .px(px(theme::space::MD))
        .pt(px(theme::space::LG))
        .pb(px(theme::space::SM))
        .text_size(theme::Text::Tiny.size())
        .text_color(theme::text_faint())
        .child(text.to_string())
}

/// 渲染导航栏：点击切换 [`Root::nav`]。
/// `own_titlebar`：窗口使用客户端装饰时，内容需要为自绘标题栏让出高度。
pub fn render(root: &Root, cx: &mut Context<Root>, own_titlebar: bool) -> impl IntoElement {
    let current = root.nav;
    let playing = current == Nav::Lyrics;
    let origin = root.queue_origin.clone();
    // 切换队列时立刻用目标来源决定高亮，避免推荐 -> 听歌模式闪一次推荐。
    let active_origin = root
        .switching_queue
        .clone()
        .unwrap_or_else(|| origin.clone());
    let home_active = if playing {
        matches!(active_origin, QueueOrigin::Feed)
    } else {
        current == Nav::Home
    };
    let scene_active = if playing {
        matches!(active_origin, QueueOrigin::FeedMode(_))
    } else {
        current == Nav::Scenes
    };
    let liked_active = if playing {
        matches!(active_origin, QueueOrigin::Liked)
    } else {
        current == Nav::Liked
    };
    let library_active = if playing {
        matches!(active_origin, QueueOrigin::Playlist(_))
    } else {
        current == Nav::Library
    };
    let labels: std::collections::HashMap<Nav, String> = [
        Nav::Home,
        Nav::Scenes,
        Nav::Search,
        Nav::Liked,
        Nav::Library,
        Nav::Settings,
    ]
    .into_iter()
    .map(|nav| (nav, root.nav_display_label(nav)))
    .collect();
    let main_items: Vec<AnyElement> = [Nav::Home, Nav::Scenes, Nav::Search]
        .into_iter()
        .map(|nav| {
            let active = match nav {
                Nav::Home => home_active,
                Nav::Scenes => scene_active,
                _ => current == nav,
            };
            nav_row(nav, labels[&nav].clone(), active, false, cx)
        })
        .collect();
    let library_items: Vec<AnyElement> = [Nav::Liked, Nav::Library]
        .into_iter()
        .map(|nav| {
            let active = match nav {
                Nav::Liked => liked_active,
                Nav::Library => library_active,
                _ => current == nav,
            };
            nav_row(
                nav,
                labels[&nav].clone(),
                active,
                nav == Nav::Library,
                cx,
            )
        })
        .collect();
    let footer_items: Vec<AnyElement> = [Nav::Settings]
        .into_iter()
        .map(|nav| nav_row(nav, labels[&nav].clone(), nav == current, false, cx))
        .collect();

    // 我的歌单被选中时直接展开歌单列表；加载中 / 空列表给一行说明。
    let mut expanded_playlists: Vec<AnyElement> = Vec::new();
    if library_active && !root.settings.cookie.trim().is_empty() {
        if root.playlists.is_empty() {
            expanded_playlists.push(
                div()
                    .ml(px(theme::space::SM))
                    .px(px(theme::space::MD))
                    .py(px(theme::space::XS))
                    .text_size(theme::Text::Tiny.size())
                    .text_color(theme::text_faint())
                    .child(if root.loading_library {
                        root.tr("正在读取歌单…")
                    } else {
                        root.tr("还没有歌单")
                    })
                    .into_any_element(),
            );
        } else {
            for playlist in &root.playlists {
                let active = match current {
                    Nav::Library => root
                        .open_playlist
                        .as_ref()
                        .is_some_and(|(id, _, _)| id == &playlist.id),
                    Nav::Lyrics => matches!(&origin, QueueOrigin::Playlist(id) if id == &playlist.id),
                    _ => false,
                };
                expanded_playlists.push(playlist_nav_row(playlist, active, cx));
            }
        }
    }

    div()
        .flex()
        .flex_col()
        .w(px(theme::SIDEBAR_W))
        .h_full()
        .flex_none()
        .bg(theme::bg())
        .border_r_1()
        .border_color(theme::border())
        .p(px(theme::space::MD))
        // 两个平台都让侧边栏底色铺到窗口顶部，只给内容留标题栏高度。
        .when(cfg!(target_os = "macos"), |this| {
            this.pt(px(28.0 + theme::space::MD))
        })
        .when(own_titlebar, |this| {
            this.pt(px(super::titlebar::STRIP_HEIGHT + theme::space::MD))
        })
        .gap(px(theme::space::XS))
        .child(
            // 品牌区：强调色圆角块 + 名称，和官方客户端左上角一致
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(theme::space::MD))
                .px(px(theme::space::MD))
                .py(px(theme::space::MD))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(28.0))
                        .rounded(px(theme::radius::ROW))
                        .overflow_hidden()
                        .child(img("icons/sodam-logo.svg").size(px(28.0))),
                )
                .child(
                    div()
                        .text_size(theme::Text::Large.size())
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme::text())
                        .child("SodaM"),
                ),
        )
        .child(
            div()
                .id("sidebar-scroll")
                .flex()
                .flex_col()
                .flex_1()
                .min_h(px(0.0))
                .gap(px(theme::space::XS))
                .overflow_y_scroll()
                .track_scroll(&root.sidebar_scroll)
                .children(main_items)
                .child(section_label(root.tr("我的音乐")))
                .children(library_items)
                .children(expanded_playlists),
        )
        .children(footer_items)
}