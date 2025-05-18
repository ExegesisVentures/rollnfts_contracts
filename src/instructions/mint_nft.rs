use cosmwasm_std::{DepsMut as StdDepsMut, Env, MessageInfo, Response, CosmosMsg, Binary, QueryRequest, StdError};
use coreum_wasm_sdk::{
    assetnft::Msg as AssetNFTMsg,
    nft::{Msg as NFTMsg, Query as CoreumNFTQuery, ClassResponse},
    core::{CoreumMsg, CoreumQueries},
};
use sha2::{Sha256, Digest};

use crate::{
    error::ContractError,
    state::{
        collections::{COLLECTIONS, COLLECTION_STATS},
        nfts::{NFT, save_nft, nft_exists},
    },
    events::nft::NFTEvent,
};

const MAX_URI_LENGTH: usize = 2048;
const MAX_DATA_SIZE: usize = 1024 * 1024; // 1MB
const MAX_URI_HASH_LENGTH: usize = 64;

fn is_valid_uri(uri: &str) -> bool {
    if uri.len() > MAX_URI_LENGTH {
        return false;
    }
    
    // Check for supported protocols
    uri.starts_with("http://") || 
    uri.starts_with("https://") || 
    uri.starts_with("ipfs://")
}

fn is_valid_uri_hash(hash: &str) -> bool {
    hash.len() <= MAX_URI_HASH_LENGTH && hash.chars().all(|c| c.is_ascii_alphanumeric())
}

fn generate_nft_id(class_id: &str, minter: &str, timestamp: u64) -> String {
    let mut hasher = Sha256::new();
    hasher.update(class_id.as_bytes());
    hasher.update(minter.as_bytes());
    hasher.update(timestamp.to_string().as_bytes());
    let result = hasher.finalize();
    
    // Convert to hex and ensure it starts with a letter
    let hex = format!("{:x}", result);
    // Take first 49 characters of hex (plus the 'n' prefix = 50 total)
    format!("n{}", &hex[..49])
}

pub fn execute(
    deps: StdDepsMut<CoreumQueries>,
    env: Env,
    info: MessageInfo,
    class_id: String,
    uri: Option<String>,
    uri_hash: Option<String>,
    data: Option<Binary>,
) -> Result<Response<CoreumMsg>, ContractError> {
    // Validate class_id
    if class_id.is_empty() {
        return Err(ContractError::Std(StdError::generic_err("Invalid class ID")));
    }


    if let Some(uri) = &uri {
        if !is_valid_uri(uri) {
            return Err(ContractError::InvalidUri {});
        }
    }

    if let Some(hash) = &uri_hash {
        if !is_valid_uri_hash(hash) {
            return Err(ContractError::InvalidUriHash {});
        }
    }

    if let Some(data) = &data {
        if data.len() > MAX_DATA_SIZE {
            return Err(ContractError::DataTooLarge {});
        }
    }

    // Query the collection from Coreum's native NFT module
    let query = CoreumNFTQuery::Class { class_id: class_id.clone() };
    let class_response: ClassResponse = deps.querier.query(&QueryRequest::Custom(CoreumQueries::NFT(query)))
        .map_err(|e| ContractError::Std(StdError::generic_err(format!("Failed to query class: {}", e))))?;
    
    // Extract class info
    let class = class_response.class;
    
    // Extract symbol from class info
    let symbol = class.symbol
        .ok_or_else(|| ContractError::Std(StdError::generic_err("Collection symbol not found")))?;
    
    // Get the collection from local storage
    let collection = COLLECTIONS.load(deps.storage, &symbol)
        .map_err(|_| ContractError::CollectionNotFound {})?;
    
    // Convert binary data to string if present
    let data_str = data.as_ref().and_then(|b| {
        String::from_utf8(b.to_vec())
            .ok()
            .filter(|s| !s.is_empty())
    });

    // Generate unique NFT ID
    let nft_id = generate_nft_id(&class_id, &info.sender.to_string(), env.block.time.seconds());

   

    // Check for NFT ID collision
    if nft_exists(deps.storage, &class_id, &nft_id)? {
        return Err(ContractError::NFTAlreadyExists {});
    }

    // Create the Mint message
    let mint_msg = AssetNFTMsg::Mint {
        class_id: class_id.clone(),
        id: nft_id.clone(),
        uri: uri.clone(),
        uri_hash: uri_hash.clone(),
        data: data.clone(),
    };

    // Create the Send message to transfer NFT to minter
    let send_msg = NFTMsg::Send {
        class_id: class_id.clone(),
        id: nft_id.clone(),
        receiver: info.sender.to_string(),
    };

    // Save NFT information
    let nft = NFT {
        id: nft_id.clone(),
        class_id: class_id.clone(),
        uri: uri.clone(),
        uri_hash: uri_hash.clone(),
        data: data.clone(),
        minter: info.sender.clone(),
        minted_at: env.block.time.seconds(),
    };
    save_nft(deps.storage, &class_id, nft)?;

    // Update collection statistics
    let mut stats = COLLECTION_STATS.load(deps.storage, &collection.symbol)?;
    stats.total_supply = stats.total_supply.checked_add(1)
        .ok_or_else(|| ContractError::Overflow {})?;
    stats.last_updated = env.block.time.seconds();
    COLLECTION_STATS.save(deps.storage, &collection.symbol, &stats)?;

    // Create mint event
    let mint_event = NFTEvent::Minted {
        class_id: class_id.clone(),
        nft_id: nft_id.clone(),
        minter: info.sender.clone(),
        uri: uri.clone(),
        data: data_str,
    };

    // Create transfer event
    let transfer_event = NFTEvent::Transferred {
        class_id,
        nft_id,
        from: env.contract.address.clone(),
        to: info.sender,
    };

    // Return both messages and events
    Ok(Response::new()
        .add_message(CosmosMsg::Custom(CoreumMsg::AssetNFT(mint_msg)))
        .add_message(CosmosMsg::Custom(CoreumMsg::NFT(send_msg)))
        .add_event(mint_event.into_event())
        .add_event(transfer_event.into_event()))
}