use cw_storage_plus::Map;
use cosmwasm_std::Addr;
use cosmwasm_schema::cw_serde;

#[cw_serde]
pub struct CollectionInfo {
    pub name: String,
    pub symbol: String,
    pub description: String,
    pub uri: String,
    pub uri_hash: String,
    pub features: Vec<i32>,
    pub royalty_rate: String,
}

// Store collections by class_id
pub const COLLECTIONS: Map<&str, CollectionInfo> = Map::new("collections");

// Store collections by creator
pub const CREATOR_COLLECTIONS: Map<&Addr, Vec<String>> = Map::new("creator_collections");