use std::collections::HashMap;

use crate::collection::{Collection};

pub struct Database {
    database_name: String,
    collections: HashMap<String, Collection>
}

#[derive(Debug)]
pub enum DatabaseError {
    CollectionNotFound(String)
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
}

