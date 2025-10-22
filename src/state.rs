use coreum_wasm_sdk::types::cosmos::base::v1beta1::Coin;
use cosmwasm_schema::cw_serde;
use cosmwasm_std::Addr;
use cw_storage_plus::Map;
use cw_storage_plus::Item;

// Contract admin address
pub const ADMIN: Item<Addr> = Item::new("admin");

// Launchpads keyed by class_id
pub const LAUNCHPADS: Map<String, Launchpad> = Map::new("launchpads");

#[cw_serde]
pub struct Launchpad {
    pub class_id: String,
    pub owner: Addr,
    pub price: Coin,
    pub nfts: Vec<String>,
}
