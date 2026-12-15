#![forbid(unsafe_code)]

use gpui::{
    App, AppContext, Context, IntoElement, ParentElement, Render, Styled, TaskExt, TitlebarOptions,
    Window, WindowOptions, div, px, rgb,
};
use gpui_platform::application;

/// M0 GPUI feasibility shell. Editing is intentionally kept in the UI-independent core.
struct OxEditor {
    smoke_ready_file: Option<std::path::PathBuf>,
    smoke_reported: bool,
}

impl OxEditor {
    fn new(smoke_ready_file: Option<std::path::PathBuf>) -> Self {
        Self {
            smoke_ready_file,
            smoke_reported: false,
        }
    }

    fn report_first_frame(&mut self) {
        if self.smoke_reported {
            return;
        }
        if let Some(path) = &self.smoke_ready_file {
            let _ = std::fs::write(path, b"ready\n");
            self.smoke_reported = true;
        }
    }
}

impl Render for OxEditor {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        self.report_first_frame();
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0x17_17_17))
            .text_color(rgb(0xf2_f2_f2))
            .font_family("monospace")
            .child(
                div()
                    .h(px(36.0))
                    .px_4()
                    .flex()
                    .items_center()
                    .border_b_1()
                    .border_color(rgb(0x3a_3a_3a))
                    .child("OxEditor"),
            )
            .child(
                div()
                    .flex_1()
                    .p_4()
                    .child("M0 · Rust 1.100.1 + GPUI · disk-backed editor core"),
            )
            .child(
                div()
                    .h(px(24.0))
                    .px_4()
                    .flex()
                    .items_center()
                    .border_t_1()
                    .border_color(rgb(0x3a_3a_3a))
                    .text_sm()
                    .child("UTF-8  |  LF  |  Ln 1, Col 1"),
            )
    }
}

fn main() {
    let smoke_ready_file =
        std::env::var_os("OXEDITOR_SMOKE_READY_FILE").map(std::path::PathBuf::from);
    application().run(|cx: &mut App| {
        cx.open_window(
            WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some("OxEditor".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |_, cx| cx.new(|_| OxEditor::new(smoke_ready_file)),
        )
        .detach_and_log_err(cx);
    });
}
