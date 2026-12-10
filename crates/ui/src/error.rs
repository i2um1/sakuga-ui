pub type Result<T> = core::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub struct Error(Source);

#[derive(Debug, thiserror::Error)]
enum Source {
    #[error(transparent)]
    Window(#[from] iced::Error),
}

impl<E: Into<Source>> From<E> for Error {
    fn from(error: E) -> Self {
        Self(error.into())
    }
}
