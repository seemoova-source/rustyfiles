//! «الملفات اللي بتنسى»: the files in a folder that nothing has touched for a year, heaviest first, so
//! the space they take can be seen and given back.
//!
//! Opened from the start argument [`LAUNCH_ARG`] (`Dar.exe --forgotten`). It walks the Downloads folder
//! (or the folder it was started in) four levels deep and keeps the files whose last change is older
//! than a year.

use std::path::{Path, PathBuf};

use gpui_kit::assets::IconName as L;
use gpui_kit::component::{Icon, h_flex, v_flex};
use gpui_kit::*;
use rf_core::format;

use crate::theme::{self, Palette};

/// The start argument that opens the forgotten files' window.
pub const LAUNCH_ARG: &str = "--forgotten";

/// How deep the walk goes.
const DEPTH: u32 = 4;
/// A file nothing has changed for this long is one that is forgotten.
const A_YEAR_MS: i64 = 365 * 24 * 60 * 60 * 1000;

struct Row {
    name: String,
    modified: i64,
    size: u64,
}

struct ForgottenView {
    root: PathBuf,
    rows: Vec<Row>,
    total: u64,
}

impl ForgottenView {
    fn new(cx: &mut Context<Self>) -> Self {
        let root = dirs::download_dir()
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_else(|| PathBuf::from("."));
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as i64);
        let mut rows = Vec::new();
        scan(&root, 0, now - A_YEAR_MS, &mut rows);
        rows.sort_by_key(|r| std::cmp::Reverse(r.size));
        let total = rows.iter().map(|r| r.size).sum();
        let _ = cx;
        Self { root, rows, total }
    }
}

fn scan(dir: &Path, depth: u32, before: i64, out: &mut Vec<Row>) {
    if depth > DEPTH {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let Ok(meta) = entry.metadata() else { continue };
        if meta.is_dir() {
            scan(&entry.path(), depth + 1, before, out);
            continue;
        }
        let modified = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_millis() as i64);
        if modified != 0 && modified < before {
            out.push(Row { name: entry.file_name().to_string_lossy().into_owned(), modified, size: meta.len() });
        }
    }
}

impl Render for ForgottenView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::for_window(window);
        let mut list = v_flex().gap_1();
        for row in &self.rows {
            let days = (chrono::Local::now().timestamp_millis() - row.modified).max(0) / 86_400_000;
            list = list.child(
                h_flex()
                    .gap_3()
                    .px_2()
                    .py_1()
                    .rounded(theme::radius_sm())
                    .bg(p.card_bg)
                    .child(Icon::new(L::File).size(px(14.)).text_color(p.accent))
                    .child(div().flex_1().truncate().text_sm().text_color(p.text).child(row.name.clone()))
                    .child(div().text_xs().text_color(p.text_secondary).child(format::size(row.size)))
                    .child(div().text_xs().text_color(p.text_secondary).child(format!("{days}"))),
            );
        }
        if self.rows.is_empty() {
            list = list.child(div().pt_4().text_sm().text_color(p.text_secondary).child("مفيش ملفات قديمة سنة كاملة في الفولدر ده."));
        }
        let _ = cx;
        v_flex()
            .size_full()
            .bg(p.content_bg)
            .p_5()
            .gap_2()
            .child(div().text_lg().font_weight(FontWeight::BOLD).text_color(p.accent).child("الملفات اللي بتنسى"))
            .child(
                div()
                    .text_xs()
                    .text_color(p.text_secondary)
                    .child(format!("{} ملف · {} · {}", self.rows.len(), format::size(self.total), self.root.display())),
            )
            .child(list)
    }
}

/// Opens the forgotten files in their own window (a second ask brings the open one forward).
pub fn open_window(cx: &mut App) {
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::centered(None, size(px(760.), px(620.)), cx)),
        window_min_size: Some(size(px(520.), px(360.))),
        window_background: crate::theme::cleartype_material(WindowBackgroundAppearance::MicaBackdrop),
        ..gpui_kit::component::TitleBar::window_options()
    };
    let opened = cx.open_window(options, |window, cx| {
        window.set_window_title("الملفات اللي بتنسى");
        // shown in front of the main window it starts beside (a start with the argument is a request to see it)
        window.activate_window();
        cx.new(ForgottenView::new)
    });
    // (the window layer hands back a task: a window it could not make is logged, not swallowed)
    cx.spawn(async move |cx| {
        if let Err(e) = opened.await {
            cx.update(|_| eprintln!("forgotten window: {e:#}"));
        }
    })
    .detach();
}
