use cosmwasm_std::{Addr, Binary, Deps, StdResult};
use cw_storage_plus::Map;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::error::ContractError;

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