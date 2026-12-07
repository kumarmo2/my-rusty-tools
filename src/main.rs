use std::{
    collections::HashMap,
    iter::{Enumerate, Peekable},
    str::Chars,
};

fn main() {
    println!("Hello, world!");

    let name = "mohit";
    let mut iter = name.chars().peekable();
    println!("peeked: {:?}", iter.peek());
    println!("peeked: {:?}", iter.peek());
    println!("peeked: {:?}", iter.peek());
}
pub enum ParseError {
    Else(&'static str),
}

#[derive(Debug, PartialEq, PartialOrd)]
pub enum Token<'a> {
    RawValue(&'a str),
    SectionIdentifier(&'a str),
    Equals,
}

struct Tokenizer<'a> {
    input: &'a str,
    chars: Peekable<Enumerate<Chars<'a>>>,
}

impl<'a> Tokenizer<'a> {
    fn new(input: &'a str) -> Self {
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
            'a'..='z' | 'A'..='Z' => {
                while let Some((index, ch)) = self.chars.next() {
                    if !ch.is_alphanumeric() {
                        println!("found rawvalue: '{}'", &self.input[start_index..index]);
                        return Some(Ok(Token::RawValue(&self.input[start_index..index])));
                    }
                }
                return Some(Ok(Token::RawValue(&self.input[start_index..])));
            }
            _ => todo!(),
        }
    }
}
pub struct ConfParser<'a> {
    input: &'a str,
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
    sections: HashMap<&'a str, &'a str>,
}

#[test]
pub fn basic_it_works() {
    let input = "[ db ]";
    let mut tokenizer = Tokenizer::new(input);
    assert_eq!(Some(Ok(Token::SectionIdentifier("db"))), tokenizer.next());
}

#[test]
pub fn invalid_newline_catch_error() {
    let input = "[ db \nk1=v1";
    let mut tokenizer = Tokenizer::new(input);
    assert_eq!(
        Some(Err("Expected ']' but found end of line")),
        tokenizer.next()
    );
}

#[test]
pub fn raw_key_returns_successfully() {
    let input = "kdfsdf   ==";

    let mut tokenizer = Tokenizer::new(input);

    assert_eq!(Some(Ok(RawValue("kdfsdf"))), tokenizer.next());
    assert_eq!(Some(Ok(Token::Equals)), tokenizer.next());
    assert_eq!(Some(Ok(Token::Equals)), tokenizer.next());
}
