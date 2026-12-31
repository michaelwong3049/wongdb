// use crate::collection::{Collection};

// pub enum Command {
//     Set { key: String, value: String },
//     Get { key: String }, 
//     Delete { key: String },
//     Exit,
// }
//
// pub enum ParseError {
//     Empty,
//     UnknownCommand(String),
//     MissingArgument(String),
//     UnexpectedArgument(String)
// }
//
// pub fn parse(input: &str) -> Result<Command, ParseError> {
//     let args: Vec<&str> = input.split_whitespace().collect();

    // match args.as_slice() {
    //     ["put", collection, json] => insertOne(collection, json)
    // }
// } 
