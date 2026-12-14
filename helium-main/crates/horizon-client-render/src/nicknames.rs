//! Local display aliases for known player profiles. Packet data and score holder keys stay intact.
use crate::text::Text;
use std::collections::BTreeMap;

#[derive(Default, PartialEq, Eq)]
pub struct Nicknames(BTreeMap<String, String>);

impl Nicknames {
    pub fn insert(&mut self, name: &str, alias: String) {
        if !name.is_empty() {
            self.0.insert(name.to_ascii_lowercase(), alias);
        }
    }

    pub fn alias(&self, name: &str) -> Option<&str> {
        if self.0.is_empty() {
            return None;
        }
        self.0.get(&name.to_ascii_lowercase()).map(String::as_str)
    }

    /// Replace whole Minecraft account names, including words split across styled spans.
    pub fn display(&self, text: Text) -> Text {
        if self.0.is_empty() {
            return text;
        }
        let plain = text.plain();
        let mut output = Text::empty();
        let mut start = 0;
        let mut chars = 0;
        let mut previous = 0;
        let mut parts = plain.char_indices().peekable();
        while let Some((byte, ch)) = parts.next() {
            let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
            if !word(ch) {
                chars += 1;
                continue;
            }
            let first = chars;
            chars += 1;
            while parts.next_if(|(_, ch)| word(*ch)).is_some() {
                chars += 1;
            }
            let end = parts.peek().map_or(plain.len(), |(i, _)| *i);
            if let Some(alias) = self.alias(&plain[byte..end]) {
                output.push(text.slice(previous, first));
                let first_letter = text.slice(first, first + 1);
                if let Some(span) = first_letter.spans.first() {
                    let mut span = span.with_text(alias);
                    span.style.click = None;
                    span.style.hover = None;
                    span.style.hover_entity = None;
                    span.style.hover_item = None;
                    span.style.insertion = None;
                    output.push(Text::from_spans(vec![span]));
                }
                previous = chars;
                start = end;
            }
        }
        if start == 0 {
            return text;
        }
        output.push(text.slice(previous, chars));
        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn helium_nicknames_respect_word_boundaries_and_styles() {
        let mut names = Nicknames::default();
        names.insert("Ace", "You".into());
        let input = Text::literal("猫 <")
            .append(Text::colored("A", 0x123456))
            .append(Text::literal("ce> Ace_Two aCe!"));
        let shown = names.display(input.clone());
        assert_eq!(shown.plain(), "猫 <You> Ace_Two You!");
        assert_eq!(input.plain(), "猫 <Ace> Ace_Two aCe!");
        assert!(
            shown
                .spans
                .iter()
                .any(|span| span.text == "You" && span.style.color == Some(0x123456))
        );
    }
}
