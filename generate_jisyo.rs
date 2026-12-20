#!/usr/bin/env -S cargo +nightly -Zscript
---
[dependencies]
emojis = "0.6"
anyhow = "1"
clap = { version = "4", features = ["derive"] }
ureq = "2"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
---

//! SKK emoji dictionary generator.
//!
//! Usage:
//!   ./generate_jisyo.rs                      # English only
//!   ./generate_jisyo.rs --lang ja            # + Japanese
//!   ./generate_jisyo.rs --lang ja --lang ko  # + Japanese + Korean

use std::collections::BTreeMap;
use std::io::{self, BufWriter, Write};

use anyhow::{Context, Result};
use clap::Parser;
use emojis::{Emoji, SkinTone};
use serde::Deserialize;

#[derive(Parser)]
#[command(about = "Generate SKK emoji dictionary from Unicode CLDR data")]
struct Args {
    /// Additional language codes for CLDR annotations (e.g., --lang ja --lang ko)
    #[arg(long, value_name = "LANG")]
    lang: Vec<String>,
}

#[derive(Deserialize)]
struct CldrRoot {
    annotations: CldrWrapper,
}

#[derive(Deserialize)]
struct CldrWrapper {
    annotations: BTreeMap<String, EmojiAnnotation>,
}

#[derive(Deserialize)]
struct EmojiAnnotation {
    #[serde(default)]
    default: Vec<String>,
}

fn main() -> Result<()> {
    let args = Args::parse();

    // key → ordered unique emoji list
    let mut dict: BTreeMap<String, Vec<String>> = BTreeMap::new();

    // English canonical names from emojis crate (offline base, e.g. keycap:_3)
    for emoji in emojis::iter() {
        let key = to_skk_key(emoji.name());
        push_unique(dict.entry(key).or_default(), with_dark_skin(emoji).as_str());
    }

    // CLDR keyword entries: English is always included so word-spelled keys
    // (e.g. "three") work; user-requested languages are appended.
    for lang in &languages_to_fetch(&args.lang) {
        // The implicit English fetch is best-effort: a network/parse failure
        // degrades to canonical names only instead of aborting the whole run.
        // Explicitly requested languages still fail hard.
        let annotations = match fetch_cldr_annotations(lang) {
            Ok(annotations) => annotations,
            Err(err) if lang == "en" => {
                eprintln!("warning: skipping English CLDR keywords: {err:#}");
                continue;
            }
            Err(err) => return Err(err),
        };
        for (emoji_char, annotation) in &annotations {
            for keyword in &annotation.default {
                let converted = katakana_to_hiragana(keyword);
                if !is_inputtable_as_skk_key(&converted) {
                    continue;
                }
                // CLDR annotations also cover non-emoji symbols (e.g.
                // "oblique" → "/", "semicolon" → ";"). Those are not emoji and
                // some are SKK delimiters that corrupt the dictionary, so skip
                // anything the crate does not recognize as an emoji.
                let Some(emoji) = emojis::get(emoji_char) else {
                    continue;
                };
                // CLDR uses minimally-qualified code points (e.g. keycap "3"
                // lacks U+FE0F and renders as a bare digit); the crate gives
                // the fully-qualified form that displays correctly.
                let key = to_skk_key(&converted);
                push_unique(dict.entry(key).or_default(), with_dark_skin(emoji).as_str());
            }
        }
    }

    let stdout = io::stdout();
    let mut out = BufWriter::new(stdout.lock());

    writeln!(out, ";; -*- coding: utf-8 -*-")?;
    writeln!(out, ";; Emoji dictionary for SKK")?;
    writeln!(out, ";; Generated from Unicode CLDR data via emojis crate")?;
    writeln!(out, ";; okuri-ari entries.")?;
    writeln!(out, ";; okuri-nasi entries.")?;

    for (key, emojis) in &dict {
        writeln!(out, "{key} /{}/", emojis.join("/"))?;
    }

    Ok(())
}

/// English first (always), then user-requested languages, de-duplicated so
/// `--lang en` does not trigger a second fetch.
fn languages_to_fetch(requested: &[String]) -> Vec<String> {
    let mut langs = vec!["en".to_string()];
    for lang in requested {
        if !langs.contains(lang) {
            langs.push(lang.clone());
        }
    }
    langs
}

fn fetch_cldr_annotations(lang: &str) -> Result<BTreeMap<String, EmojiAnnotation>> {
    let url = format!(
        "https://raw.githubusercontent.com/unicode-org/cldr-json/main/cldr-json/cldr-annotations-full/annotations/{lang}/annotations.json"
    );
    let body = ureq::get(&url)
        .call()
        .with_context(|| format!("failed to fetch CLDR annotations for '{lang}'"))?
        .into_string()
        .with_context(|| format!("failed to read CLDR response body for '{lang}'"))?;
    let root: CldrRoot = serde_json::from_str(&body)
        .with_context(|| format!("failed to parse CLDR annotations for '{lang}'"))?;
    Ok(root.annotations.annotations)
}

/// Skin-tone-capable emoji are emitted in the darkest tone (U+1F3FF) instead
/// of the default yellow; emoji without skin tone variants pass through.
fn with_dark_skin(emoji: &'static Emoji) -> &'static Emoji {
    emoji.with_skin_tone(SkinTone::Dark).unwrap_or(emoji)
}

fn to_skk_key(name: &str) -> String {
    name.to_lowercase().replace([' ', '-'], "_")
}

fn katakana_to_hiragana(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '\u{30A1}'..='\u{30F6}' => char::from_u32(c as u32 - 0x60).unwrap_or(c),
            _ => c,
        })
        .collect()
}

fn is_inputtable_as_skk_key(s: &str) -> bool {
    s.chars().all(|c| {
        c.is_ascii()
            || matches!(c, '\u{3041}'..='\u{3096}' | '\u{3099}'..='\u{309C}')
    })
}

fn push_unique(vec: &mut Vec<String>, value: &str) {
    if !vec.iter().any(|e| e == value) {
        vec.push(value.to_string());
    }
}
