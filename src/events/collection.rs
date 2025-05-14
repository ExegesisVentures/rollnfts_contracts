use cosmwasm_std::Addr;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct CollectionCreatedEvent {
    pub class_id: String,
    pub name: String,
    pub symbol: String,
    pub creator: Addr,
    pub description: Option<String>,
    pub uri: Option<String>,
    pub uri_hash: Option<String>,
    pub features: Option<Vec<u32>>,
    pub royalty_rate: Option<String>,
}

impl CollectionCreatedEvent {
    pub fn new(
        class_id: String,
        name: String,
        symbol: String,
        creator: Addr,
        description: Option<String>,
        uri: Option<String>,
        uri_hash: Option<String>,
        features: Option<Vec<u32>>,
        royalty_rate: Option<String>,
    ) -> Self {
        Self {
            class_id,
            name,
            symbol,
            creator,
            description,
            uri,
            uri_hash,
            features,
            royalty_rate,
        }
    }
} 