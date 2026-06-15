#!/usr/bin/env -S cargo +nightly -Zscript
---
[dependencies]
emojis = "0.6"
anyhow = "1"
---

//! SKK emoji dictionary generator.
//!
//! Usage:
//!   ./skk-emoji-gen.rs > SKK-JISYO.emoji.utf8
//!
//! Keys are derived from Unicode CLDR names (e.g. "grinning face" → `grinning_face`).

use std::io::{self, BufWriter, Write};

use anyhow::Result;

fn main() -> Result<()> {
    let stdout = io::stdout();
    let mut out = BufWriter::new(stdout.lock());

    writeln!(out, ";; -*- coding: utf-8 -*-")?;
    writeln!(out, ";; Emoji dictionary for SKK")?;
    writeln!(out, ";; Generated from Unicode CLDR data via emojis crate")?;
    writeln!(out, ";; okuri-ari entries.")?;
    writeln!(out, ";; okuri-nasi entries.")?;

    let mut entries: Vec<(String, &str)> = emojis::iter()
        .map(|e| (to_skk_key(e.name()), e.as_str()))
        .collect();

    entries.sort_unstable_by(|a, b| a.0.cmp(&b.0));

    for (key, emoji) in &entries {
        writeln!(out, "{key} /{emoji}/")?;
    }

    Ok(())
}

fn to_skk_key(name: &str) -> String {
    name.to_lowercase().replace([' ', '-'], "_")
}
