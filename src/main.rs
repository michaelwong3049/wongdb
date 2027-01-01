mod command;
mod collection;
mod document;
mod database;

use std::io::{self, Write};

use command::{parse, Command, ParseError};
use collection::{Collection, CollectionError};

use crate::database::{Database, DatabaseError};
use crate::document::DocumentError;

fn main() {
    println!("\n \n \n Starting wongDB");

    let mut db = Database::new("movies");
    let coll = Collection::new("movies");

    db.insert_collection(coll);

    loop {
        print!("> ");
        io::stdout().flush().expect("failed to write prompt");

        let mut line = String::new();
        match io::stdin().read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::InvalidData => {
                eprintln!("error: input is not valid UTF-8");
                continue;
            }
            Err(e) => panic!("failed to read line: {e}"),
        }

        match parse(&line) {
            Ok(Command::Put { collection, json }) => match db.insert_one(&collection, &json) {
                Ok(id) => println!("inserted document {id}"),
                Err(DatabaseError::CollectionNotFound(name)) => {
                    eprintln!("error: collection not found: {name}");
                }
                Err(DatabaseError::InsertFailed(CollectionError::InvalidDocument(
                    DocumentError::ParsingError(message),
                ))) => eprintln!("{message}"),
            },
            Err(ParseError::UnknownCommand(name)) => eprintln!("error: unknown command: {name}"),
            Err(ParseError::MissingArgument(name)) => eprintln!("error: missing argument: {name}"),
            Err(ParseError::Empty) => {}
        }
    }
}
