# wongdb

A document database written in Rust.

You store JSON objects in named collections, with no schema to define up front. Each collection keeps its documents in a B-tree ordered by id, with a B+ tree to come once data is saved to disk. For now everything lives in memory.

## Running it

```sh
cargo run
```

This starts a prompt with one empty collection, `movies`. Add a JSON object to it with `put <collection> <json>`:

```
> put movies {"title": "Spider Man"}
```

Press Ctrl-D to quit. Nothing is saved when the program exits.
