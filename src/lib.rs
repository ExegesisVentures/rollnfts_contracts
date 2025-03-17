use cosmwasm_std::{
    to_binary, Binary, Deps, DepsMut, Env, MessageInfo, Response, StdResult,
    Uint128, CosmosMsg, Addr, entry_point, Order, BankMsg, coins,
};
use coreum_wasm_sdk::{
    core::{CoreumMsg, CoreumQueries},
    nft,
};
use cw_storage_plus::{Item, Map};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

// Contract state
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct State {
    pub owner: Addr,
    pub marketplace_fee_percent: u8,
}

// Listing structure
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct Listing {
    pub seller: Addr,
    pub token_id: String,
    pub class_id: String,
    pub price: Uint128,
    pub denom: String,
}

// Storage
const STATE: Item<State> = Item::new("state");
const LISTINGS: Map<(&str, &str), Listing> = Map::new("listings");

// Messages
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct InstantiateMsg {
    pub marketplace_fee_percent: u8,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ExecuteMsg {
    // Create a new NFT class
    IssueClass {
        name: String,
        symbol: String,
        description: String,
        uri: String,
        uri_hash: String,
    },
    // Mint a new NFT
    MintNft {
        class_id: String,
        name: String,
        description: String,
        uri: String,
        uri_hash: String,
        recipient: Option<String>,
    },
    // List an NFT for sale
    ListNft {
        class_id: String,
        token_id: String,
        price: Uint128,
        denom: String,
    },
    // Cancel a listing
    CancelListing {
        class_id: String,
        token_id: String,
    },
    // Buy an NFT
    BuyNft {
        class_id: String,
        token_id: String,
    },
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum QueryMsg {
    // Get all listings
    GetListings {},
    // Get a specific listing
    GetListing {
        class_id: String,
        token_id: String,
    },
    // Get marketplace state
    GetState {},
}

// Query responses
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct ListingsResponse {
    pub listings: Vec<Listing>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct ListingResponse {
    pub listing: Option<Listing>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct StateResponse {
    pub state: State,
}

// Contract entry points
#[entry_point]
pub fn instantiate(
    deps: DepsMut<CoreumQueries>,
    _env: Env,
    info: MessageInfo,
    msg: InstantiateMsg,
) -> StdResult<Response<CoreumMsg>> {
    // Validate marketplace fee is reasonable (e.g., not more than 20%)
    if msg.marketplace_fee_percent > 20 {
        return Err(cosmwasm_std::StdError::generic_err("Marketplace fee too high"));
    }
    
    let state = State {
        owner: info.sender.clone(),
        marketplace_fee_percent: msg.marketplace_fee_percent,
    };
    
    STATE.save(deps.storage, &state)?;
    
    Ok(Response::new()
        .add_attribute("method", "instantiate")
        .add_attribute("owner", info.sender)
        .add_attribute("marketplace_fee_percent", msg.marketplace_fee_percent.to_string()))
}

#[entry_point]
pub fn execute(
    deps: DepsMut<CoreumQueries>,
    env: Env,
    info: MessageInfo,
    msg: ExecuteMsg,
) -> StdResult<Response<CoreumMsg>> {
    match msg {
        ExecuteMsg::IssueClass { name, symbol, description, uri, uri_hash } => {
            execute_issue_class(deps, env, info, name, symbol, description, uri, uri_hash)
        },
        ExecuteMsg::MintNft { class_id, name, description, uri, uri_hash, recipient } => {
            execute_mint_nft(deps, env, info, class_id, name, description, uri, uri_hash, recipient)
        },
        ExecuteMsg::ListNft { class_id, token_id, price, denom } => {
            execute_list_nft(deps, env, info, class_id, token_id, price, denom)
        },
        ExecuteMsg::CancelListing { class_id, token_id } => {
            execute_cancel_listing(deps, env, info, class_id, token_id)
        },
        ExecuteMsg::BuyNft { class_id, token_id } => {
            execute_buy_nft(deps, env, info, class_id, token_id)
        },
    }
}

#[entry_point]
pub fn query(
    deps: Deps<CoreumQueries>,
    _env: Env,
    msg: QueryMsg,
) -> StdResult<Binary> {
    match msg {
        QueryMsg::GetListings {} => to_binary(&query_listings(deps)?),
        QueryMsg::GetListing { class_id, token_id } => to_binary(&query_listing(deps, class_id, token_id)?),
        QueryMsg::GetState {} => to_binary(&query_state(deps)?),
    }
}

fn query_state(deps: Deps<CoreumQueries>) -> StdResult<StateResponse> {
    let state = STATE.load(deps.storage)?;
    Ok(StateResponse { state })
}


// Handler functions
fn execute_issue_class(
    _deps: DepsMut<CoreumQueries>,
    _env: Env,
    info: MessageInfo,
    name: String,
    symbol: String,
    description: String,
    uri: String,
    uri_hash: String,
) -> StdResult<Response<CoreumMsg>> {
    // Use the coreum_wasm_sdk to issue a new NFT class
    let msg = CoreumMsg::AssetNFT(coreum_wasm_sdk::assetnft::Msg::IssueClass {
        name,
        symbol,
        description: Some(description),
        uri: Some(uri),
        uri_hash: Some(uri_hash),
        data: None,
        features: Some(vec![0, 1]), // 0 for Burnable, 1 for Transferable
        royalty_rate: Some("0.05".to_string()),
    });

    Ok(Response::new()
        .add_message(msg)
        .add_attribute("method", "issue_class")
        .add_attribute("issuer", info.sender))
}

fn execute_mint_nft(
    deps: DepsMut<CoreumQueries>,
    _env: Env,
    info: MessageInfo,
    class_id: String,
    name: String,
    description: String,
    uri: String,
    uri_hash: String,
    recipient: Option<String>,
) -> StdResult<Response<CoreumMsg>> {
    let recipient_addr = match recipient {
        Some(addr) => deps.api.addr_validate(&addr)?,
        None => info.sender.clone(),
    };
    
    // Create a token ID based on hash
    let token_id = format!("nft-{}", uri_hash.chars().take(8).collect::<String>());
    
    // According to the documentation, the Mint struct only has these fields
    let mint_msg = CoreumMsg::AssetNFT(coreum_wasm_sdk::assetnft::Msg::Mint {
        class_id: class_id.clone(),
        id: token_id.clone(),
        uri: Some(uri),
        uri_hash: Some(uri_hash),
        data: None,
    });
    
    // Create response with the mint message
    let mut response = Response::new()
        .add_message(mint_msg)
        .add_attribute("method", "mint_nft")
        .add_attribute("class_id", class_id.clone())
        .add_attribute("token_id", token_id.clone())
        .add_attribute("minter", info.sender.clone());
    
    // If recipient is not the sender, add a transfer message after minting
    if recipient_addr != info.sender {
        let transfer_msg = CoreumMsg::NFT(nft::Msg::Send {
            class_id,
            id: token_id,
            receiver: recipient_addr.to_string(),
        });
        response = response.add_message(transfer_msg);
    }
    
    response = response.add_attribute("recipient", recipient_addr);
    
    Ok(response)
}

// Fix the ownership check in list_nft
fn execute_list_nft(
    deps: DepsMut<CoreumQueries>,
    _env: Env,
    info: MessageInfo,
    class_id: String,
    token_id: String,
    price: Uint128,
    denom: String,
) -> StdResult<Response<CoreumMsg>> {
    // For owner verification, use a direct query to the chain
    let query_msg = cosmwasm_std::QueryRequest::Custom(CoreumQueries::NFT(nft::Query::Owner {
        class_id: class_id.clone(),
        id: token_id.clone(),
    }));
    
    let owner_response: nft::OwnerResponse = deps.querier.query(&query_msg)?;
    
    // Verify the sender is the owner
    let owner_addr = deps.api.addr_validate(&owner_response.owner)?;
    if owner_addr != info.sender {
        return Err(cosmwasm_std::StdError::generic_err("Only the owner can list this NFT"));
    }
    
    // Create a new listing
    let listing = Listing {
        seller: info.sender.clone(),
        token_id: token_id.clone(),
        class_id: class_id.clone(),
        price,
        denom,
    };
    
    // Save the listing
    LISTINGS.save(deps.storage, (&class_id, &token_id), &listing)?;
    
    Ok(Response::new()
        .add_attribute("method", "list_nft")
        .add_attribute("seller", info.sender)
        .add_attribute("class_id", class_id)
        .add_attribute("token_id", token_id)
        .add_attribute("price", price))
}



fn execute_cancel_listing(
    deps: DepsMut<CoreumQueries>,
    _env: Env,
    info: MessageInfo,
    class_id: String,
    token_id: String,
) -> StdResult<Response<CoreumMsg>> {
    // Check if the listing exists
    let listing = LISTINGS.may_load(deps.storage, (&class_id, &token_id))?;
    
    let listing = match listing {
        Some(l) => l,
        None => return Err(cosmwasm_std::StdError::generic_err("Listing not found")),
    };
    
    // Check if the sender is the seller
    if listing.seller != info.sender {
        return Err(cosmwasm_std::StdError::generic_err("Not the seller of this listing"));
    }
    
    // Remove the listing
    LISTINGS.remove(deps.storage, (&class_id, &token_id));
    
    Ok(Response::new()
        .add_attribute("method", "cancel_listing")
        .add_attribute("seller", info.sender)
        .add_attribute("class_id", class_id)
        .add_attribute("token_id", token_id))
}

fn execute_buy_nft(
    deps: DepsMut<CoreumQueries>,
    _env: Env,
    info: MessageInfo,
    class_id: String,
    token_id: String,
) -> StdResult<Response<CoreumMsg>> {
    // Get the listing
    let listing = LISTINGS.may_load(deps.storage, (&class_id, &token_id))?;
    
    let listing = match listing {
        Some(l) => l,
        None => return Err(cosmwasm_std::StdError::generic_err("Listing not found")),
    };
    
    // Check if the buyer sent enough funds in the correct denom
    let sent_amount = info
        .funds
        .iter()
        .find(|coin| coin.denom == listing.denom)
        .map(|coin| coin.amount)
        .unwrap_or(Uint128::zero());
    
    if sent_amount < listing.price {
        return Err(cosmwasm_std::StdError::generic_err(format!(
            "Insufficient funds sent. Expected {}, got {}",
            listing.price, sent_amount
        )));
    }
    
    // Load state for marketplace fee
    let state = STATE.load(deps.storage)?;
    
    // Calculate fee
    let fee_amount = listing.price * Uint128::from(state.marketplace_fee_percent) / Uint128::from(100u8);
    let seller_amount = listing.price - fee_amount;
    
    // Transfer NFT to buyer
    let transfer_msg = CoreumMsg::NFT(nft::Msg::Send {
        class_id: listing.class_id.clone(),
        id: listing.token_id.clone(),
        receiver: info.sender.to_string(),
    });
    
    // Send payment to seller (minus fee)
    let payment_msg = CosmosMsg::Bank(BankMsg::Send {
        to_address: listing.seller.to_string(),
        amount: coins(seller_amount.u128(), &listing.denom),
    });
    
    // Send fee to marketplace owner
    let fee_msg = CosmosMsg::Bank(BankMsg::Send {
        to_address: state.owner.to_string(),
        amount: coins(fee_amount.u128(), &listing.denom),
    });
    
    // Remove the listing
    LISTINGS.remove(deps.storage, (&class_id, &token_id));
    
    // Return response with messages and attributes
    let mut response = Response::new()
        .add_message(transfer_msg)
        .add_message(payment_msg)
        .add_attribute("method", "buy_nft")
        .add_attribute("buyer", info.sender)
        .add_attribute("seller", listing.seller)
        .add_attribute("class_id", listing.class_id)
        .add_attribute("token_id", listing.token_id)
        .add_attribute("price", listing.price)
        .add_attribute("fee", fee_amount);
    
    // Only add fee message if there's a fee
    if !fee_amount.is_zero() {
        response = response.add_message(fee_msg);
    }
    
    Ok(response)
}

// Query functions
fn query_listings(deps: Deps<CoreumQueries>) -> StdResult<ListingsResponse> {
    let listings: Vec<Listing> = LISTINGS
        .range(deps.storage, None, None, Order::Ascending)
        .map(|item| item.map(|(_k, v)| v))
        .collect::<StdResult<Vec<Listing>>>()?;
    
    Ok(ListingsResponse { listings })
}

fn query_listing(
    deps: Deps<CoreumQueries>,
    class_id: String,
    token_id: String,
) -> StdResult<ListingResponse> {
    let listing = LISTINGS.may_load(deps.storage, (&class_id, &token_id))?;
    Ok(ListingResponse { listing })
}


// Helper functions - We're removing this function since nft::Query::Owner is not available
// In a production environment, you'd need to implement proper owner checking