mod error;

use iced::widget::Space;
use iced::{Element, Theme};

pub use error::{Error, Result};

pub fn run() -> Result<()> {
    iced::application(|| (), |_: &mut (), _: ()| {}, view)
        .title("Sakuga UI")
        .theme(|_: &()| Theme::Dark)
        .run()
        .map_err(Error::from)
}

fn view(_: &()) -> Element<'_, ()> {
    Space::new().into()
}
