use i18n_embed::{
    DesktopLanguageRequester,
    fluent::{FluentLanguageLoader, fluent_language_loader},
};
use rust_embed::RustEmbed;
use std::sync::LazyLock;

#[derive(RustEmbed)]
#[folder = "i18n/"]
struct Localizations;

pub static LANGUAGE_LOADER: LazyLock<FluentLanguageLoader> = LazyLock::new(|| {
    let loader = fluent_language_loader!();
    i18n_embed::select(
        &loader,
        &Localizations,
        &DesktopLanguageRequester::requested_languages(),
    )
    .expect("failed to initialize i18n");
    loader
});

pub fn init_i18n() {
    LazyLock::force(&LANGUAGE_LOADER);
}

#[macro_export]
macro_rules! fl {
    ($($args:tt)+) => {
        ::i18n_embed_fl::fl!($crate::i18n::LANGUAGE_LOADER, $($args)+)
    };
}
