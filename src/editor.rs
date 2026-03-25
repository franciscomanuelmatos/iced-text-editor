use std::{path::PathBuf, sync::Arc};

use iced::{
    Element, Task, Theme, highlighter,
    widget::{button, column, container, horizontal_space, pick_list, row, text, text_editor},
};

use tokio::fs;

use crate::messages::*;

pub struct Editor {
    pub path: Option<PathBuf>,
    pub theme: Option<Theme>,
    pub content: text_editor::Content,
    pub error: Option<Error>,
}

impl Default for Editor {
    fn default() -> Self {
        Self {
            path: None,
            theme: Some(Theme::TokyoNightStorm),
            content: text_editor::Content::default(),
            error: None,
        }
    }
}

impl Editor {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::ThemeChange(theme) => {
                self.theme = Some(theme);
                Task::none()
            }
            Message::FileOpen(open_message) => match open_message {
                OpenMessage::OpenFile => Task::perform(pick_file(), send_opened_message),
                OpenMessage::FileOpened((content, path)) => {
                    self.content = text_editor::Content::with_text(content.as_str());
                    self.path = Some(path);
                    Task::none()
                }
                OpenMessage::OpenFileError(error) => {
                    self.error = Some(error);
                    Task::none()
                }
            },
            Message::Edit(action) => {
                self.content.perform(action);
                Task::none()
            }
            Message::SaveFile(save_message) => match save_message {
                SaveMessage::SaveFile => Task::perform(
                    save_file_dialog(self.path.clone(), self.content.text()),
                    file_saved,
                ),
                SaveMessage::FileSaved(path) => {
                    self.path = Some(path);
                    Task::none()
                }
                SaveMessage::FileSaveError(error_kind) => {
                    self.error = Some(error_kind);
                    Task::none()
                }
            },
        }
    }

    pub fn view(&self) -> Element<Message> {
        let position = {
            let (row, col) = self.content.cursor_position();
            text(format!("{}:{}", row + 1, col + 1))
        };

        let status_bar = row![horizontal_space(), position];

        container(
            column![
                row![
                    button("Open").on_press(Message::FileOpen(OpenMessage::OpenFile)),
                    button("Save").on_press(Message::SaveFile(SaveMessage::SaveFile)),
                    horizontal_space(),
                    pick_list(
                        vec![Theme::TokyoNightStorm, Theme::SolarizedDark],
                        self.theme.clone(),
                        Message::ThemeChange
                    ),
                ]
                .spacing(10),
                column![
                    text_editor(&self.content)
                        .on_action(Message::Edit)
                        .highlight("rust", highlighter::Theme::SolarizedDark),
                    status_bar
                ]
                .spacing(10)
            ]
            .spacing(10),
        )
        .padding(10)
        .into()
    }
}

fn send_opened_message(res: Result<(Arc<String>, PathBuf), Error>) -> Message {
    match res {
        Ok(res) => Message::FileOpen(OpenMessage::FileOpened(res)),
        Err(e) => Message::FileOpen(OpenMessage::OpenFileError(e)),
    }
}

fn file_saved(res: Result<PathBuf, Error>) -> Message {
    match res {
        Ok(path) => Message::SaveFile(SaveMessage::FileSaved(path)),
        Err(e) => Message::SaveFile(SaveMessage::FileSaveError(e)),
    }
}

async fn open_file(path: PathBuf) -> Result<(Arc<String>, PathBuf), Error> {
    let contents = fs::read_to_string(path.as_path()).await?;

    Ok((Arc::new(contents), path))
}

async fn save_file(contents: String, path: PathBuf) -> Result<PathBuf, Error> {
    fs::write(&path, contents).await?;

    Ok(path)
}

async fn pick_file() -> Result<(Arc<String>, PathBuf), Error> {
    let handle = rfd::AsyncFileDialog::new()
        .set_title("Choose a text file...")
        .pick_file()
        .await
        .ok_or(Error::DialogClosed)?;

    open_file(PathBuf::from(handle.path())).await
}

async fn save_file_dialog(path: Option<PathBuf>, contents: String) -> Result<PathBuf, Error> {
    if let Some(p) = path {
        save_file(contents, p).await
    } else {
        let handle = rfd::AsyncFileDialog::new()
            .save_file()
            .await
            .ok_or(Error::DialogClosed)?;

        save_file(contents, handle.path().to_path_buf()).await
    }
}
