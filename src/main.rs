pub mod parser;

use crate::parser::ConfParser;

fn main() {
    let input = include_str!("../example.conf");

    let parsed_tree = ConfParser::new(input)
        .parse()
        .expect("expected valid conf file");

    let rows = parsed_tree.as_ref().get("db").expect("expected db section");
    assert_eq!(
        rows.as_ref()
            .get("port")
            .expect("expected port to be in the section")
            .expect("expected value to be there for port"),
        "1234"
    );
}
