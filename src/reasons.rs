mod en;
mod fr;

use crate::language::Language;

pub fn for_language(language: Language) -> &'static [&'static str] {
    match language {
        Language::En => en::REASONS,
        Language::Fr => fr::REASONS,
    }
}
