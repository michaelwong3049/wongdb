use std::collections::{BTreeMap};

use crate::document::{Document, DocumentError};

pub struct Collection {
    collection_name: String,
    next_id: u64,
    documents: BTreeMap<u64, Document>
}

#[derive(Debug)]
pub enum CollectionError {
    InvalidDocument(DocumentError) // TODO: serde_json::Error?
}

impl Collection {
    pub fn new(coll_name: &str) -> Self {
        Collection {
            collection_name: coll_name.to_string(),
            next_id: 0,
            documents: BTreeMap::new(),
        }
    }

    pub fn name(&self) -> String {
        self.collection_name.to_string()
    }

    pub fn insert_document(&mut self, json_str: &str) -> Result<u64, CollectionError> {
        let doc = Document::create_document(json_str)
            .map_err(|e| CollectionError::InvalidDocument(e))?;

        self.documents.insert(self.next_id, doc);
        self.next_id += 1;
        Ok(self.next_id)
    }
}

