mod command;
mod collection;
mod document;
mod database;

// use std::{intrinsics::simd::simd_insert, io};

// use command::{parse, Command, ParseError};
use collection::{Collection};

use crate::database::Database;

fn main() {
    // loop {
    //     println!("> ");
    //
    //     let mut line = String::new();
    //     let bytes_read = io::stdin()
    //         .read_line(&mut line)
    //         .expect("failed to read line");
    //
    //     if bytes_read == 0 {
    //         panic!("no input?");
    //     }
    // }

    println!("\n \n \n Starting wongDB");

    let mut db = Database::new("movies");
    let json_str = r#"{ "spiderman": 1 }"#;

    let coll = Collection::new("movies");

    db.insert_collection(coll);

    let coll = db.get_collection("movies").expect("collection should exist");
    let id = coll.insert_document(json_str).expect("document should be valid JSON");
    println!("inserted document {id}");
}
