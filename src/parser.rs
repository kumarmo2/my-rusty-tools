use std::{
    collections::HashMap,
    iter::{Enumerate, Peekable},
    str::Chars,
};

use crate::parser::Token::{Equals, RawValue};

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

                self.chars.next();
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
    tokenizer: Tokenizer<'a>,
}

pub struct Row<'a> {
    name: &'a str,
    val: &'a str,
}

pub struct Section<'a> {
    name: &'a str,
    rows: HashMap<&'a str, &'a str>,
}

pub struct ParsedConfTree<'a> {
    sections: HashMap<&'a str, Section<'a>>,
}

impl<'a> ConfParser<'a> {
    pub fn new(input: &'a str) -> Self {
        Self {
            tokenizer: Tokenizer::new(input),
        }
    }

    pub fn parse(&mut self) -> Result<ParsedConfTree<'a>, &'a str> {
        // let mut sections

        todo!()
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
