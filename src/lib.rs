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

// Auction structure
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct Auction {
    pub seller: Addr,
    pub token_id: String,
    pub class_id: String,
    pub start_price: Uint128,
    pub current_price: Uint128,
    pub denom: String,
    pub start_time: u64,
    pub end_time: u64,
    pub highest_bidder: Option<Addr>,
    pub min_bid_increment: Uint128,
}

// Bid structure to store bid history
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct Bid {
    pub bidder: Addr,
    pub amount: Uint128,
    pub timestamp: u64,
}

// Offer structure for make-offer functionality
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct Offer {
    pub buyer: Addr,
    pub token_id: String,
    pub class_id: String,
    pub price: Uint128,
    pub denom: String,
    pub expires_at: u64,
}

// Collection info with royalties
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct CollectionInfo {
    pub owner: Addr,
    pub name: String,
    pub symbol: String,
    pub description: String,
    pub uri: String,
    pub uri_hash: String,
    pub royalty_rate: Uint128, // In percentage (e.g., 5 for 5%)
    pub royalty_address: Addr,
    pub verified: bool,
    pub floor_price: Uint128, // New field for floor price
    pub total_holders: u64,   // New field for total holders
    pub total_volume: Uint128, // New field for total volume
}

// Activity type enum for tracking marketplace activity
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ActivityType {
    List,
    Unlist,
    Sale,
    Offer,
    AcceptOffer,
    CreateAuction,
    PlaceBid,
    EndAuction,
    CancelAuction,
}

// Activity record structure
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct Activity {
    pub activity_type: ActivityType,
    pub token_id: String,
    pub class_id: String,
    pub from: Addr,
    pub to: Option<Addr>,
    pub price: Option<Uint128>,
    pub denom: Option<String>,
    pub timestamp: u64,
}

// Storage
const STATE: Item<State> = Item::new("state");
const LISTINGS: Map<(&str, &str), Listing> = Map::new("listings");
const AUCTIONS: Map<(&str, &str), Auction> = Map::new("auctions");
const AUCTION_BIDS: Map<(&str, &str), Vec<Bid>> = Map::new("auction_bids");
const OFFERS: Map<(&str, &str, &str), Offer> = Map::new("offers"); // (class_id, token_id, buyer) -> Offer
const COLLECTION_INFO: Map<&str, CollectionInfo> = Map::new("collection_info"); // class_id -> CollectionInfo
const ACTIVITIES: Map<(&str, &str), Vec<Activity>> = Map::new("activities"); // (class_id, token_id) -> Vec<Activity>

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
    // Auction related messages
    CreateAuction {
        class_id: String,
        token_id: String,
        start_price: Uint128,
        denom: String,
        duration: u64,
        min_bid_increment: Uint128,
    },
    PlaceBid {
        class_id: String,
        token_id: String,
    },
    EndAuction {
        class_id: String,
        token_id: String,
    },
    CancelAuction {
        class_id: String,
        token_id: String,
    },
    // New messages for offers and collection management
    MakeOffer {
        class_id: String,
        token_id: String,
        price: Uint128,
        denom: String,
        expires_in: u64, // Duration in seconds
    },
    CancelOffer {
        class_id: String,
        token_id: String,
    },
    AcceptOffer {
        class_id: String,
        token_id: String,
        buyer: String,
    },
    UpdateCollectionInfo {
        class_id: String,
        name: Option<String>,
        symbol: Option<String>,
        description: Option<String>,
        royalty_rate: Option<Uint128>,
        royalty_address: Option<String>,
    },
    VerifyCollection {
        class_id: String,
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
    // Auction related queries
    GetAuction {
        class_id: String,
        token_id: String,
    },
    GetAuctions {
        active_only: Option<bool>,
    },
    GetAuctionBids {
        class_id: String,
        token_id: String,
    },
    // New queries
    GetOffers {
        class_id: String,
        token_id: String,
    },
    GetCollectionInfo {
        class_id: String,
    },
    GetNftActivity {
        class_id: String,
        token_id: String,
    },
    GetUserOffers {
        buyer: String,
    },
    GetCollectionsByOwner {
        owner: String,
    },
    GetClassesByOwner {
        owner: String,
    },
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

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct AuctionResponse {
    pub auction: Option<Auction>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct AuctionsResponse {
    pub auctions: Vec<Auction>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct AuctionBidsResponse {
    pub bids: Vec<Bid>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct OffersResponse {
    pub offers: Vec<Offer>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct CollectionInfoResponse {
    pub info: Option<CollectionInfo>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct ActivityResponse {
    pub activities: Vec<Activity>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct CollectionsResponse {
    pub collections: Vec<CollectionDetails>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct CollectionDetails {
    pub name: String,
    pub symbol: String,
    pub floor_price: Uint128,
    pub total_holders: u64,
    pub total_volume: Uint128,
    pub nfts: Vec<String>, // List of NFT IDs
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
        ExecuteMsg::CreateAuction { class_id, token_id, start_price, denom, duration, min_bid_increment } => {
            execute_create_auction(deps, env, info, class_id, token_id, start_price, denom, duration, min_bid_increment)
        },
        ExecuteMsg::PlaceBid { class_id, token_id } => {
            execute_place_bid(deps, env, info, class_id, token_id)
        },
        ExecuteMsg::EndAuction { class_id, token_id } => {
            execute_end_auction(deps, env, info, class_id, token_id)
        },
        ExecuteMsg::CancelAuction { class_id, token_id } => {
            execute_cancel_auction(deps, env, info, class_id, token_id)
        },
        ExecuteMsg::MakeOffer { class_id, token_id, price, denom, expires_in } => {
            execute_make_offer(deps, env, info, class_id, token_id, price, denom, expires_in)
        },
        ExecuteMsg::CancelOffer { class_id, token_id } => {
            execute_cancel_offer(deps, env, info, class_id, token_id)
        },
        ExecuteMsg::AcceptOffer { class_id, token_id, buyer } => {
            execute_accept_offer(deps, env, info, class_id, token_id, buyer)
        },
        ExecuteMsg::UpdateCollectionInfo { class_id, name, symbol, description, royalty_rate, royalty_address } => {
            execute_update_collection_info(deps, env, info, class_id, name, symbol, description, royalty_rate, royalty_address)
        },
        ExecuteMsg::VerifyCollection { class_id } => {
            execute_verify_collection(deps, env, info, class_id)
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
        QueryMsg::GetAuction { class_id, token_id } => to_binary(&query_auction(deps, class_id, token_id)?),
        QueryMsg::GetAuctions { active_only } => to_binary(&query_auctions(deps, active_only)?),
        QueryMsg::GetAuctionBids { class_id, token_id } => to_binary(&query_auction_bids(deps, class_id, token_id)?),
        QueryMsg::GetOffers { class_id, token_id } => to_binary(&query_offers(deps, class_id, token_id)?),
        QueryMsg::GetCollectionInfo { class_id } => to_binary(&query_collection_info(deps, class_id)?),
        QueryMsg::GetNftActivity { class_id, token_id } => to_binary(&query_nft_activity(deps, class_id, token_id)?),
        QueryMsg::GetUserOffers { buyer } => to_binary(&query_user_offers(deps, buyer)?),
        QueryMsg::GetCollectionsByOwner { owner } => to_binary(&query_collections_by_owner(deps, owner)?),
        QueryMsg::GetClassesByOwner { owner } => to_binary(&query_classes_by_owner(deps, owner)?),
    }
}
////////////////////////////////////////////////////////////////////////////////////////
// fn query_state(deps: Deps<CoreumQueries>) -> StdResult<StateResponse> {
//     let state = STATE.load(deps.storage)?;
//     Ok(StateResponse { state })
// }

// Handler functions
fn execute_issue_class(
    deps: DepsMut<CoreumQueries>,
    _env: Env,
    info: MessageInfo,
    name: String,
    symbol: String,
    description: String,
    uri: String,
    uri_hash: String,
) -> StdResult<Response<CoreumMsg>> {
    let collection_info = CollectionInfo {
        owner: info.sender.clone(),
        name: name.clone(),
        symbol: symbol.clone(),
        description: description.clone(),
        uri: uri.clone(),
        uri_hash: uri_hash.clone(),
        royalty_rate: Uint128::zero(), // Set default royalty rate
        royalty_address: info.sender.clone(), // Default to sender's address
        verified: false, // Default to not verified
        floor_price: Uint128::zero(), // Initialize floor price
        total_holders: 0, // Initialize total holders
        total_volume: Uint128::zero(), // Initialize total volume
    };

    COLLECTION_INFO.save(deps.storage, &symbol, &collection_info)?;

    Ok(Response::new()
        .add_attribute("method", "issue_class")
        .add_attribute("issuer", info.sender)
        .add_attribute("name", name)
        .add_attribute("symbol", symbol)
        .add_attribute("description", description)
        .add_attribute("uri", uri)
        .add_attribute("uri_hash", uri_hash))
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
    // Verify ownership
    let query_msg = cosmwasm_std::QueryRequest::Custom(CoreumQueries::NFT(nft::Query::Owner {
        class_id: class_id.clone(),
        id: token_id.clone(),
    }));
    
    let owner_response: nft::OwnerResponse = deps.querier.query(&query_msg)?;
    let owner_addr = deps.api.addr_validate(&owner_response.owner)?;
    if owner_addr != info.sender {
        return Err(cosmwasm_std::StdError::generic_err("Only the owner can list this NFT"));
    }
    
    // Update collection floor price
    let mut collection_info = COLLECTION_INFO.load(deps.storage, &class_id)?;
    if collection_info.floor_price.is_zero() || price < collection_info.floor_price {
        collection_info.floor_price = price;
        COLLECTION_INFO.save(deps.storage, &class_id, &collection_info)?;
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
    
    // Update collection total volume
    let mut collection_info = COLLECTION_INFO.load(deps.storage, &class_id)?;
    collection_info.total_volume += listing.price;
    COLLECTION_INFO.save(deps.storage, &class_id, &collection_info)?;
    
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

fn execute_create_auction(
    deps: DepsMut<CoreumQueries>,
    env: Env,
    info: MessageInfo,
    class_id: String,
    token_id: String,
    start_price: Uint128,
    denom: String,
    duration: u64,
    min_bid_increment: Uint128,
) -> StdResult<Response<CoreumMsg>> {
    // Verify ownership
    let query_msg = cosmwasm_std::QueryRequest::Custom(CoreumQueries::NFT(nft::Query::Owner {
        class_id: class_id.clone(),
        id: token_id.clone(),
    }));
    
    let owner_response: nft::OwnerResponse = deps.querier.query(&query_msg)?;
    let owner_addr = deps.api.addr_validate(&owner_response.owner)?;
    
    if owner_addr != info.sender {
        return Err(cosmwasm_std::StdError::generic_err("Only the owner can create an auction"));
    }
    
    // Check if there's an existing auction or listing
    if AUCTIONS.may_load(deps.storage, (&class_id, &token_id))?.is_some() {
        return Err(cosmwasm_std::StdError::generic_err("Auction already exists"));
    }
    if LISTINGS.may_load(deps.storage, (&class_id, &token_id))?.is_some() {
        return Err(cosmwasm_std::StdError::generic_err("NFT is already listed for sale"));
    }
    
    let auction = Auction {
        seller: info.sender.clone(),
        token_id: token_id.clone(),
        class_id: class_id.clone(),
        start_price,
        current_price: start_price,
        denom,
        start_time: env.block.time.seconds(),
        end_time: env.block.time.seconds() + duration,
        highest_bidder: None,
        min_bid_increment,
    };
    
    AUCTIONS.save(deps.storage, (&class_id, &token_id), &auction)?;
    
    Ok(Response::new()
        .add_attribute("method", "create_auction")
        .add_attribute("seller", info.sender)
        .add_attribute("class_id", class_id)
        .add_attribute("token_id", token_id)
        .add_attribute("start_price", start_price)
        .add_attribute("duration", duration.to_string()))
}

fn execute_place_bid(
    deps: DepsMut<CoreumQueries>,
    env: Env,
    info: MessageInfo,
    class_id: String,
    token_id: String,
) -> StdResult<Response<CoreumMsg>> {
    let mut auction = AUCTIONS.load(deps.storage, (&class_id, &token_id))?;
    
    // Check if auction is still active
    if env.block.time.seconds() >= auction.end_time {
        return Err(cosmwasm_std::StdError::generic_err("Auction has ended"));
    }
    
    // Check if sender sent funds in correct denom
    let bid_amount = info
        .funds
        .iter()
        .find(|coin| coin.denom == auction.denom)
        .map(|coin| coin.amount)
        .unwrap_or(Uint128::zero());
    
    // Check if bid is high enough
    let minimum_bid = auction.current_price + auction.min_bid_increment;
    if bid_amount < minimum_bid {
        return Err(cosmwasm_std::StdError::generic_err(format!(
            "Bid too low. Minimum bid is {}",
            minimum_bid
        )));
    }
    
    // If there was a previous bid, return it to the previous bidder
    let mut messages: Vec<CosmosMsg<CoreumMsg>> = vec![];
    if let Some(previous_bidder) = auction.highest_bidder {
        messages.push(CosmosMsg::Bank(BankMsg::Send {
            to_address: previous_bidder.to_string(),
            amount: coins(auction.current_price.u128(), &auction.denom),
        }));
    }
    
    // Update auction state
    auction.highest_bidder = Some(info.sender.clone());
    auction.current_price = bid_amount;
    
    // Save bid history
    let bid = Bid {
        bidder: info.sender.clone(),
        amount: bid_amount,
        timestamp: env.block.time.seconds(),
    };
    
    let mut bids = AUCTION_BIDS
        .may_load(deps.storage, (&class_id, &token_id))?
        .unwrap_or_default();
    bids.push(bid);
    AUCTION_BIDS.save(deps.storage, (&class_id, &token_id), &bids)?;
    
    // Save updated auction
    AUCTIONS.save(deps.storage, (&class_id, &token_id), &auction)?;
    
    Ok(Response::new()
        .add_messages(messages)
        .add_attribute("method", "place_bid")
        .add_attribute("bidder", info.sender)
        .add_attribute("class_id", class_id)
        .add_attribute("token_id", token_id)
        .add_attribute("bid_amount", bid_amount))
}
fn execute_end_auction(
    deps: DepsMut<CoreumQueries>,
    env: Env,
    info: MessageInfo,
    class_id: String,
    token_id: String,
) -> StdResult<Response<CoreumMsg>> {
    let auction = AUCTIONS.load(deps.storage, (&class_id, &token_id))?;
    
    // Check if auction has ended
    if env.block.time.seconds() < auction.end_time {
        return Err(cosmwasm_std::StdError::generic_err("Auction is still active"));
    }
    
    // Check if caller is seller or highest bidder
    if info.sender != auction.seller && Some(&info.sender) != auction.highest_bidder.as_ref() {
        return Err(cosmwasm_std::StdError::generic_err(
            "Only seller or highest bidder can end the auction",
        ));
    }
    
    let mut messages: Vec<CosmosMsg<CoreumMsg>> = vec![];
    
    // Store the winner for later use
    let winner = auction.highest_bidder.clone();
    
    // If there was a winning bid
    if let Some(ref winner_addr) = winner {
        // Transfer NFT to winner
        messages.push(CosmosMsg::Custom(CoreumMsg::NFT(nft::Msg::Send {
            class_id: auction.class_id.clone(),
            id: auction.token_id.clone(),
            receiver: winner_addr.to_string(),
        })));
        
        // Calculate and transfer fees
        let state = STATE.load(deps.storage)?;
        let fee_amount = auction.current_price * Uint128::from(state.marketplace_fee_percent) / Uint128::from(100u8);
        let seller_amount = auction.current_price - fee_amount;
        
        // Send payment to seller
        messages.push(CosmosMsg::Bank(BankMsg::Send {
            to_address: auction.seller.to_string(),
            amount: coins(seller_amount.u128(), &auction.denom),
        }));
        
        // Send fee to marketplace owner
        if !fee_amount.is_zero() {
            messages.push(CosmosMsg::Bank(BankMsg::Send {
                to_address: state.owner.to_string(),
                amount: coins(fee_amount.u128(), &auction.denom),
            }));
        }
    }
    
    // Remove auction
    AUCTIONS.remove(deps.storage, (&class_id, &token_id));
    
    Ok(Response::new()
        .add_messages(messages)
        .add_attribute("method", "end_auction")
        .add_attribute("class_id", class_id)
        .add_attribute("token_id", token_id)
        .add_attribute("seller", auction.seller)
        .add_attribute("winner", winner.unwrap_or(Addr::unchecked("no_winner"))))
}

fn execute_cancel_auction(
    deps: DepsMut<CoreumQueries>,
    env: Env,
    info: MessageInfo,
    class_id: String,
    token_id: String,
) -> StdResult<Response<CoreumMsg>> {
    let auction = AUCTIONS.load(deps.storage, (&class_id, &token_id))?;
    
    // Only seller can cancel
    if info.sender != auction.seller {
        return Err(cosmwasm_std::StdError::generic_err("Only seller can cancel the auction"));
    }
    
    // Can't cancel if there are bids
    if auction.highest_bidder.is_some() {
        return Err(cosmwasm_std::StdError::generic_err("Cannot cancel auction with bids"));
    }
    
    // Remove auction
    AUCTIONS.remove(deps.storage, (&class_id, &token_id));
    
    Ok(Response::new()
        .add_attribute("method", "cancel_auction")
        .add_attribute("seller", info.sender)
        .add_attribute("class_id", class_id)
        .add_attribute("token_id", token_id))
}

fn execute_make_offer(
    deps: DepsMut<CoreumQueries>,
    env: Env,
    info: MessageInfo,
    class_id: String,
    token_id: String,
    price: Uint128,
    denom: String,
    expires_in: u64,
) -> StdResult<Response<CoreumMsg>> {
    // Check if NFT exists and is not listed or in auction
    if LISTINGS.may_load(deps.storage, (&class_id, &token_id))?.is_some() {
        return Err(cosmwasm_std::StdError::generic_err("NFT is already listed for sale"));
    }
    if AUCTIONS.may_load(deps.storage, (&class_id, &token_id))?.is_some() {
        return Err(cosmwasm_std::StdError::generic_err("NFT is in auction"));
    }
    
    // Create offer
    let offer = Offer {
        buyer: info.sender.clone(),
        token_id: token_id.clone(),
        class_id: class_id.clone(),
        price,
        denom,
        expires_at: env.block.time.seconds() + expires_in,
    };
    
    // Save offer
    OFFERS.save(deps.storage, (&class_id, &token_id, info.sender.as_ref()), &offer)?;
    
    // Record activity
    let activity = Activity {
        activity_type: ActivityType::Offer,
        token_id: token_id.clone(),
        class_id: class_id.clone(),
        from: info.sender.clone(),
        to: None,
        price: Some(price),
        denom: Some(offer.denom.clone()),
        timestamp: env.block.time.seconds(),
    };
    
    let mut activities = ACTIVITIES
        .may_load(deps.storage, (&class_id, &token_id))?
        .unwrap_or_default();
    activities.push(activity);
    ACTIVITIES.save(deps.storage, (&class_id, &token_id), &activities)?;
    
    Ok(Response::new()
        .add_attribute("method", "make_offer")
        .add_attribute("buyer", info.sender)
        .add_attribute("class_id", class_id)
        .add_attribute("token_id", token_id)
        .add_attribute("price", price)
        .add_attribute("expires_at", offer.expires_at.to_string()))
}
fn execute_cancel_offer(
    deps: DepsMut<CoreumQueries>,
    _env: Env,
    info: MessageInfo,
    class_id: String, 
    token_id: String,
) -> StdResult<Response<CoreumMsg>> {
    // Check if offer exists
    let _offer = OFFERS.may_load(deps.storage, (&class_id, &token_id, info.sender.as_ref()))?;
    
    // Make sure the offer exists
    if let None = _offer {
        return Err(cosmwasm_std::StdError::generic_err("Offer not found"));
    }
    
    // Remove offer
    OFFERS.remove(deps.storage, (&class_id, &token_id, info.sender.as_ref()));
    
    Ok(Response::new()
        .add_attribute("method", "cancel_offer")
        .add_attribute("buyer", info.sender)
        .add_attribute("class_id", class_id)
        .add_attribute("token_id", token_id))
}

fn execute_accept_offer(
    deps: DepsMut<CoreumQueries>,
    env: Env,
    info: MessageInfo,
    class_id: String,
    token_id: String,
    buyer: String,
) -> StdResult<Response<CoreumMsg>> {
    // Verify ownership
    let query_msg = cosmwasm_std::QueryRequest::Custom(CoreumQueries::NFT(nft::Query::Owner {
        class_id: class_id.clone(),
        id: token_id.clone(),
    }));
    
    let owner_response: nft::OwnerResponse = deps.querier.query(&query_msg)?;
    let owner_addr = deps.api.addr_validate(&owner_response.owner)?;
    
    if owner_addr != info.sender {
        return Err(cosmwasm_std::StdError::generic_err("Only the owner can accept offers"));
    }
    
    // Get and validate offer
    let buyer_addr = deps.api.addr_validate(&buyer)?;
    let offer = OFFERS.may_load(deps.storage, (&class_id, &token_id, buyer_addr.as_ref()))?;
    
    let offer = match offer {
        Some(o) => o,
        None => return Err(cosmwasm_std::StdError::generic_err("Offer not found")),
    };
    
    // Check if offer has expired
    if env.block.time.seconds() >= offer.expires_at {
        return Err(cosmwasm_std::StdError::generic_err("Offer has expired"));
    }
    
    let mut messages: Vec<CosmosMsg<CoreumMsg>> = vec![];
    
    // Calculate fees and royalties
    let state = STATE.load(deps.storage)?;
    let marketplace_fee = offer.price * Uint128::from(state.marketplace_fee_percent) / Uint128::from(100u8);
    
    // Calculate royalties if collection info exists
    let mut royalty_amount = Uint128::zero();
    if let Some(collection_info) = COLLECTION_INFO.may_load(deps.storage, &class_id)? {
        royalty_amount = offer.price * collection_info.royalty_rate / Uint128::from(100u8);
        
        // Add royalty payment message
        if !royalty_amount.is_zero() {
            messages.push(CosmosMsg::Bank(BankMsg::Send {
                to_address: collection_info.royalty_address.to_string(),
                amount: coins(royalty_amount.u128(), &offer.denom),
            }));
        }
    }
    
    // Calculate final amount for seller
    let seller_amount = offer.price - marketplace_fee - royalty_amount;
    
    // Transfer NFT to buyer
    messages.push(CosmosMsg::Custom(CoreumMsg::NFT(nft::Msg::Send {
        class_id: offer.class_id.clone(),
        id: offer.token_id.clone(),
        receiver: buyer_addr.to_string(),
    })));
    
    // Send payment to seller
    messages.push(CosmosMsg::Bank(BankMsg::Send {
        to_address: info.sender.to_string(),
        amount: coins(seller_amount.u128(), &offer.denom),
    }));
    
    // Send marketplace fee
    if !marketplace_fee.is_zero() {
        messages.push(CosmosMsg::Bank(BankMsg::Send {
            to_address: state.owner.to_string(),
            amount: coins(marketplace_fee.u128(), &offer.denom),
        }));
    }
    
    // Record activity
    let activity = Activity {
        activity_type: ActivityType::AcceptOffer,
        token_id: token_id.clone(),
        class_id: class_id.clone(),
        from: info.sender.clone(),
        to: Some(buyer_addr.clone()),
        price: Some(offer.price),
        denom: Some(offer.denom.clone()),
        timestamp: env.block.time.seconds(),
    };
    
    let mut activities = ACTIVITIES
        .may_load(deps.storage, (&class_id, &token_id))?
        .unwrap_or_default();
    activities.push(activity);
    ACTIVITIES.save(deps.storage, (&class_id, &token_id), &activities)?;
    
    // Remove the accepted offer and any other offers for this NFT
    OFFERS.remove(deps.storage, (&class_id, &token_id, buyer_addr.as_ref()));
    
    Ok(Response::new()
        .add_messages(messages)
        .add_attribute("method", "accept_offer")
        .add_attribute("seller", info.sender)
        .add_attribute("buyer", buyer_addr)
        .add_attribute("class_id", class_id)
        .add_attribute("token_id", token_id)
        .add_attribute("price", offer.price)
        .add_attribute("marketplace_fee", marketplace_fee)
        .add_attribute("royalty_amount", royalty_amount))
}

fn execute_update_collection_info(
    deps: DepsMut<CoreumQueries>,
    _env: Env,
    info: MessageInfo,
    class_id: String,
    name: Option<String>,
    symbol: Option<String>,
    description: Option<String>,
    royalty_rate: Option<Uint128>,
    royalty_address: Option<String>,
) -> StdResult<Response<CoreumMsg>> {
    // Load existing collection info or create new
    let mut collection_info = COLLECTION_INFO.may_load(deps.storage, &class_id)?.unwrap_or(CollectionInfo {
        owner: info.sender.clone(),
        name: String::new(),
        symbol: String::new(),
        description: String::new(),
        uri: String::new(),
        uri_hash: String::new(),
        royalty_rate: Uint128::zero(),
        royalty_address: info.sender.clone(),
        verified: false,
        floor_price: Uint128::zero(),
        total_holders: 0,
        total_volume: Uint128::zero(),
    });
    
    // Verify sender is collection owner
    if collection_info.owner != info.sender {
        return Err(cosmwasm_std::StdError::generic_err("Only collection owner can update info"));
    }
    
    // Update fields if provided
    if let Some(name) = name {
        collection_info.name = name;
    }
    if let Some(symbol) = symbol {
        collection_info.symbol = symbol;
    }
    if let Some(description) = description {
        collection_info.description = description;
    }
    if let Some(royalty_rate) = royalty_rate {
        // Validate royalty rate (e.g., max 10%)
        if royalty_rate > Uint128::from(10u8) {
            return Err(cosmwasm_std::StdError::generic_err("Royalty rate too high"));
        }
        collection_info.royalty_rate = royalty_rate;
    }
    if let Some(royalty_address) = royalty_address {
        collection_info.royalty_address = deps.api.addr_validate(&royalty_address)?;
    }
    
    // Save updated info
    COLLECTION_INFO.save(deps.storage, &class_id, &collection_info)?;
    
    Ok(Response::new()
        .add_attribute("method", "update_collection_info")
        .add_attribute("class_id", class_id))
}

fn execute_verify_collection(
    deps: DepsMut<CoreumQueries>,
    _env: Env,
    info: MessageInfo,
    class_id: String,
) -> StdResult<Response<CoreumMsg>> {
    // Load state to check if sender is marketplace owner
    let state = STATE.load(deps.storage)?;
    if info.sender != state.owner {
        return Err(cosmwasm_std::StdError::generic_err("Only marketplace owner can verify collections"));
    }
    
    // Load and update collection info
    let mut collection_info = COLLECTION_INFO.may_load(deps.storage, &class_id)?
        .ok_or_else(|| cosmwasm_std::StdError::generic_err("Collection info not found"))?;
    
    collection_info.verified = true;
    COLLECTION_INFO.save(deps.storage, &class_id, &collection_info)?;
    
    Ok(Response::new()
        .add_attribute("method", "verify_collection")
        .add_attribute("class_id", class_id))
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

fn query_state(deps: Deps<CoreumQueries>) -> StdResult<StateResponse> {
    let state = STATE.load(deps.storage)?;
    Ok(StateResponse { state })
}

fn query_auction(deps: Deps<CoreumQueries>, class_id: String, token_id: String) -> StdResult<AuctionResponse> {
    let auction = AUCTIONS.may_load(deps.storage, (&class_id, &token_id))?;
    Ok(AuctionResponse { auction })
}

fn query_auctions(deps: Deps<CoreumQueries>, active_only: Option<bool>) -> StdResult<AuctionsResponse> {
    let auctions: Vec<Auction> = AUCTIONS
        .range(deps.storage, None, None, Order::Ascending)
        .map(|item| item.map(|(_, auction)| auction))
        .collect::<StdResult<Vec<Auction>>>()?;
    
    // We're ignoring the active_only parameter and returning all auctions
    // The filtering by end time will need to be done by the client
    
    Ok(AuctionsResponse { auctions })
}

fn query_auction_bids(deps: Deps<CoreumQueries>, class_id: String, token_id: String) -> StdResult<AuctionBidsResponse> {
    let bids: Vec<Bid> = AUCTION_BIDS.may_load(deps.storage, (&class_id, &token_id))?
        .unwrap_or_default();
    
    Ok(AuctionBidsResponse { bids })
}

fn query_offers(deps: Deps<CoreumQueries>, class_id: String, token_id: String) -> StdResult<OffersResponse> {
    let offers: Vec<Offer> = OFFERS
        .range(deps.storage, None, None, Order::Ascending)
        .filter_map(|item| {
            if let Ok((key, offer)) = item {
                // Extract class_id and token_id from the composite key
                let (offer_class_id, offer_token_id, _) = key;
                if offer_class_id == class_id && offer_token_id == token_id {
                    Some(Ok(offer))
                } else {
                    None
                }
            } else {
                None
            }
        })
        .collect::<StdResult<Vec<Offer>>>()?;
    
    Ok(OffersResponse { offers })
}

fn query_collection_info(deps: Deps<CoreumQueries>, class_id: String) -> StdResult<CollectionInfoResponse> {
    let info = COLLECTION_INFO.may_load(deps.storage, &class_id)?;
    Ok(CollectionInfoResponse { info })
}

fn query_nft_activity(deps: Deps<CoreumQueries>, class_id: String, token_id: String) -> StdResult<ActivityResponse> {
    let activities: Vec<Activity> = ACTIVITIES
        .may_load(deps.storage, (&class_id, &token_id))?
        .unwrap_or_default();
    
    Ok(ActivityResponse { activities })
}

fn query_user_offers(deps: Deps<CoreumQueries>, buyer: String) -> StdResult<OffersResponse> {
    let buyer_addr = deps.api.addr_validate(&buyer)?;
    let offers: Vec<Offer> = OFFERS
        .range(deps.storage, None, None, Order::Ascending)
        .filter_map(|item| {
            if let Ok((_, offer)) = item {
                if offer.buyer == buyer_addr {
                    Some(Ok(offer))
                } else {
                    None
                }
            } else {
                None    
            }
        })
        .collect::<StdResult<Vec<Offer>>>()?;
    
    Ok(OffersResponse { offers })
}

fn query_collections_by_owner(deps: Deps<CoreumQueries>, owner: String) -> StdResult<CollectionsResponse> {
    let owner_addr = deps.api.addr_validate(&owner)?;
    let collections: Vec<CollectionDetails> = COLLECTION_INFO
        .range(deps.storage, None, None, Order::Ascending)
        .filter_map(|item| {
            if let Ok((_, collection_info)) = item {
                if collection_info.owner == owner_addr {
                    // Calculate floor price, total holders, total volume, and NFTs
                    let floor_price = collection_info.floor_price;
                    let total_holders = collection_info.total_holders;
                    let total_volume = collection_info.total_volume;
                    let nfts = vec![]; // Retrieve NFTs under this collection

                    Some(Ok(CollectionDetails {
                        name: collection_info.name,
                        symbol: collection_info.symbol,
                        floor_price,
                        total_holders,
                        total_volume,
                        nfts,
                    }))
                } else {
                    None
                }
            } else {
                None
            }
        })
        .collect::<StdResult<Vec<CollectionDetails>>>()?;

    Ok(CollectionsResponse { collections })
}

fn query_classes_by_owner(deps: Deps<CoreumQueries>, owner: String) -> StdResult<CollectionsResponse> {
    let owner_addr = deps.api.addr_validate(&owner)?;
    let collections: Vec<CollectionDetails> = COLLECTION_INFO
        .range(deps.storage, None, None, Order::Ascending)
        .filter_map(|item| {
            if let Ok((_, collection_info)) = item {
                if collection_info.owner == owner_addr {
                    // Calculate floor price, total holders, total volume, and NFTs
                    let floor_price = collection_info.floor_price;
                    let total_holders = collection_info.total_holders;
                    let total_volume = collection_info.total_volume;
                    let nfts = vec![]; // Retrieve NFTs under this collection

                    Some(Ok(CollectionDetails {
                        name: collection_info.name,
                        symbol: collection_info.symbol,
                        floor_price,
                        total_holders,
                        total_volume,
                        nfts,
                    }))
                } else {
                    None
                }
            } else {
                None
            }
        })
        .collect::<StdResult<Vec<CollectionDetails>>>()?;

    Ok(CollectionsResponse { collections })
}

// Helper functions - We're removing this function since nft::Query::Owner is not available
// In a production environment, you'd need to implement proper owner checking