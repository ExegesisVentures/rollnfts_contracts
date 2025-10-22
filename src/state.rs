use cosmwasm_schema::cw_serde;
use cosmwasm_std::Addr;
use cw_storage_plus::Map;
use cw_storage_plus::Item;

// Contract admin address
pub const ADMIN: Item<Addr> = Item::new("admin");

// Free spin pools keyed by class_id
pub const FREE_SPIN_POOLS: Map<String, FreeSpinPool> = Map::new("free_spin_pools");

#[cw_serde]
pub struct FreeSpinPool {
    pub class_id: String,
    pub owner: Addr,
    pub nfts: Vec<String>,
    pub claimers: Vec<Claimer>,
    pub paused: bool,
}

#[cw_serde]
pub struct Claimer {
    pub address: Addr,
    pub available_claims: u32,
}
