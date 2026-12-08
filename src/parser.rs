use std::{
    collections::HashMap,
    iter::{Enumerate, Peekable},
    str::Chars,
};

pub enum ParseError {
    Else(&'static str),
    UnknownToken(char),
}

#[derive(Debug, PartialEq, PartialOrd)]
pub enum Token<'a> {
    RawValue(&'a str),
    DoubleQuotedValue(&'a str),
    SectionIdentifier(&'a str),
    Equals,
}

pub struct Tokenizer<'a> {
    input: &'a str,
    chars: Peekable<Enumerate<Chars<'a>>>,
}

impl<'a> Tokenizer<'a> {
    pub fn new(input: &'a str) -> Self {
        Self {
            input: input,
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
                            println!("!!! found newline");
                            self.consume();
                            println!(">>> returning error");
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
                )));
            }
            '=' => {
                return Some(Ok(Token::Equals));
            }
            '"' => {
                while let Some((index, ch)) = self.chars.next() {
                    if ch == '"' {
                        return Some(Ok(Token::DoubleQuotedValue(
                            &self.input[start_index + 1..index],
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
                while let Some((index, ch)) = self.chars.next() {
                    // if ch == '=' || ch == '\n' || ch == '\r' {
                    if ch == '=' || ch.is_whitespace() {
                        // TODO: if the value contains `=` or any whitespace, it will break this logic,
                        // so we need to support Double quoted values to escape `=` and whitespaces
                        end_index = Some(index);
                        break;
                    }
                }

                if let None = end_index {
                    return Some(Ok(Token::RawValue(&self.input[start_index..])));
                }
                let end_index = end_index.unwrap();
                return Some(Ok(Token::RawValue(&self.input[start_index..end_index])));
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
    assert_eq!(Some(Ok(Token::SectionIdentifier("db"))), tokenizer.next());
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

    assert_eq!(Some(Ok(Token::RawValue("kdfsdf"))), tokenizer.next());
    assert_eq!(Some(Ok(Token::Equals)), tokenizer.next());
    assert_eq!(Some(Ok(Token::Equals)), tokenizer.next());
}
#[test]
pub fn raw_key_valuereturns_successfully() {
    use crate::parser::{Token, Tokenizer};
    let input = "kdfsdf   ==   mohit  123 =  true";

    let mut tokenizer = Tokenizer::new(input);

    assert_eq!(Some(Ok(Token::RawValue("kdfsdf"))), tokenizer.next());
    assert_eq!(Some(Ok(Token::Equals)), tokenizer.next());
    assert_eq!(Some(Ok(Token::Equals)), tokenizer.next());
    assert_eq!(Some(Ok(Token::RawValue("mohit"))), tokenizer.next());
    assert_eq!(Some(Ok(Token::RawValue("123"))), tokenizer.next());
    assert_eq!(Some(Ok(Token::Equals)), tokenizer.next());
    assert_eq!(Some(Ok(Token::RawValue("true"))), tokenizer.next());
    assert_eq!(None, tokenizer.next());
}

#[test]
pub fn double_quoted_value_returns_successfully() {
    use crate::parser::{Token, Tokenizer};
    let input = "kdfsdf   =\" this is a sentence \"  ";

    let mut tokenizer = Tokenizer::new(input);

    assert_eq!(Some(Ok(Token::RawValue("kdfsdf"))), tokenizer.next());
    assert_eq!(Some(Ok(Token::Equals)), tokenizer.next());
    assert_eq!(
        Some(Ok(Token::DoubleQuotedValue(" this is a sentence "))),
        tokenizer.next()
    );
    assert_eq!(None, tokenizer.next());
}
