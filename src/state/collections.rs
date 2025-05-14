use cosmwasm_std::{Addr, Deps, Order, StdResult};
use cw_storage_plus::{Bound, Map};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::error::ContractError;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct Collection {
    pub name: String,
    pub symbol: String,
    pub uri: String,
    pub data: Option<String>,
    pub creator: Addr,
}

pub const COLLECTIONS: Map<String, Collection> = Map::new("collections");
pub const ADMIN: Map<&Addr, ()> = Map::new("admin");

pub fn save_collection(
    storage: &mut dyn cosmwasm_std::Storage,
    id: &str,
    collection: Collection,
) -> Result<(), ContractError> {
    COLLECTIONS.save(storage, id.to_string(), &collection)?;
    Ok(())
}

pub fn get_collection(deps: Deps, id: String) -> Result<Collection, ContractError> {
    COLLECTIONS
        .load(deps.storage, id)
        .map_err(|_| ContractError::CollectionNotFound {})
}

pub fn list_collections(
    deps: Deps,
    start_after: Option<String>,
    limit: Option<u32>,
) -> StdResult<Vec<(String, Collection)>> {
    let limit = limit.unwrap_or(30) as usize;
    let start = start_after.map(Bound::exclusive);
    
    COLLECTIONS
        .range(deps.storage, start, None, Order::Ascending)
        .take(limit)
        .collect()
}

pub fn get_collections_by_creator(deps: Deps, creator: Addr) -> StdResult<Vec<Collection>> {
    let collections: StdResult<Vec<(String, Collection)>> = COLLECTIONS
        .range(deps.storage, None, None, Order::Ascending)
        .collect();
    collections.map(|cs| cs.into_iter().filter(|(_, c)| c.creator == creator).map(|(_, c)| c).collect())
} 