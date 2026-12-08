pub mod parser;

fn main() {
    println!("Hello, world!");

    let name = "mohit";
    let mut iter = name.chars().peekable();
    println!("peeked: {:?}", iter.peek());
    println!("peeked: {:?}", iter.peek());
    println!("peeked: {:?}", iter.peek());
}
