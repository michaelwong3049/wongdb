use serde_json::{Map, Value};

pub struct Document {
    document_id: u64,
    data: Map<String, Value>,
}

#[derive(Debug)]
pub enum DocumentError {
    ParsingError(String)
}

impl Document {
    pub fn create_document(json_str: &str) -> Result<Self, DocumentError>{
        let parsed_json: Map<String, Value> = serde_json::from_str(json_str)
            .map_err(|_| DocumentError::ParsingError(format!("error parsing json: {}", json_str)))?;

        Ok(Document {
            document_id: 0,
            data: parsed_json
        })
    }
}
