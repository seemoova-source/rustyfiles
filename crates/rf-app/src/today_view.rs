//! «شريط زمن النهاردة»: what changed in a folder today, hour by hour, newest first.
//!
//! Opened from the start argument [`LAUNCH_ARG`] (`Dar.exe --today`). It reads the Downloads folder
//! (or the folder it was started in) four levels deep and keeps the files whose date is today, grouped
//! by the hour they were written, so a day's work reads as a timeline instead of a list.

use std::path::{Path, PathBuf};

use chrono::Timelike;
use gpui_kit::assets::IconName as L;
use gpui_kit::component::{Icon, h_flex, v_flex};
use gpui_kit::*;
use rf_core::format;

use crate::theme::{self, Palette};

/// The start argument that opens the timeline's window.
pub const LAUNCH_ARG: &str = "--today";

/// How deep the walk goes (a folder of folders of folders: a day's work, not the whole disk).
const DEPTH: u32 = 4;

#[derive(Clone)]
struct Row {
    name: String,
    modified: i64,
    size: u64,
}

struct TodayView {
    root: PathBuf,
    rows: Vec<Row>,
}

impl TodayView {
    fn new(cx: &mut Context<Self>) -> Self {
        let root = dirs::download_dir()
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_else(|| PathBuf::from("."));
        let mut rows = Vec::new();
        scan(&root, 0, &mut rows);
        rows.sort_by_key(|r| std::cmp::Reverse(r.modified));
        let view = Self { root, rows };
        let _ = cx;
        view
    }
}

/// The first millisecond of today, local time.
fn start_of_today_ms() -> i64 {
    let now = chrono::Local::now();
    now.date_naive()
        .and_hms_opt(0, 0, 0)
        .and_then(|midnight| midnight.and_local_timezone(chrono::Local).single())
        .map_or(0, |d| d.timestamp_millis())
}

fn scan(dir: &Path, depth: u32, out: &mut Vec<Row>) {
    if depth > DEPTH {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let today = start_of_today_ms();
    for entry in entries.flatten() {
        let Ok(meta) = entry.metadata() else { continue };
        if meta.is_dir() {
            scan(&entry.path(), depth + 1, out);
            continue;
        }
        let modified = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_millis() as i64);
        if modified >= today {
            out.push(Row { name: entry.file_name().to_string_lossy().into_owned(), modified, size: meta.len() });
        }
    }
}

fn hour_of(ms: i64) -> u32 {
    chrono::DateTime::from_timestamp_millis(ms).map_or(0, |d| d.with_timezone(&chrono::Local).hour())
}

impl Render for TodayView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::for_window(window);
        let mut list = v_flex().gap_1();
        let mut last = u32::MAX;
        for row in &self.rows {
            let hour = hour_of(row.modified);
            if hour != last {
                last = hour;
                list = list.child(
                    div().pt_3().pb_1().text_xs().text_color(p.accent).child(format!("{hour:02}:00")),
                );
            }
            list = list.child(
                h_flex()
                    .gap_3()
                    .px_2()
                    .py_1()
                    .rounded(theme::radius_sm())
                    .bg(p.card_bg)
                    .child(Icon::new(L::File).size(px(14.)).text_color(p.accent))
                    .child(div().flex_1().truncate().text_sm().text_color(p.text).child(row.name.clone()))
                    .child(div().text_xs().text_color(p.text_secondary).child(format::datetime(row.modified)))
                    .child(div().text_xs().text_color(p.text_secondary).child(format::size(row.size))),
            );
        }
        if self.rows.is_empty() {
            list = list.child(div().pt_4().text_sm().text_color(p.text_secondary).child("مفيش ملفات اتغيّرت النهاردة في الفولدر ده."));
        }
        let _ = cx;
        v_flex()
            .size_full()
            .bg(p.content_bg)
            .p_5()
            .gap_2()
            .child(div().text_lg().font_weight(FontWeight::BOLD).text_color(p.accent).child("شريط زمن النهاردة"))
            .child(div().text_xs().text_color(p.text_secondary).child(self.root.display().to_string()))
            .child(list)
    }
}

/// Opens the timeline in its own window (a second ask brings the open one forward).
pub fn open_window(cx: &mut App) {
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::centered(None, size(px(760.), px(620.)), cx)),
        window_min_size: Some(size(px(520.), px(360.))),
        window_background: crate::theme::cleartype_material(WindowBackgroundAppearance::MicaBackdrop),
        ..gpui_kit::component::TitleBar::window_options()
    };
    let opened = cx.open_window(options, |window, cx| {
        window.set_window_title("شريط زمن النهاردة");
        // shown in front of the main window it starts beside (a start with the argument is a request to see it)
        window.activate_window();
        cx.new(TodayView::new)
    });
    // (the window layer hands back a task: a window it could not make is logged, not swallowed)
    cx.spawn(async move |cx| {
        if let Err(e) = opened.await {
            cx.update(|_| eprintln!("today window: {e:#}"));
        }
    })
    .detach();
}
