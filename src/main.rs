use editor::Editor;
use iced::Theme;

mod editor;
mod messages;

fn main() -> iced::Result {
    iced::application("Cool editor", Editor::update, Editor::view)
        .theme(theme)
        .run()
}

fn theme(state: &Editor) -> Theme {
    match state.theme.clone() {
        Some(t) => t,
        None => Theme::TokyoNightStorm,
    }
}
