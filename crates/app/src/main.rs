mod title;

use gpui_kit::{
    div, AppContext, Context, IntoElement, Render, TaskExt, TitlebarOptions, Window, WindowOptions,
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
            gpui_kit::open_window(window_options, cx, |_, cx| cx.new(|_| Root))
                .detach_and_log_err(cx);
        });
}
