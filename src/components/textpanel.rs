use crate::components::get_word_senses;
use crate::components::SupportedLanguage;
use dioxus::prelude::*;
use futures::future::join_all;
use std::collections::HashMap;
use strum::IntoEnumIterator;

fn text_to_words(s: &String) -> Vec<String> {
    let words: Vec<String> = s.split_whitespace().map(str::to_string).collect();
    words
}

async fn word_lookup(word: &String, language: SupportedLanguage) -> String {
    let senses = get_word_senses(&word, language).await;
    senses
}

#[component]
pub fn TextPanel() -> Element {
    let mut file_text = use_signal(|| String::new());
    let mut file_tuples = use_signal(|| Vec::<(String, String)>::new());
    let mut language = use_signal(|| SupportedLanguage::default());
    let mut sense = use_signal(|| String::from("Sense"));
    let mut senses_hm = use_signal(|| HashMap::<String, String>::new());

    rsx! {
        div { class: "min-h-screen bg-gray-50 flex items-center justify-center p-4 text-black font-sans",
            div { class: "w-full max-w-3xl bg-white rounded-2xl shadow-xl border border-gray-200 p-6 sm:p-8 space-y-6",

                // Header Controls (Language & File Upload)
                div { class: "grid grid-cols-1 sm:grid-cols-2 gap-4 pb-6 border-b border-gray-100",

                    // Language Selection
                    div { class: "flex flex-col gap-1.5",
                        label { class: "text-xs font-bold text-gray-500 uppercase tracking-wider",
                            "Select Language"
                        }
                        select {
                            class: "w-full bg-white border border-gray-300 text-black text-sm rounded-lg p-2.5 focus:ring-2 focus:ring-black focus:border-black outline-none transition cursor-pointer",
                            onchange: move |evt| {
                                if let Ok(idx) = evt.value().parse::<usize>() {
                                    if let Some(lang) = SupportedLanguage::from_index(idx) {
                                        language.set(lang);
                                    }
                                }
                            },
                            for (idx, lang) in SupportedLanguage::iter().enumerate() {
                                option { value: "{idx}", "{lang.name()}" }
                            }
                        }
                    }

                    // File Upload Input
                    div { class: "flex flex-col gap-1.5",
                        label { class: "text-xs font-bold text-gray-500 uppercase tracking-wider",
                            "Upload Text File"
                        }
                        input {
                            id: "fileinput",
                            r#type: "file",
                            accept: ".txt",
                            multiple: false,
                            class: "w-full text-sm text-gray-600 file:mr-3 file:py-2 file:px-4 file:rounded-lg file:border-0 file:text-xs file:font-semibold file:bg-black file:text-white hover:file:bg-gray-800 file:cursor-pointer cursor-pointer border border-gray-300 rounded-lg bg-white",
                            onchange: move |evt| {
                                spawn(async move {
                                    if let Some(file) = evt.files().first() {
                                        let content = file.read_string().await.unwrap_or("Error reading a file".to_string());
                                        file_text.set(content);
                                    }
                                });
                            }
                        }
                    }
                }

                // Interactive Text Display Area
                div { class: "min-h-[200px] text-left leading-relaxed text-black text-lg p-6 bg-white rounded-xl border border-gray-100",
                    if file_text().is_empty() {
                        div { class: "flex flex-col items-center justify-center py-12 text-gray-400 text-sm italic",
                            "Upload a .txt file above to start analyzing words."
                        }
                    }

                    for word in text_to_words(&file_text()) {
                        div {
                            class: "relative inline-block group mx-0.5 my-1",
                            onmouseenter: {
                                let word = word.clone();
                                move |_| {
                                    if !senses_hm.contains_key(&word) {
                                        let word = word.clone();
                                        let language = language();
                                        spawn(async move {
                                            let res = word_lookup(&word, language).await;
                                            senses_hm.insert(word, res);
                                        });
                                    }
                                }
                            },

                            // Interactive Word Span / Link
                            span { class: "cursor-help rounded hover:bg-gray-100 transition-colors px-1 py-0.5 border-b border-gray-300 hover:border-black",
                                a {
                                    href: format!(
                                        "https://en.wiktionary.org/wiki/{}#{}",
                                        word.chars().filter(|c| c.is_alphanumeric()).collect::<String>(),
                                        language().name()
                                    ),
                                    target: "_blank",
                                    class: "text-black no-underline",
                                    "{word}"
                                }
                            }

                            // Tooltip (White Background with Black Text)
                            div {
                                class: "absolute bottom-full left-1/2 -translate-x-1/2 mb-2 px-3 py-1.5 bg-white text-black text-xs font-medium rounded-lg shadow-xl border border-gray-200 opacity-0 group-hover:opacity-100 transition-all duration-200 whitespace-nowrap pointer-events-none z-20",
                                {
                                    senses_hm.with(|map| map.get(&word).cloned()).unwrap_or_else(|| "Loading...".to_string())
                                }
                            }
                        }
                        " "
                    }
                }
            }
        }
    }
}
