use cosmwasm_std::{DepsMut, Env, MessageInfo, Response, QueryRequest, StdError};
use coreum_wasm_sdk::{
    nft::{Query as CoreumNFTQuery, OwnerResponse},
    core::{CoreumMsg, CoreumQueries},
};

use crate::{
    error::ContractError,
    state::{
        listings::{Listing, ListingStatus, save_listing},
        nfts::nft_exists,
    },
    events::nft::NFTEvent,
};

const COREUM_DECIMALS: u32 = 6;

fn convert_to_smallest_unit(price: &str) -> Result<String, ContractError> {
    // Check if price contains decimal point
    if !price.contains('.') {
        return Err(ContractError::Std(StdError::generic_err(
            "Price must include decimal point (e.g., '0.000003')"
        )));
    }

    // Split into integer and decimal parts
    let parts: Vec<&str> = price.split('.').collect();
    if parts.len() != 2 {
        return Err(ContractError::Std(StdError::generic_err(
            "Invalid price format. Must have exactly one decimal point"
        )));
    }

    // Validate that all characters are digits
    if !parts[0].chars().all(|c| c.is_digit(10)) || !parts[1].chars().all(|c| c.is_digit(10)) {
        return Err(ContractError::Std(StdError::generic_err(
            "Price must contain only digits and decimal point"
        )));
    }

    // Check if decimal part has more than 6 places
    if parts[1].len() > COREUM_DECIMALS as usize {
        return Err(ContractError::Std(StdError::generic_err(
            "Price cannot have more than 6 decimal places"
        )));
    }

    // Convert to smallest unit
    let integer_part = parts[0].parse::<u128>().unwrap_or(0);
    let decimal_part = parts[1].parse::<u128>().unwrap_or(0);
    let decimal_places = parts[1].len();
    
    let multiplier = 10u128.pow((COREUM_DECIMALS - decimal_places as u32) as u32);
    let smallest_unit = (integer_part * 10u128.pow(COREUM_DECIMALS)) + (decimal_part * multiplier);

    Ok(smallest_unit.to_string())
}

/// Creates a new marketplace listing for an NFT. Requires the user to be the owner.
pub fn execute(
    deps: DepsMut<CoreumQueries>,
    env: Env,
    info: MessageInfo,
    class_id: String,
    nft_id: String,
    price: String,
) -> Result<Response<CoreumMsg>, ContractError> {
    // Validate inputs
    if class_id.is_empty() || nft_id.is_empty() {
        return Err(ContractError::Std(StdError::generic_err("Invalid class_id or nft_id")));
    }

    if price.is_empty() {
        return Err(ContractError::Std(StdError::generic_err("Price cannot be empty")));
    }

    // Convert price to smallest unit
    let smallest_unit_price = convert_to_smallest_unit(&price)?;

    // Check if NFT exists in our contract state
    if !nft_exists(deps.storage, &class_id, &nft_id)? {
        return Err(ContractError::NFTNotFound {});
    }

    // Query Coreum to verify ownership
    let query = CoreumNFTQuery::Owner {
        class_id: class_id.clone(),
        id: nft_id.clone(),
    };
    let owner_response: OwnerResponse = deps.querier.query(&QueryRequest::Custom(CoreumQueries::NFT(query)))
        .map_err(|e| ContractError::Std(StdError::generic_err(format!("Failed to query NFT owner: {}", e))))?;

    // Verify the sender is the owner
    if owner_response.owner != info.sender.to_string() {
        return Err(ContractError::Unauthorized {});
    }

    // Create the listing
    let listing = Listing {
        class_id: class_id.clone(),
        nft_id: nft_id.clone(),
        seller: info.sender.clone(),
        price: smallest_unit_price,
        listed_at: env.block.time.seconds(),
        status: ListingStatus::Pending,
        transfer_required: true,
    };

    // Save the listing
    save_listing(deps.storage, &listing)?;

    // Create listing event
    let listing_event = NFTEvent::Listed {
        class_id: class_id.clone(),
        nft_id: nft_id.clone(),
        seller: info.sender.clone(),
        price: listing.price.clone(),
    };

    // Return only the event - the actual transfer will be handled by the user
    Ok(Response::new()
        .add_event(listing_event.into_event())
        .add_attribute("action", "nft_listed")
        .add_attribute("transfer_required", "true")
        .add_attribute("contract_address", env.contract.address.to_string()))
} 