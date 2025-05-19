use cosmwasm_std::{DepsMut, Env, MessageInfo, Response, CosmosMsg, Binary};
use coreum_wasm_sdk::{
    assetnft::Msg as AssetNFTMsg,
    core::{CoreumMsg, CoreumQueries},
};

use crate::{
    error::ContractError,
    state::collections::{Collection, COLLECTIONS, CollectionStats, COLLECTION_STATS},
};

pub fn execute(
    deps: DepsMut<CoreumQueries>,
    env: Env,
    info: MessageInfo,
    name: String,
    symbol: String,
    uri: String,
    data: Option<Binary>,
    description: Option<String>,
    uri_hash: Option<String>,
    features: Option<Vec<u32>>,
    royalty_rate: Option<String>,
) -> Result<Response<CoreumMsg>, ContractError> {
    // Convert binary data to string if present, handling potential UTF-8 errors
    let data_str = data.as_ref().and_then(|b| {
        String::from_utf8(b.to_vec())
            .ok()
            .filter(|s| !s.is_empty())
    });
    
    // Create the collection object
    let collection = Collection {
        name: name.clone(),
        symbol: symbol.to_uppercase(),
        uri: uri.clone(),
        data: data_str,
        creator: info.sender.clone(),
    };

    // Save the collection to contract state
    COLLECTIONS.save(deps.storage, &symbol.to_uppercase(), &collection)?;

    // Initialize collection statistics
    let stats = CollectionStats {
        total_supply: 0,
        total_holders: 0,
        floor_price: None,
        volume_24h: "0".to_string(),
        volume_7d: "0".to_string(),
        volume_30d: "0".to_string(),
        last_updated: env.block.time.seconds(),
    };
    COLLECTION_STATS.save(deps.storage, &symbol.to_uppercase(), &stats)?;

    // Create the IssueClass message
    let msg = AssetNFTMsg::IssueClass {
        name,
        symbol: symbol.clone(),
        description,
        uri: Some(uri),
        uri_hash,
        data,
        features,
        royalty_rate,
    };

    // Return the message to be executed by the contract
    Ok(Response::new()
        .add_message(CosmosMsg::Custom(CoreumMsg::AssetNFT(msg)))
        .add_attribute("method", "create_collection")
        .add_attribute("collection_symbol", symbol)
        .add_attribute("creator", info.sender))
} 