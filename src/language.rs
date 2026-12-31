use clap::ValueEnum;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, ValueEnum)]
pub enum Language {
    #[default]
    En,
    Fr,
}

impl Language {
    pub fn from_locales(locales: impl IntoIterator<Item = impl AsRef<str>>) -> Self {
        locales
            .into_iter()
            .find_map(|locale| {
                let language = locale.as_ref().split('-').next()?;
                Self::from_str(language, true).ok()
            })
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::Language;

    #[test]
    fn picks_the_first_supported_language_regardless_of_region() {
        assert_eq!(
            Language::from_locales(["de-DE", "fr-CA", "en-US"]),
            Language::Fr
        );
        assert_eq!(Language::from_locales(["en-GB", "fr-FR"]), Language::En);
    }

    #[test]
    fn falls_back_to_english_without_a_match() {
        assert_eq!(Language::from_locales(["de-DE"]), Language::En);
        assert_eq!(Language::from_locales([] as [&str; 0]), Language::En);
    }
}
