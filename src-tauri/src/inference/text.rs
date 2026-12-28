/// Splits after any of `marks` that is followed by white space or ends the text,
/// so that "3.5" stays whole.
pub fn split_after<'a>(text: &'a str, marks: &[char]) -> Vec<&'a str> {
    let mut pieces = Vec::new();
    let mut start = 0;
    let mut chars = text.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        let followed_by_space = chars.peek().map_or(true, |(_, next)| next.is_whitespace());
        if marks.contains(&c) && followed_by_space {
            let end = i + c.len_utf8();
            pieces.push(text[start..end].trim());
            start = end;
        }
    }
    pieces.push(text[start..].trim());
    pieces.retain(|p| !p.is_empty());
    pieces
}

/// Splits text into sentences, breaking any longer than `max_chars` between words.
pub fn chunk_text(text: &str, max_chars: usize) -> Vec<String> {
    let mut chunks = Vec::new();
    for sentence in text.lines().flat_map(|line| split_after(line, &['.', '!', '?', '…'])) {
        let mut current = String::new();
        for word in sentence.split_whitespace() {
            if !current.is_empty() && current.len() + 1 + word.len() > max_chars {
                chunks.push(std::mem::take(&mut current));
            }
            if !current.is_empty() {
                current.push(' ');
            }
            current.push_str(word);
        }
        chunks.push(current);
    }
    chunks
}

/// Like `chunk_text`, but cuts a long first sentence at its first clause, so that
/// the first audio is ready sooner.
pub fn speech_chunks(text: &str, max_chars: usize) -> Vec<String> {
    const LONG: usize = 60;
    const MIN_PIECE: usize = 20;

    let mut chunks = chunk_text(text, max_chars);
    if chunks.first().is_some_and(|c| c.len() > LONG) {
        let first = &chunks[0];
        let cut = split_after(first, &[',', ';', ':'])
            .iter()
            // Each piece borrows from `first`, so its end is where to cut.
            .map(|piece| piece.as_ptr() as usize - first.as_ptr() as usize + piece.len())
            .find(|&end| end >= MIN_PIECE && first.len() - end >= MIN_PIECE);
        if let Some(end) = cut {
            let rest = chunks[0].split_off(end);
            chunks.insert(1, rest.trim().to_string());
        }
    }
    chunks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_at_sentence_ends() {
        assert_eq!(
            chunk_text("One two. Three four! Five?\nSix 3.5 seven", 12),
            vec!["One two.", "Three four!", "Five?", "Six 3.5", "seven"]
        );
    }

    #[test]
    fn keeps_every_word_of_long_text_within_the_limit() {
        let text = "alpha beta gamma delta, ".repeat(50);
        let chunks = chunk_text(&text, 80);
        assert!(chunks.iter().all(|c| c.len() <= 80));
        assert_eq!(chunks.join(" "), text.trim());
    }

    #[test]
    fn cuts_a_long_first_sentence_at_a_clause() {
        let long = "When the sun finally came up over the hills, everyone went outside to look.";
        assert_eq!(
            speech_chunks(&format!("{long} {long}"), 250),
            vec![
                "When the sun finally came up over the hills,",
                "everyone went outside to look.",
                long
            ]
        );
        // Too short on either side of the comma to be worth cutting.
        assert_eq!(speech_chunks("Well, yes.", 250), vec!["Well, yes."]);
        assert!(speech_chunks("", 250).is_empty());
    }

    #[test]
    fn blank_text_gives_no_chunks() {
        assert!(chunk_text(" \n ", 80).is_empty());
    }
}
