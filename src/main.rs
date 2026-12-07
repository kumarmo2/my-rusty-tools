use std::{
    collections::HashMap,
    iter::{Enumerate, Peekable},
    str::Chars,
};

pub mod parser;

fn main() {
    println!("Hello, world!");

    let name = "mohit";
    let mut iter = name.chars().peekable();
    println!("peeked: {:?}", iter.peek());
    println!("peeked: {:?}", iter.peek());
    println!("peeked: {:?}", iter.peek());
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
