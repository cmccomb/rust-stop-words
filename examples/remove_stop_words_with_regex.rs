// This example demonstrates removing stop words using regular expressions.
#[cfg(any(feature = "nltk", feature = "iso"))]
fn main() {
    use std::collections::HashSet;

    let document = std::fs::read_to_string("examples/foreword.txt").expect("Cannot read file");
    println!("Original text:\n{}", document);

    let english_stop_words: HashSet<_> = stop_words::lookup(stop_words::Language::English)
        .expect("English data is enabled by the ISO or NLTK feature")
        .iter()
        .copied()
        .collect();

    // Treat punctuation as a separator while keeping apostrophes inside words.
    let normalized = document.to_ascii_lowercase().replace('’', "'");
    let token_pattern = human_regex::nonescaped_text(r"\w+(?:'\w+)*").to_regex();
    let clean_text = token_pattern
        .find_iter(&normalized)
        .map(|token| token.as_str())
        .filter(|word| !english_stop_words.contains(word))
        .collect::<Vec<_>>()
        .join(" ");
    println!("\nClean text:\n{}", clean_text);
}

#[cfg(not(any(feature = "nltk", feature = "iso")))]
fn main() {}
