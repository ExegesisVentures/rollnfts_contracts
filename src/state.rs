use coreum_wasm_sdk::types::cosmos::base::v1beta1::Coin;
use cosmwasm_schema::cw_serde;
use cosmwasm_std::Addr;
use cw_storage_plus::Map;
use cw_storage_plus::Item;

// We keep NFT offers here, key is (class_id, id)
pub const NFT_OFFERS: Map<(String, String), Offer> = Map::new("nft_offers");

// We keep collection statistics here, key is class_id
pub const COLLECTION_STATS: Map<String, CollectionStats> = Map::new("collection_stats");

// Contract admin address
pub const ADMIN: Item<Addr> = Item::new("admin");

// Treasury wallet address
pub const TREASURY: Item<Addr> = Item::new("treasury");

// Fee as decimal (e.g., 0.25 = 25%, 1.0 = 100%)
pub const FEE_PERCENTAGE: Item<u64> = Item::new("fee_percentage");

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