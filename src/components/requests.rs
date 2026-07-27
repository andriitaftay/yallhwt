use crate::components::SupportedLanguage;
use reqwest;
use serde::{self, Deserialize, Serialize};
use web_sys::console;

#[derive(Debug, Serialize, Deserialize)]
struct DictionaryResponse {
    word: String,
    entries: Vec<Entry>,
    source: Source,
}

#[derive(Debug, Serialize, Deserialize)]
struct Entry {
    language: Language,
    #[serde(rename = "partOfSpeech")]
    part_of_speech: String,
    pronunciations: Vec<Pronunciation>,
    forms: Vec<Form>,
    senses: Vec<Sense>,
    synonyms: Vec<String>,
    antonyms: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Language {
    code: String,
    name: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct Pronunciation {
    #[serde(rename = "type")]
    pron_type: String,
    text: String,
    tags: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Form {
    word: String,
    tags: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Sense {
    definition: String,
    tags: Vec<String>,
    examples: Vec<String>,
    quotes: Vec<Quote>,
    synonyms: Vec<String>,
    antonyms: Vec<String>,
    #[serde(default)]
    subsenses: Vec<Sense>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Quote {
    text: String,
    reference: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct Source {
    url: String,
    license: License,
}

#[derive(Debug, Serialize, Deserialize)]
struct License {
    name: String,
    url: String,
}
async fn get_dictresp(
    word: &String,
    language: SupportedLanguage,
) -> Result<DictionaryResponse, Box<dyn std::error::Error>> {
    let url = format!(
        "https://freedictionaryapi.com/api/v1/entries/{}/{}",
        language.code(),
        word
    );

    let resp = reqwest::get(url)
        .await?
        .json::<DictionaryResponse>()
        .await?;
    Ok(resp)
}

pub async fn get_word_senses(word: &String, language: SupportedLanguage) -> String {
    let cleaned_word = word
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect::<String>()
        .to_lowercase();
    let mut res = String::new();
    console::log_1(&"Started getting word senses".into());
    let mut found_entry = false;
    match get_dictresp(&cleaned_word, language).await {
        Ok(dictresp) => {
            for entry in &dictresp.entries {
                if &entry.language.code == language.code() {
                    res = res + &entry.part_of_speech.as_str() + ": ";
                    for sense in &entry.senses {
                        res = res + sense.definition.as_str() + " | ";
                    }
                    found_entry = true;
                }
                console::log_1(&entry.language.code.clone().into());
            }
            if found_entry {
                return res;
            }

            console::log_1(
                &format!(
                    "Error loading with number of entries{}",
                    &dictresp.entries.len()
                )
                .into(),
            );
            return String::from("N/A");
        }
        Err(e) => return String::from("Connection Error"),
        _ => return String::from("Unexpected Error"),
    }
}

/*

struct WordInfo{
    word: String,
    senses: Vec<String>,
    tables: Vec<WordForms>,
    details: Vec<Detail>,
}

fn get_wordinfo(
    input_word: &String,
    language: &String,
)->
 */

/*
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let language = "pl";
    let word = "kpię";
    let url = format!(
        "https://freedictionaryapi.com/api/v1/entries/{}/{}",
        language, word
    );
    let resp = reqwest::get(url)
        .await?
        .json::<DictionaryResponse>()
        .await?;

    //println!("Word: {}", resp.word);
    //println!("Language: {}", resp.entries[0].language.name);
    //println!("Part of speech: {}", resp.entries[0].part_of_speech);

    /*
    for entry in &resp.entries {
        for sense in &entry.senses {
            println!("Definition: {}", sense.definition);
            println!("Examples: {:?}", sense.examples);
        }
    }*/
    let word: &String = &resp.word;
    let definition: &String = &resp
        .entries
        .first()
        .unwrap()
        .senses
        .first()
        .unwrap()
        .definition;
    println!("word:{}, sense:{}", word, definition);
    Ok(())
}
 */
