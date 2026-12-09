use std::{
    collections::HashMap,
    iter::{Enumerate, Peekable},
    str::Chars,
};

use crate::parser::Token::{DoubleQuotedValue, Equals, RawValue};

const ROOT_SECTION: &'static str = "_root";
pub enum ParseError {
    Else(&'static str),
    UnknownToken(char),
}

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

fn is_valid_identifier(name: &str) -> bool {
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
            println!(
                "skipping whitespace at line: {}, is_newline: {}",
                self.line,
                (*ch == '\r' || *ch == '\n')
            );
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
                println!("matched '=' at line: {}", self.line);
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
                        println!("'=' is found: {}, index: {}", *ch == '=', index);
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
pub struct ConfParser<'a> {
    tokenizer: Peekable<Tokenizer<'a>>,
}

pub struct Row<'a> {
    name: &'a str,
    val: &'a str,
}

pub struct Section<'a> {
    name: &'a str,
    rows: HashMap<&'a str, Option<&'a str>>,
}

pub struct ParsedConfTree<'a> {
    sections: HashMap<&'a str, Section<'a>>,
}

impl<'a> ConfParser<'a> {
    pub fn new(input: &'a str) -> Self {
        Self {
            tokenizer: Tokenizer::new(input).peekable(),
        }
    }

    fn parse_row(
        &mut self,
        key_name: &'a str,
        section: &mut Section<'a>,
    ) -> Result<(), &'static str> {
        // key_name is already consumed
        if !is_valid_identifier(key_name) {
            println!("!!! key_name: {key_name}");
            return Err("invalid key name");
        }

        let token = match self.tokenizer.next() {
            None => return Err("expected '=' but got EOF"),
            Some(token) => token?,
        };

        let line = match token {
            Equals(line) => line,
            _ => return Err("Expected '=' but got something else"),
        };

        let peeked_token = match self.tokenizer.peek() {
            // got EOF
            None => {
                section.rows.insert(key_name, None);
                return Ok(());
            }
            Some(token) => match token {
                Ok(token) => token,
                Err(err) => return Err(err),
            },
        };

        let raw_value = match peeked_token {
            RawValue(value, next_line) => {
                if line != *next_line {
                    //NOTE; this is next line after the key
                    //put None value of this key and return
                    section.rows.insert(key_name, None);
                    return Ok(());
                }
                if let RawValue(val, _) = self.tokenizer.next().unwrap().unwrap() {
                    val
                } else {
                    unreachable!()
                }
            }
            Token::DoubleQuotedValue(val, next_line) => {
                if *next_line != line {
                    // DoubleQuotedValue must be in same line only
                    return Err("Double quoted Values found in wrong place");
                }

                if let DoubleQuotedValue(val, _) = self.tokenizer.next().unwrap().unwrap() {
                    val
                } else {
                    unreachable!()
                }
            }
            Token::SectionIdentifier(_, _) => {
                // next line is encountered, put None for the value and return
                section.rows.insert(key_name, None);
                return Ok(());
            }
            Equals(_) => return Err("Unexpected '=' found"),
        };

        section.rows.insert(key_name, Some(raw_value));
        Ok(())
    }

    pub fn parse(&mut self) -> Result<ParsedConfTree<'a>, &'a str> {
        let mut sections: HashMap<&'a str, Section<'a>> = HashMap::new();

        while let Some(res) = self.tokenizer.next() {
            let token = res?;

            match token {
                RawValue(key_name, _) => match sections.get_mut(ROOT_SECTION) {
                    // NOTE: root section
                    None => {
                        let mut section: Section<'a> = Section {
                            rows: HashMap::new(),
                            name: ROOT_SECTION,
                        };
                        self.parse_row(key_name, &mut section)?;
                        sections.insert(ROOT_SECTION, section);
                    }
                    Some(section) => {
                        self.parse_row(key_name, section)?;
                    }
                },
                Token::DoubleQuotedValue(_, _) => return Err("Unexpected DoubleQuotedValue found"),
                Token::SectionIdentifier(_, _) => todo!(),
                Equals(_) => return Err("Unexpected '=' found"),
            }
        }
        Ok(ParsedConfTree { sections: sections })
    }
}

#[test]
pub fn basic_it_works() {
    use crate::parser::{Token, Tokenizer};
    let input = "[ db ]";
    let mut tokenizer = Tokenizer::new(input);
    assert_eq!(
        Some(Ok(Token::SectionIdentifier("db", 1))),
        tokenizer.next()
    );
}

#[test]
pub fn invalid_newline_catch_error() {
    use crate::parser::Tokenizer;
    let input = "[ db \nk1=v1";
    let mut tokenizer = Tokenizer::new(input);
    assert_eq!(
        Some(Err("Expected ']' but found end of line")),
        tokenizer.next()
    );
}

#[test]
pub fn raw_key_returns_successfully() {
    use crate::parser::{Token, Tokenizer};
    let input = "kdfsdf   ==";

    let mut tokenizer = Tokenizer::new(input);

    assert_eq!(Some(Ok(Token::RawValue("kdfsdf", 1))), tokenizer.next());
    assert_eq!(Some(Ok(Token::Equals(1))), tokenizer.next());
    assert_eq!(Some(Ok(Token::Equals(1))), tokenizer.next());
}
#[test]
pub fn raw_key_valuereturns_successfully() {
    use crate::parser::{Token, Tokenizer};
    let input = "kdfsdf   ==   mohit  123 =  true";

    let mut tokenizer = Tokenizer::new(input);

    assert_eq!(Some(Ok(Token::RawValue("kdfsdf", 1))), tokenizer.next());
    assert_eq!(Some(Ok(Token::Equals(1))), tokenizer.next());
    assert_eq!(Some(Ok(Token::Equals(1))), tokenizer.next());
    assert_eq!(Some(Ok(Token::RawValue("mohit", 1))), tokenizer.next());
    assert_eq!(Some(Ok(Token::RawValue("123", 1))), tokenizer.next());
    assert_eq!(Some(Ok(Token::Equals(1))), tokenizer.next());
    assert_eq!(Some(Ok(Token::RawValue("true", 1))), tokenizer.next());
    assert_eq!(None, tokenizer.next());
}

#[test]
pub fn double_quoted_value_returns_successfully() {
    use crate::parser::{Token, Tokenizer};
    let input = "kdfsdf   =\" this is a sentence \"  ";

    let mut tokenizer = Tokenizer::new(input);

    assert_eq!(Some(Ok(Token::RawValue("kdfsdf", 1))), tokenizer.next());
    assert_eq!(Some(Ok(Token::Equals(1))), tokenizer.next());
    assert_eq!(
        Some(Ok(Token::DoubleQuotedValue(" this is a sentence ", 1))),
        tokenizer.next()
    );
    assert_eq!(None, tokenizer.next());
}

#[test]
pub fn kv_basic_test() {
    let input = "k1=v1";

    let mut tokenizer = Tokenizer::new(input);
    assert_eq!(Some(Ok(RawValue("k1", 1))), tokenizer.next());
    assert_eq!(Some(Ok(Equals(1))), tokenizer.next());
    assert_eq!(Some(Ok(RawValue("v1", 1))), tokenizer.next());
}

#[test]
pub fn multiline_token_test() {
    let input = "
k1= v1

   k2=v2
";

    let mut tokenizer = Tokenizer::new(input);
    assert_eq!(Some(Ok(RawValue("k1", 2))), tokenizer.next());
    assert_eq!(Some(Ok(Equals(2))), tokenizer.next());
    assert_eq!(Some(Ok(RawValue("v1", 2))), tokenizer.next());

    assert_eq!(Some(Ok(RawValue("k2", 4))), tokenizer.next());
    assert_eq!(Some(Ok(Equals(4))), tokenizer.next());
    assert_eq!(Some(Ok(RawValue("v2", 4))), tokenizer.next());
}

#[test]
fn empty_and_whitespace_only_inputs_produce_no_tokens() {
    for input in ["", " \t\r\n  "] {
        let mut tokenizer = Tokenizer::new(input);
        assert_eq!(None, tokenizer.next(), "input: {input:?}");
        assert_eq!(None, tokenizer.next(), "input: {input:?}");
    }
}

#[test]
fn section_name_is_trimmed_and_uses_its_line_number() {
    let tokens: Vec<_> = Tokenizer::new("\n\n\t[\t database settings \t]").collect();

    assert_eq!(
        tokens,
        vec![Ok(Token::SectionIdentifier("database settings", 3))]
    );
}

#[test]
fn empty_quoted_value_is_preserved() {
    let tokens: Vec<_> = Tokenizer::new("name=\"\"").collect();

    assert_eq!(
        tokens,
        vec![
            Ok(RawValue("name", 1)),
            Ok(Equals(1)),
            Ok(Token::DoubleQuotedValue("", 1)),
        ]
    );
}

#[test]
fn quoted_delimiters_stay_in_one_token_and_tokenization_continues() {
    let tokens: Vec<_> = Tokenizer::new("expr=\"[a=b] \t c\"\nnext=ok").collect();

    assert_eq!(
        tokens,
        vec![
            Ok(RawValue("expr", 1)),
            Ok(Equals(1)),
            Ok(Token::DoubleQuotedValue("[a=b] \t c", 1)),
            Ok(RawValue("next", 2)),
            Ok(Equals(2)),
            Ok(RawValue("ok", 2)),
        ]
    );
}

#[test]
fn unterminated_section_at_eof_reports_error() {
    let mut tokenizer = Tokenizer::new("[database");

    assert_eq!(Some(Err("Expected ']' but found EOF")), tokenizer.next());
    assert_eq!(None, tokenizer.next());
}

#[test]
fn unterminated_quoted_value_at_eof_reports_error() {
    let mut tokenizer = Tokenizer::new("\"unfinished");

    assert_eq!(Some(Err("Expected '\"' but found EOF")), tokenizer.next());
    assert_eq!(None, tokenizer.next());
}

#[test]
fn line_break_inside_quoted_value_reports_error_and_stops() {
    for input in ["\"unfinished\nnext=ok", "\"unfinished\rnext=ok"] {
        let mut tokenizer = Tokenizer::new(input);
        assert_eq!(
            Some(Err("Expected '\"' but found end of line")),
            tokenizer.next(),
            "input: {input:?}"
        );
        assert_eq!(None, tokenizer.next(), "input: {input:?}");
    }
}

#[cfg(test)]
mod parser_tests {
    use super::*;

    #[test]
    fn parses_root_rows_with_and_without_values() {
        let tree = ConfParser::new("host=localhost\nport=\n fsync =on")
            .parse()
            .expect("expected valid root rows");

        assert_eq!(tree.sections.len(), 1);
        let root = tree
            .sections
            .get(ROOT_SECTION)
            .expect("missing root section");
        assert_eq!(root.name, ROOT_SECTION);
        assert_eq!(
            root.rows,
            HashMap::from([
                ("host", Some("localhost")),
                ("port", None),
                ("fsync", Some("on"))
            ]),
        );
    }
    #[test]
    fn parses_root_rows_with_and_double_quoted_values() {
        let tree = ConfParser::new("host=\" localhost\"\nport=\n fsync =\"on\"")
            .parse()
            .expect("expected valid root rows");

        assert_eq!(tree.sections.len(), 1);
        let root = tree
            .sections
            .get(ROOT_SECTION)
            .expect("missing root section");
        assert_eq!(root.name, ROOT_SECTION);
        assert_eq!(
            root.rows,
            HashMap::from([
                ("host", Some(" localhost")),
                ("port", None),
                ("fsync", Some("on"))
            ]),
        );
    }
}
