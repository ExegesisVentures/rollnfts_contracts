use coreum_wasm_sdk::types::cosmos::base::v1beta1::Coin;
use cosmwasm_schema::cw_serde;
use cosmwasm_std::Addr;
use cw_storage_plus::Map;

// We keep NFT offers here, key is (class_id, id)
pub const NFT_OFFERS: Map<(String, String), Offer> = Map::new("nft_offers");

// We keep collection statistics here, key is class_id
pub const COLLECTION_STATS: Map<String, CollectionStats> = Map::new("collection_stats");

#[cw_serde]
pub struct Offer {
    pub address: Addr,
    pub price: Coin,
}

#[cw_serde]
pub struct CollectionStats {
    pub floor_price: Coin,
    pub average_price: Coin,
    pub listed_count: u64,
}