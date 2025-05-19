use cosmwasm_std::{to_binary, Binary, Deps, Env, StdResult, Order};
use cw_storage_plus::Bound;
use crate::{
    msg::{QueryMsg, CollectionResponse, CollectionsResponse, CollectionStatsResponse, NFTResponse, NFTsResponse},
    state::{
        collections::{Collection, COLLECTIONS, COLLECTION_STATS},
        nfts::NFTs,
    },
};

pub fn query(deps: Deps, _env: Env, msg: QueryMsg) -> StdResult<Binary> {
    match msg {
        QueryMsg::GetCollection { symbol } => to_binary(&query_collection(deps, symbol)?),
        QueryMsg::ListCollections { start_after, limit } => {
            to_binary(&query_list_collections(deps, start_after, limit)?)
        }
        QueryMsg::GetCollectionsByCreator { creator } => {
            to_binary(&query_collections_by_creator(deps, creator)?)
        }
        QueryMsg::GetCollectionStats { symbol } => {
            to_binary(&query_collection_stats(deps, symbol)?)
        }
        QueryMsg::ListNFTsInClass { class_id, start_after, limit } => {
            to_binary(&query_nfts_in_class(deps, class_id, start_after, limit)?)
        }
    }
}

pub fn query_collection_stats(deps: Deps, symbol: String) -> StdResult<CollectionStatsResponse> {
    let symbol_upper = symbol.to_uppercase();
    let stats = COLLECTION_STATS.load(deps.storage, &symbol_upper)
        .map_err(|_| cosmwasm_std::StdError::not_found(format!("Collection stats not found for symbol: {}", symbol)))?;
    
    Ok(CollectionStatsResponse {
        total_supply: stats.total_supply,
        total_holders: stats.total_holders,
        floor_price: stats.floor_price,
        volume_24h: stats.volume_24h,
        volume_7d: stats.volume_7d,
        volume_30d: stats.volume_30d,
        last_updated: stats.last_updated,
    })
}

pub fn query_collection(deps: Deps, symbol: String) -> StdResult<CollectionResponse> {
    let symbol_upper = symbol.to_uppercase();
    let collection = COLLECTIONS.load(deps.storage, &symbol_upper)
        .map_err(|_| cosmwasm_std::StdError::not_found(format!("Collection not found with symbol: {}", symbol)))?;
    
    Ok(CollectionResponse {
        symbol: symbol_upper,
        name: collection.name,
        uri: collection.uri,
        data: collection.data.map(|s| Binary::from(s.as_bytes())),
        owner: collection.creator.to_string(),
    })
}

pub fn query_list_collections(
    deps: Deps,
    start_after: Option<String>,
    limit: Option<u32>,
) -> StdResult<CollectionsResponse> {
    // Validate limit if provided
    let limit = limit.unwrap_or(30);
    if limit > 100 {
        return Err(cosmwasm_std::StdError::generic_err("Query limit cannot exceed 100"));
    }

    let collections = COLLECTIONS
        .range(deps.storage, start_after.as_deref().map(Bound::exclusive), None, Order::Ascending)
        .take(limit as usize)
        .map(|item| {
            let (symbol, collection) = item?;
            Ok(CollectionResponse {
                symbol,
                name: collection.name,
                uri: collection.uri,
                data: collection.data.map(|s| Binary::from(s.as_bytes())),
                owner: collection.creator.to_string(),
            })
        })
        .collect::<StdResult<Vec<_>>>()?;

    Ok(CollectionsResponse { collections })
}

pub fn query_collections_by_creator(deps: Deps, creator: String) -> StdResult<CollectionsResponse> {
    let creator_addr = deps.api.addr_validate(&creator)
        .map_err(|_| cosmwasm_std::StdError::generic_err(format!("Invalid creator address: {}", creator)))?;
    
    let collections = COLLECTIONS
        .range(deps.storage, None, None, Order::Ascending)
        .filter(|item| {
            if let Ok((_, collection)) = item {
                collection.creator == creator_addr
            } else {
                false
            }
        })
        .map(|item| {
            let (symbol, collection) = item?;
            Ok(CollectionResponse {
                symbol,
                name: collection.name,
                uri: collection.uri,
                data: collection.data.map(|s| Binary::from(s.as_bytes())),
                owner: collection.creator.to_string(),
            })
        })
        .collect::<StdResult<Vec<_>>>()?;

    Ok(CollectionsResponse { collections })
}

pub fn query_nfts_in_class(
    deps: Deps,
    class_id: String,
    start_after: Option<String>,
    limit: Option<u32>,
) -> StdResult<NFTsResponse> {
    // Validate limit if provided
    let limit = limit.unwrap_or(30);
    if limit > 100 {
        return Err(cosmwasm_std::StdError::generic_err("Query limit cannot exceed 100"));
    }

    // Get NFTs for the class
    let nfts = NFTs
        .prefix(&class_id)
        .range(
            deps.storage,
            start_after.as_deref().map(Bound::exclusive),
            None,
            Order::Ascending,
        )
        .take(limit as usize)
        .map(|item| {
            let (id, nft) = item?;
            Ok(NFTResponse {
                id,
                class_id: nft.class_id,
                uri: nft.uri,
                uri_hash: nft.uri_hash,
                data: nft.data,
                minter: nft.minter.to_string(),
                minted_at: nft.minted_at,
            })
        })
        .collect::<StdResult<Vec<_>>>()?;

    Ok(NFTsResponse { nfts })
}

// ... rest of the existing query functions ... 