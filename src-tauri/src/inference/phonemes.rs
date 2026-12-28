//! Text to IPA phonemes through the `espeak-ng` program. It runs as a separate
//! process, so its GPL code is not linked into the app.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use crate::error::{AppError, AppResult};
use crate::inference::text::split_after;

const MARKS: [char; 7] = [',', ';', ':', '.', '!', '?', '…'];

/// Apps opened from Finder don't get the shell's PATH, so look in Homebrew too.
fn espeak_path() -> PathBuf {
    [
        "/opt/homebrew/bin/espeak-ng",
        "/opt/homebrew/opt/espeak-ng/bin/espeak-ng",
        "/usr/local/bin/espeak-ng",
    ]
    .iter()
    .map(PathBuf::from)
    .find(|p| p.exists())
    .unwrap_or_else(|| PathBuf::from("espeak-ng"))
}

/// Sounds for one stretch of text without punctuation marks.
fn run_espeak(text: &str, voice: &str, tie: bool) -> AppResult<String> {
    let mut command = Command::new(espeak_path());
    command.args(["-q", "--ipa", "--stdin", "-v", voice]);
    if tie {
        command.arg("--tie=^");
    }
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| {
            AppError::Inference(format!(
                "Could not run espeak-ng ({e}). Install it with `brew install espeak-ng`."
            ))
        })?;
    child
        .stdin
        .take()
        .expect("piped stdin")
        // Without the newline espeak-ng drops the last sounds.
        .write_all(format!("{text}\n").as_bytes())?;
    let output = child.wait_with_output()?;
    if !output.status.success() {
        return Err(AppError::Inference(format!(
            "espeak-ng failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )));
    }

    // espeak marks a switch to another language as "(fr)".
    let mut sounds = String::new();
    let mut in_flag = false;
    for c in String::from_utf8_lossy(&output.stdout).chars() {
        match c {
            '(' => in_flag = true,
            ')' => in_flag = false,
            _ if !in_flag => sounds.push(c),
            _ => {}
        }
    }
    Ok(sounds.split_whitespace().collect::<Vec<_>>().join(" "))
}

/// Phonemizes `text`, keeping punctuation. With `tie`, espeak joins the two
/// symbols of one sound (such as a diphthong) with `^`.
pub fn phonemize(text: &str, voice: &str, tie: bool) -> AppResult<String> {
    let mut clauses = Vec::new();
    for clause in split_after(text, &MARKS) {
        let words = clause.trim_end_matches(MARKS);
        let marks = &clause[words.len()..];
        let sounds = if words.is_empty() {
            String::new()
        } else {
            run_espeak(words, voice, tie)?
        };
        clauses.push(format!("{sounds}{marks}"));
    }
    Ok(clauses.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turns_words_into_sounds_not_letters() {
        assert_eq!(phonemize("Hello world", "en-us", false).unwrap(), "həlˈoʊ wˈɜːld");
    }

    #[test]
    fn keeps_punctuation() {
        assert_eq!(
            phonemize("Hello, world. Hello?", "en-us", false).unwrap(),
            "həlˈoʊ, wˈɜːld. həlˈoʊ?"
        );
    }

    #[test]
    fn does_not_break_a_decimal_number_apart() {
        assert!(phonemize("3.5", "en-us", false).unwrap().contains("pɔɪnt"));
    }

    #[test]
    fn text_starting_with_a_dash_is_not_an_option() {
        assert!(!phonemize("--help", "en-us", false).unwrap().contains("ˈɛspiːk"));
    }
}
