use strum::IntoEnumIterator;
use strum_macros::EnumIter;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, EnumIter)]
pub enum SupportedLanguage {
    #[default]
    Polish,
    English,
    German,
    Spanish,
    Finnish,
}

use SupportedLanguage::*;
impl SupportedLanguage {
    pub fn name(&self) -> &str {
        match self {
            English => "English",
            German => "German",
            Polish => "Polish",
            Spanish => "Spanish",
            Finnish => "Finnish",
        }
    }
    pub fn code(&self) -> &str {
        match self {
            English => "en",
            German => "de",
            Polish => "pl",
            Spanish => "es",
            Finnish => "fi",
        }
    }
    pub fn from_index(idx: usize) -> Option<Self> {
        Self::iter().nth(idx)
    }

    pub fn to_index(self) -> usize {
        Self::iter().position(|lang| lang == self).unwrap()
    }
}
