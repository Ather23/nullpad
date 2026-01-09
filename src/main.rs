use gpui::{
    App, Application, Bounds, Context, Entity, Window, WindowBounds, WindowOptions, div,
    prelude::*, px, rgb, size,
};
use gpui_component::{
    Root,
    input::{Input, InputState},
    v_flex,
};

struct InputArea {
    state: Entity<InputState>,
}

impl InputArea {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let state = cx.new(|cx| {
            InputState::new(window, cx)
                .auto_grow(3, 8)
                .multi_line(true)
                .placeholder("Write your comment...")
        });

        Self { state }
    }
}

impl Render for InputArea {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = self.state.read(cx).value();
        div().bg(rgb(0x222222)).size_full().child(
            v_flex()
                .gap_2()
                .size_full()
                .child(Input::new(&self.state).size_full()),
        )
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        gpui_component::init(cx);

        let bounds = Bounds::centered(None, size(px(500.), px(500.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |window, cx| {
                let input_area = cx.new(|cx| InputArea::new(window, cx));
                cx.new(|cx| Root::new(input_area, window, cx))
            },
        )
        .unwrap();
    });
}
