use std::{
    io::{self, ErrorKind},
    path::PathBuf,
    sync::Arc,
};

use iced::{Theme, widget::text_editor};

#[derive(Clone, Debug)]
pub enum Message {
    ThemeChange(Theme),
    FileOpen(OpenMessage),
    SaveFile(SaveMessage),
    Edit(text_editor::Action),
}

#[derive(Clone, Debug)]
pub enum OpenMessage {
    OpenFile,
    FileOpened((Arc<String>, PathBuf)),
    OpenFileError(Error),
}

#[derive(Clone, Debug)]
pub enum SaveMessage {
    SaveFile,
    FileSaved(PathBuf),
    FileSaveError(Error),
}

#[derive(Clone, Debug)]
pub enum Error {
    DialogClosed,
    IO(ErrorKind),
}

// this implements into() as well which does the reverse
impl From<io::Error> for Error {
    fn from(value: io::Error) -> Self {
        Error::IO(value.kind())
    }
}
