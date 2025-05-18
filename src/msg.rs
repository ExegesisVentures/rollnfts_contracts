use cosmwasm_std::Binary;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub struct InstantiateMsg {
    pub admin: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ExecuteMsg {
    CreateCollection {
        name: String,
        symbol: String,
        uri: String,
        data: Option<Binary>,
        description: Option<String>,
        uri_hash: Option<String>,
        features: Option<Vec<u32>>,
        royalty_rate: Option<String>,
    },
    MintNFT {
        class_id: String,
        uri: Option<String>,
        uri_hash: Option<String>,
        data: Option<Binary>,
    },
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum QueryMsg {
    GetCollection { id: String },
    ListCollections { start_after: Option<String>, limit: Option<u32> },
    GetCollectionsByCreator { creator: String },
    GetCollectionStats { symbol: String },
    ListNFTsInClass { 
        class_id: String,
        start_after: Option<String>,
        limit: Option<u32>
    },
    ListNFTsByMinter {
        minter: String,
        start_after: Option<(String, String)>,
        limit: Option<u32>
    },
    ListAllNFTs {
        start_after: Option<(String, String)>,
        limit: Option<u32>
    },
    GetRandomNFTs {
        limit: Option<u32>
    },
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct CollectionResponse {
    pub id: String,
    pub name: String,
    pub symbol: String,
    pub uri: String,
    pub data: Option<Binary>,
    pub owner: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct CollectionsResponse {
    pub collections: Vec<CollectionResponse>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct CollectionStatsResponse {
    pub total_supply: u64,
    pub total_holders: u64,
    pub floor_price: Option<String>,
    pub volume_24h: String,
    pub volume_7d: String,
    pub volume_30d: String,
    pub last_updated: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct NFTResponse {
    pub id: String,
    pub class_id: String,
    pub uri: Option<String>,
    pub uri_hash: Option<String>,
    pub data: Option<Binary>,
    pub minter: String,
    pub minted_at: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct NFTsResponse {
    pub nfts: Vec<NFTResponse>,
} 