use cosmwasm_std::{Addr, Binary, Deps, StdResult, Order, Env};
use cw_storage_plus::{Map, Bound};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sha2::{Sha256, Digest};

use crate::{
    error::ContractError,
    msg::{NFTResponse, NFTsResponse},
};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct NFT {
    pub id: String,
    pub class_id: String,
    pub uri: Option<String>,
    pub uri_hash: Option<String>,
    pub data: Option<Binary>,
    pub minter: Addr,
    pub minted_at: u64,
}

pub const NFTS: Map<(&str, &str), NFT> = Map::new("nfts");

pub fn save_nft(
    storage: &mut dyn cosmwasm_std::Storage,
    class_id: &str,
    nft: NFT,
) -> Result<(), ContractError> {
    // Check if NFT already exists
    if NFTS.has(storage, (class_id, &nft.id)) {
        return Err(ContractError::NFTAlreadyExists {});
    }
    
    NFTS.save(storage, (class_id, &nft.id), &nft)?;
    Ok(())
}

pub fn get_nft(deps: Deps, class_id: &str, nft_id: &str) -> Result<NFT, ContractError> {
    NFTS.load(deps.storage, (class_id, nft_id))
        .map_err(|_| ContractError::NFTNotFound {})
}

pub fn nft_exists(storage: &dyn cosmwasm_std::Storage, class_id: &str, nft_id: &str) -> StdResult<bool> {
    Ok(NFTS.has(storage, (class_id, nft_id)))
}

pub fn list_nfts_in_class(
    deps: Deps,
    symbol: String,
    start_after: Option<String>,
    limit: Option<u32>,
) -> StdResult<NFTsResponse> {
    // Validate limit if provided
    let limit = limit.unwrap_or(30);
    if limit > 100 {
        return Err(cosmwasm_std::StdError::generic_err("Query limit cannot exceed 100"));
    }

    // Get NFTs for the collection symbol
    let nfts = NFTS
        .prefix(&symbol)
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

pub fn list_nfts_by_minter(
    deps: Deps,
    minter: String,
    start_after: Option<(String, String)>,
    limit: Option<u32>,
) -> StdResult<NFTsResponse> {
    // Validate limit if provided
    let limit = limit.unwrap_or(30);
    if limit > 100 {
        return Err(cosmwasm_std::StdError::generic_err("Query limit cannot exceed 100"));
    }

    // Validate minter address
    let minter_addr = deps.api.addr_validate(&minter)?;

    // Get all NFTs and filter by minter
    let nfts = NFTS
        .range(
            deps.storage,
            start_after.as_ref().map(|(class_id, nft_id)| {
                Bound::exclusive((class_id.as_str(), nft_id.as_str()))
            }),
            None,
            Order::Ascending,
        )
        .filter(|item| {
            if let Ok((_, nft)) = item {
                nft.minter == minter_addr
            } else {
                false
            }
        })
        .take(limit as usize)
        .map(|item| {
            let ((_, nft_id), nft) = item?;
            Ok(NFTResponse {
                id: nft_id,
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

pub fn list_all_nfts(
    deps: Deps,
    start_after: Option<(String, String)>,
    limit: Option<u32>,
) -> StdResult<NFTsResponse> {
    // Validate limit if provided
    let limit = limit.unwrap_or(30);
    if limit > 100 {
        return Err(cosmwasm_std::StdError::generic_err("Query limit cannot exceed 100"));
    }

    // Get all NFTs
    let nfts = NFTS
        .range(
            deps.storage,
            start_after.as_ref().map(|(class_id, nft_id)| {
                Bound::exclusive((class_id.as_str(), nft_id.as_str()))
            }),
            None,
            Order::Ascending,
        )
        .take(limit as usize)
        .map(|item| {
            let ((_, nft_id), nft) = item?;
            Ok(NFTResponse {
                id: nft_id,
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

pub fn get_random_nfts(
    deps: Deps,
    env: Env,
    limit: Option<u32>,
) -> StdResult<NFTsResponse> {
    // Validate limit if provided
    let limit = limit.unwrap_or(10);
    if limit > 100 {
        return Err(cosmwasm_std::StdError::generic_err("Query limit cannot exceed 100"));
    }

    // Get all NFTs first
    let mut all_nfts: Vec<(String, String, NFT)> = NFTS
        .range(deps.storage, None, None, Order::Ascending)
        .map(|item| {
            let ((class_id, nft_id), nft) = item?;
            Ok((class_id.to_string(), nft_id.to_string(), nft))
        })
        .collect::<StdResult<Vec<_>>>()?;

    if all_nfts.is_empty() {
        return Ok(NFTsResponse { nfts: vec![] });
    }

    // Use env.block.height as seed for randomization
    let block_height = env.block.height;
    
    // Simple hash-based shuffle
    for i in 0..all_nfts.len() {
        let mut hasher = Sha256::new();
        hasher.update(block_height.to_string().as_bytes());
        hasher.update(i.to_string().as_bytes());
        let hash = hasher.finalize();
        
        // Use the first 8 bytes of the hash to determine the swap position
        let swap_pos = (u64::from_be_bytes(hash[0..8].try_into().unwrap()) as usize) % all_nfts.len();
        all_nfts.swap(i, swap_pos);
    }

    // Take the requested number of NFTs
    let nfts = all_nfts
        .into_iter()
        .take(limit as usize)
        .map(|(class_id, nft_id, nft)| {
            Ok(NFTResponse {
                id: nft_id,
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