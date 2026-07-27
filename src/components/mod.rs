//! The components module contains all shared components for our app. Components are the building blocks of dioxus apps.
//! They can be used to defined common UI elements like buttons, forms, and modals. In this template, we define a Hero
//! component  to be used in our app.

mod text_field;
pub use text_field::HighlightedEditor;

mod textpanel;
pub use textpanel::TextPanel;

mod requests;
pub use requests::get_word_senses;
//mod cont_edit;
//pub use cont_edit::ContEdit;

mod languages;
pub use languages::SupportedLanguage;
