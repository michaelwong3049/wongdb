# wongdb

A document database written in Rust.

You store JSON objects in named collections, with no schema to define up front. Each collection keeps its documents in a B-tree ordered by id, with a B+ tree to come once data is saved to disk. For now everything lives in memory.

## Running it

```sh
cargo run
```

This runs a short demo that inserts one document:

```rust
let mut db = Database::new("movies");
db.insert_collection(Collection::new("movies"));

let coll = db.get_collection("movies").expect("collection should exist");
coll.insert_document(r#"{ "spiderman": 1 }"#).expect("document should be valid JSON");
```
