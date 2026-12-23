mod menubar;
use menubar::{Menu, MenuBar};

use gpui_kit::{
    App, AppContext, Context, Entity, InteractiveElement, IntoElement, KeyBinding, ParentElement,
    Render, Styled, TaskExt, Window, WindowBounds, WindowOptions, actions, application, assets,
    div, open_window, px, size,
};

use gpui_component::{
    Theme, ThemeRegistry, init,
    input::{Editor, EditorState},
};

actions!(editor, [IncrementFontSize, DecrementFontSize]);

struct AppState {
    editor_state: Entity<EditorState>,
    filename: Option<String>,
    font_size: f32,
}

impl AppState {
    fn new(cx: &mut App, window: &mut Window) -> Self {
        Self {
            editor_state: cx.new(|cx| EditorState::new(window, cx).language("rust")),
            filename: None,
            font_size: 12.,
        }
    }

    fn update_font_size(&self, cx: &mut Context<Self>) {
        Theme::update(cx, |theme| theme.font_size = px(self.font_size));
    }

    fn on_increment_font_size(
        &mut self,
        _: &IncrementFontSize,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.font_size += 2.;
        self.update_font_size(cx);
        cx.notify();
    }

    fn on_decrement_font_size(
        &mut self,
        _: &DecrementFontSize,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.font_size -= 2.;
        self.update_font_size(cx);
        cx.notify();
    }
}

impl Render for AppState {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_4()
            .size_full()
            .justify_center()
            .items_center()
            .child(format!(
                "Current file : {}",
                if self.filename.is_none() {
                    "unsaved".to_string()
                } else {
                    self.filename.clone().unwrap()
                }
            ))
            .child(
                Editor::new(&self.editor_state)
                    .h_full()
                    .text_size(px(self.font_size)),
            )
            .on_action(cx.listener(Self::on_increment_font_size))
            .on_action(cx.listener(Self::on_decrement_font_size))
    }
}

fn init_theme(cx: &mut App) {
    Theme::update(cx, |theme| {
        theme.font_family = "Inter".into();
        theme.mono_font_family = "JetBrains Mono".into();
    });

    let dark_theme = ThemeRegistry::global(cx).default_dark_theme().clone();
    Theme::global_mut(cx).apply_config(&dark_theme);
    cx.refresh_windows();
}

fn main() {
    application().with_assets(assets::Assets).run(|cx| {
        init(cx);

        init_theme(cx);

        cx.bind_keys([
            KeyBinding::new("ctrl-+", IncrementFontSize, None),
            KeyBinding::new("ctrl-=", IncrementFontSize, None),
            KeyBinding::new("ctrl--", DecrementFontSize, None),
        ]);

        let bounds = WindowBounds::centered(None, size(px(900.), px(600.)), cx);
        open_window(
            WindowOptions {
                window_bounds: Some(bounds),
                ..Default::default()
            },
            cx,
            |window, cx| cx.new(|cx| AppState::new(cx, window)),
        )
        .detach_and_log_err(cx);
    });
}
