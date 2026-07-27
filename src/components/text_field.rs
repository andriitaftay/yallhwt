use dioxus::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq)]
enum WordClass {
    Noun,
    Verb,
    Adjective,
    Unknown,
}

impl WordClass {
    fn to_tailwind_class(self) -> &'static str {
        match self {
            WordClass::Noun => "bg-blue-100 text-blue-800 rounded px-0.5 font-medium cursor-help",
            WordClass::Verb => "bg-green-100 text-green-800 rounded px-0.5 font-medium cursor-help",
            WordClass::Adjective => {
                "bg-amber-100 text-amber-800 rounded px-0.5 font-medium cursor-help"
            }
            WordClass::Unknown => "text-slate-700",
        }
    }
}

fn analyze_text(text: &str) -> Vec<(String, WordClass)> {
    text.split_inclusive(|c: char| c.is_whitespace())
        .map(|word| {
            let clean = word.trim().to_lowercase();
            let clean_trimmed = clean.trim_matches(|c: char| c.is_ascii_punctuation());
            let class = match clean_trimmed {
                "cat" | "dog" | "field" | "rust" => WordClass::Noun,
                "runs" | "writes" | "compiled" | "is" => WordClass::Verb,
                "fast" | "beautiful" | "smart" => WordClass::Adjective,
                _ => WordClass::Unknown,
            };
            (word.to_string(), class)
        })
        .collect()
}

fn get_definition(word: &str) -> &'static str {
    match word.trim().to_lowercase().trim_matches(|c: char| c.is_ascii_punctuation()) {
        "cat" => "A small domesticated carnivorous mammal with soft fur.",
        "rust" => "A multi-paradigm, general-purpose programming language designed for performance and safety.",
        "runs" => "Moves at a speed faster than a walk.",
        "fast" => "Moving or capable of moving at high speed.",
        _ => "Definition not found.",
    }
}

#[component]
pub fn HighlightedEditor() -> Element {
    let mut raw_text = use_signal(|| "Rust is fast. The cat writes code.".to_string());
    let mut tooltip_text = use_signal(|| "".to_string());
    let mut tooltip_pos = use_signal(|| (0.0, 0.0));
    let mut show_tooltip = use_signal(|| false);

    // Track the scroll position of the textarea to update the background div
    let mut scroll_top = use_signal(|| 0);

    let analyzed_tokens = analyze_text(&raw_text());

    // CRITICAL: Every structural, box-model, and typography rule must match perfectly.
    // We force `m-0`, `box-border`, and explicit pixel borders to prevent layout drift.
    let shared_styles = "font-mono text-base leading-relaxed tracking-normal p-4 m-0 box-border border border-solid border-transparent w-full h-64 resize-none whitespace-pre-wrap break-words overflow-y-scroll bg-clip-padding";

    rsx! {
        div { class: "relative w-full max-w-2xl mx-auto p-4",
            h2 { class: "text-xl font-bold mb-2 text-slate-800", "Grammar Highlight Editor" }

            div { class: "relative w-full rounded-xl bg-white shadow-md border border-slate-200 overflow-hidden",

                // 1. BACKDROP HIGHLIGHT LAYER
                div {
                    class: "{shared_styles} absolute inset-0 text-slate-800 select-none pointer-events-auto",
                    aria_hidden: "true",
                    // Use a dynamic style property to force-sync the scroll offset matching the textarea
                    style: "transform: translateY(-{scroll_top()}px);",

                    for (word, class) in analyzed_tokens.into_iter() {
                        if class != WordClass::Unknown {
                            span {
                                class: "{class.to_tailwind_class()}",
                                onmouseenter: move |evt| {
                                    let def = get_definition(&word);
                                    tooltip_text.set(def.to_string());
                                    let coords = evt.data().client_coordinates();
                                    tooltip_pos.set((coords.x, coords.y - 45.0));
                                    show_tooltip.set(true);
                                },
                                onmouseleave: move |_| show_tooltip.set(false),
                                "{word}"
                            }
                        } else {
                            span { "{word}" }
                        }
                    }
                }

                // 2. INTERACTIVE TEXTAREA LAYER
                textarea {
                    class: "{shared_styles} relative bg-transparent text-transparent caret-slate-800 focus:outline-none z-10",
                    value: "{raw_text}",
                    placeholder: "Type here...",
                    oninput: move |evt| raw_text.set(evt.value()),

                    // Fix: Safely read the native scroll_top context directly from ScrollData
                    onscroll: move |evt| {
                        let current_scroll = evt.data().scroll_top() as i32;
                        scroll_top.set(current_scroll);
                    }
                }
            }

            // 3. DEFINITION POPUP
            if show_tooltip() {
                div {
                    class: "fixed z-50 pointer-events-none bg-slate-900 text-white text-xs rounded-lg px-3 py-2 max-w-xs shadow-xl border border-slate-700 transition-opacity duration-150",
                    style: "left: {tooltip_pos().0}px; top: {tooltip_pos().1}px; transform: translate(-50%, -100%);",
                    "{tooltip_text}",
                    div { class: "absolute bottom-0 left-1/2 -translate-x-1/2 translate-y-full w-0 h-0 border-x-4 border-x-transparent border-t-4 border-t-slate-900" }
                }
            }
        }
    }
}
