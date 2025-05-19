use cosmwasm_std::{Addr, Deps, Order, StdResult};
use cw_storage_plus::{Bound, Map};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct Listing {
    pub class_id: String,
    pub nft_id: String,
    pub seller: Addr,
    pub price: String,
    pub listed_at: u64,
    pub status: ListingStatus,
    pub transfer_required: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub enum ListingStatus {
    Pending,   // Awaiting NFT transfer to contract
    Active,    // Contract owns the NFT
    Sold,
    Cancelled,
}

// Map to store listings by their composite key (class_id + nft_id)
pub const LISTINGS: Map<&str, Listing> = Map::new("listings");

// Map to store listings by seller
pub const SELLER_LISTINGS: Map<(&Addr, &str), ()> = Map::new("seller_listings");

// Map to store listings by collection
pub const COLLECTION_LISTINGS: Map<(&str, &str), ()> = Map::new("collection_listings");

pub fn save_listing(
    storage: &mut dyn cosmwasm_std::Storage,
    listing: &Listing,
) -> StdResult<()> {
    let key = format!("{}:{}", listing.class_id, listing.nft_id);
    LISTINGS.save(storage, &key, listing)?;
    
    // Save reference in seller listings
    SELLER_LISTINGS.save(storage, (&listing.seller, &key), &())?;
    
    // Save reference in collection listings
    COLLECTION_LISTINGS.save(storage, (&listing.class_id, &key), &())?;
    
    Ok(())
}

pub fn get_listing(
    storage: &dyn cosmwasm_std::Storage,
    class_id: &str,
    nft_id: &str,
) -> StdResult<Listing> {
    let key = format!("{}:{}", class_id, nft_id);
    LISTINGS.load(storage, &key)
}

pub fn list_active_listings(
    deps: Deps,
    start_after: Option<String>,
    limit: Option<u32>,
) -> StdResult<Vec<Listing>> {
    let limit = limit.unwrap_or(30) as usize;
    let start = start_after.as_deref().map(Bound::exclusive);
    
    LISTINGS
        .range(deps.storage, start, None, Order::Ascending)
        .filter(|item| {
            if let Ok((_, listing)) = item {
                matches!(listing.status, ListingStatus::Active)
            } else {
                false
            }
        })
        .take(limit)
        .map(|item| item.map(|(_, listing)| listing))
        .collect()
}

pub fn list_seller_listings(
    deps: Deps,
    seller: Addr,
    start_after: Option<String>,
    limit: Option<u32>,
) -> StdResult<Vec<Listing>> {
    let limit = limit.unwrap_or(30) as usize;
    let start = start_after.as_deref().map(Bound::exclusive);
    
    SELLER_LISTINGS
        .prefix(&seller)
        .range(deps.storage, start, None, Order::Ascending)
        .take(limit)
        .map(|item| {
            item.and_then(|(key, _)| {
                LISTINGS.load(deps.storage, &key)
            })
        })
        .collect()
}

pub fn list_collection_listings(
    deps: Deps,
    class_id: String,
    start_after: Option<String>,
    limit: Option<u32>,
) -> StdResult<Vec<Listing>> {
    let limit = limit.unwrap_or(30) as usize;
    let start = start_after.as_deref().map(Bound::exclusive);
    
    COLLECTION_LISTINGS
        .prefix(&class_id)
        .range(deps.storage, start, None, Order::Ascending)
        .take(limit)
        .map(|item| {
            item.and_then(|(key, _)| {
                LISTINGS.load(deps.storage, &key)
            })
        })
        .collect()
} 