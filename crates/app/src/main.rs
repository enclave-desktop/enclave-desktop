mod lifecycle;
mod title;

use gpui_kit::{
    div, AppContext, Context, IntoElement, Render, TitlebarOptions, Window, WindowOptions,
};

struct Root;

impl Render for Root {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

fn main() {
    let window_options = WindowOptions {
        titlebar: Some(TitlebarOptions {
            title: Some(title::APP_TITLE.into()),
            ..TitlebarOptions::default()
        }),
        ..WindowOptions::default()
    };

    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            gpui_kit::init(cx);
            // GPUI keeps running after the last window closes (macOS
            // convention); this app quits instead.
            cx.on_window_closed(|cx, _| {
                if lifecycle::should_quit_after_close(cx.windows().len()) {
                    cx.quit();
                }
            })
            .detach();
            let opened = gpui_kit::open_window(window_options, cx, |_, cx| cx.new(|_| Root));
            cx.spawn(async move |cx| {
                if let Err(error) = opened.await {
                    eprintln!("failed to open window: {error}");
                    cx.update(|cx| cx.quit());
                }
            })
            .detach();
        });
}
