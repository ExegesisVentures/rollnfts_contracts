use coreum_wasm_sdk::types::cosmos::base::v1beta1::Coin;
use cosmwasm_schema::cw_serde;
use cosmwasm_std::Addr;
use cw_storage_plus::Map;
use cw_storage_plus::Item;

// We keep NFT offers here, key is (class_id, id)
pub const NFT_OFFERS: Map<(String, String), Offer> = Map::new("nft_offers");

// We keep collection statistics here, key is class_id
pub const COLLECTION_STATS: Map<String, CollectionStats> = Map::new("collection_stats");

// Add a new storage map to track holders
pub const HOLDERS: Map<String, Vec<Addr>> = Map::new("holders"); // class_id -> list of holder addresses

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
    pub total_nfts_listed: u64,  // Total NFTs ever listed
    pub total_sales: u64,        // Total number of sales
    pub total_volume: Coin,      // Total sales volume
    pub unique_holders: u64,     // Number of unique holders
    pub top_sale_price: Coin,    // Highest sale price in collection
    pub last_floor_price: Option<Coin>,  // Last known floor price
    pub last_update_time: u64,  // Timestamp of last update
}