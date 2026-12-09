use std::{
    iter::{Enumerate, Peekable},
    str::Chars,
};

#[derive(Debug, PartialEq, PartialOrd)]
pub enum Token<'a> {
    RawValue(&'a str, usize),
    DoubleQuotedValue(&'a str, usize),
    SectionIdentifier(&'a str, usize),
    Equals(usize),
}

pub struct Tokenizer<'a> {
    input: &'a str,
    line: usize,
    chars: Peekable<Enumerate<Chars<'a>>>,
}

impl<'a> Tokenizer<'a> {
    pub fn new(input: &'a str) -> Self {
        Self {
            input: input,
            line: 1,
            chars: input.chars().enumerate().peekable(),
        }
    }
    fn consume(&mut self) {
        while let Some(_) = self.chars.next() {}
    }
}

pub(crate) fn is_valid_identifier(name: &str) -> bool {
    if name.len() < 1 {
        return false;
    }
    name.chars()
        .all(|ch| ch.is_alphanumeric() || ch == '_' || ch == '-')
}
impl<'a> Iterator for Tokenizer<'a> {
    type Item = Result<Token<'a>, &'static str>;

    fn next(&mut self) -> Option<Self::Item> {
        while let Some((_, ch)) = self.chars.peek() {
            if !ch.is_whitespace() {
                break;
            }
            if ch == &'\r' || ch == &'\n' {
                self.line += 1;
            }
            self.chars.next();
        }

        if let None = self.chars.peek() {
            return None;
        }

        let (start_index, curr_char) = self.chars.next().unwrap();

        match curr_char {
            '[' => {
                let mut end_index: Option<usize> = None;
                while let Some((index, ch)) = self.chars.next() {
                    match ch {
                        ']' => {
                            end_index = Some(index);
                            break;
                        }
                        '\n' | '\r' => {
                            self.consume();
                            return Some(Err("Expected ']' but found end of line"));
                        }
                        _ => {}
                    }
                }

                let end_index = match end_index {
                    None => {
                        self.consume();
                        return Some(Err("Expected ']' but found EOF"));
                    }
                    Some(index) => index,
                };

                // self.chars.next();
                return Some(Ok(Token::SectionIdentifier(
                    &self.input[start_index + 1..end_index].trim(),
                    self.line,
                )));
            }
            '=' => {
                return Some(Ok(Token::Equals(self.line)));
            }
            '"' => {
                while let Some((index, ch)) = self.chars.next() {
                    if ch == '"' {
                        return Some(Ok(Token::DoubleQuotedValue(
                            &self.input[start_index + 1..index],
                            self.line,
                        )));
                    }
                    if ch == '\n' || ch == '\r' {
                        self.consume();
                        return Some(Err("Expected '\"' but found end of line"));
                    }
                }
                return Some(Err("Expected '\"' but found EOF"));
            }
            _ => {
                let mut end_index: Option<usize> = None;
                while let Some((index, ch)) = self.chars.peek() {
                    if *ch == '=' || ch.is_whitespace() {
                        // TODO: if the value contains `=` or any whitespace, it will break this logic,
                        // so we need to support Double quoted values to escape `=` and whitespaces
                        end_index = Some(*index);
                        break;
                    }
                    _ = self.chars.next();
                }

                if let None = end_index {
                    return Some(Ok(Token::RawValue(&self.input[start_index..], self.line)));
                }
                let end_index = end_index.unwrap();
                return Some(Ok(Token::RawValue(
                    &self.input[start_index..end_index],
                    self.line,
                )));
            }
        }
    }
}
