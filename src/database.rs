use std::collections::HashMap;

use crate::collection::{Collection, CollectionError};

pub struct Database {
    database_name: String,
    collections: HashMap<String, Collection>
}

#[derive(Debug)]
pub enum DatabaseError {
    CollectionNotFound(String),
    InsertFailed(CollectionError),
}

impl Database {
    pub fn new(database_name: &str) -> Self {
        Database {
            database_name: database_name.to_string(),
            collections: HashMap::new(),
        }
    }

    pub fn insert_collection(&mut self, coll: Collection) {
        self.collections.insert(coll.name(), coll);
    }

    pub fn get_collection(&mut self, collection_name: &str) -> Result<&mut Collection, DatabaseError> {
        match self.collections.get_mut(collection_name) {
            Some(coll) => Ok(coll),
            None => Err(DatabaseError::CollectionNotFound(collection_name.to_string()))
        }
    }

    pub fn insert_one(&mut self, collection_name: &str, json: &str) -> Result<u64, DatabaseError> {
        let coll = self.get_collection(collection_name)?;
        coll.insert_document(json).map_err(DatabaseError::InsertFailed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_one_needs_an_existing_collection_and_valid_json() {
        let mut db = Database::new("test");
        db.insert_collection(Collection::new("movies"));

        assert!(db.insert_one("movies", "{}").is_ok());
        assert!(matches!(db.insert_one("books", "{}"), Err(DatabaseError::CollectionNotFound(_))));
        assert!(matches!(db.insert_one("movies", "{"), Err(DatabaseError::InsertFailed(_))));
    }
}

