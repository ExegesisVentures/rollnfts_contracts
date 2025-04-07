use cosmwasm_std::{
    to_binary, Binary, Deps, DepsMut, Env, MessageInfo, Response, StdResult,
    Uint128, CosmosMsg, Addr, entry_point, Order, BankMsg, coins, Reply,
    StdError,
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

// Collection information
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct CollectionInfo {
    pub owner: Addr,
    pub name: String,
    pub symbol: String,
    pub description: String,
    pub uri: String,
    pub uri_hash: String,
    pub royalty_rate: Uint128,
    pub royalty_address: Addr,
    pub verified: bool,
    pub floor_price: Uint128,
    pub total_holders: u64,
    pub total_volume: Uint128,
    pub total_nfts: u64,
    pub average_price: Uint128,
    pub total_sales: u64,
    pub owners: Vec<Addr>,
    pub nfts: Vec<NftInfo>,
}

// NFT information with more details
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct NftInfo {
    pub class_id: String,
    pub token_id: String,
    pub owner: Addr,
    pub price: Option<Uint128>,
    pub denom: Option<String>,
    pub listed: bool,
    pub metadata_uri: Option<String>,
    pub metadata_hash: Option<String>,
}

// Temporary storage for class creation
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct ClassIssuanceInfo {
    pub owner: Addr,
    pub name: String,
    pub symbol: String,
    pub description: String,
    pub uri: String,
    pub uri_hash: String,
}

// Auction structure
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct Auction {
    pub seller: Addr,
    pub class_id: String,
    pub token_id: String,
    pub starting_price: Uint128,
    pub denom: String,
    pub end_time: u64,
    pub highest_bid: Option<Bid>,
}

// Bid structure
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct Bid {
    pub bidder: Addr,
    pub amount: Uint128,
}

// Storage
const STATE: Item<State> = Item::new("state");
const LISTINGS: Map<(&str, &str), Listing> = Map::new("listings");
const COLLECTION_INFO: Map<&str, CollectionInfo> = Map::new("collection_info");
const TEMP_CLASS_ISSUANCE: Item<ClassIssuanceInfo> = Item::new("temp_class_issuance");
const NFTS: Map<(&str, &str), NftInfo> = Map::new("nfts");
const COLLECTION_OWNERS: Map<(&str, &Addr), bool> = Map::new("collection_owners");
const AUCTIONS: Map<(&str, &str), Auction> = Map::new("auctions");

// Reply IDs
const ISSUE_CLASS_REPLY_ID: u64 = 1;

// Messages
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct InstantiateMsg {
    pub marketplace_fee_percent: u8,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ExecuteMsg {
    IssueClass {
        name: String,
        symbol: String,
        description: String,
        uri: String,
        uri_hash: String,
    },
    MintNft {
        class_id: String,
        name: String,
        description: String,
        uri: String,
        uri_hash: String,
        recipient: Option<String>,
    },
    ListNft {
        class_id: String,
        token_id: String,
        price: Uint128,
        denom: String,
    },
    CancelListing {
        class_id: String,
        token_id: String,
    },
    BuyNft {
        class_id: String,
        token_id: String,
    },
    TransferNft {
        class_id: String,
        token_id: String,
        recipient: String,
    },
    UpdateCollectionInfo {
        class_id: String,
        description: Option<String>,
        royalty_rate: Option<Uint128>,
        royalty_address: Option<String>,
    },
    BurnNft {
        class_id: String,
        token_id: String,
    },
    CreateAuction {
        class_id: String,
        token_id: String,
        starting_price: Uint128,
        denom: String,
        end_time: u64,
    },
    PlaceBid {
        class_id: String,
        token_id: String,
        amount: Uint128,
    },
    FinalizeAuction {
        class_id: String,
        token_id: String,
    },
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum QueryMsg {
    GetListings {},
    GetListing {
        class_id: String,
        token_id: String,
    },
    GetState {},
    GetCollectionsByOwner { owner: String },
    GetCollections {},
    GetDetailedCollections {},
    GetNftDetails { class_id: String, token_id: String },
    GetAllNfts {},
    GetNftsByOwner { owner: String },
    GetCollectionOwners { class_id: String },
    GetCollectionStats { class_id: String },
    GetFloorPrice { class_id: String },
    GetAuction { class_id: String, token_id: String },
    GetActiveAuctions {},
}

// Query responses
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct ListingsResponse {
    pub listings: Vec<DetailedListing>,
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
pub struct CollectionsResponse {
    pub collections: Vec<CollectionInfo>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct CollectionWithDetails {
    pub collection_info: CollectionInfo,
    pub nfts: Vec<NftInfo>,
    pub owners: Vec<Addr>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct DetailedCollectionsResponse {
    pub collections: Vec<CollectionWithDetails>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct NftDetailsResponse {
    pub nft_info: NftInfo,
    pub collection_info: CollectionInfo,
    pub listing: Option<Listing>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct CollectionOwnersResponse {
    pub owners: Vec<Addr>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct CollectionStatsResponse {
    pub floor_price: Uint128,
    pub total_volume: Uint128,
    pub average_price: Uint128,
    pub total_holders: u64,
    pub total_nfts: u64,
    pub total_listed: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct FloorPriceResponse {
    pub floor_price: Uint128,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct DetailedListing {
    pub listing: Listing,
    pub nft_info: NftInfo,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct DetailedAuction {
    pub auction: Auction,
    pub nft_info: NftInfo,
}

#[entry_point]
pub fn instantiate(
    deps: DepsMut<CoreumQueries>,
    _env: Env,
    info: MessageInfo,
    msg: InstantiateMsg,
) -> StdResult<Response<CoreumMsg>> {
    if msg.marketplace_fee_percent > 20 {
        return Err(StdError::generic_err("Marketplace fee too high"));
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
            execute_mint_nft(deps, info, class_id, name, description, uri, uri_hash, recipient)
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
        ExecuteMsg::TransferNft { class_id, token_id, recipient } => {
            execute_transfer_nft(deps, info, class_id, token_id, recipient)
        },
        ExecuteMsg::UpdateCollectionInfo { class_id, description, royalty_rate, royalty_address } => {
            execute_update_collection_info(deps, info, class_id, description, royalty_rate, royalty_address)
        },
        ExecuteMsg::BurnNft { class_id, token_id } => {
            execute_burn_nft(deps, env, info, class_id, token_id)
        },
        ExecuteMsg::CreateAuction { class_id, token_id, starting_price, denom, end_time } => {
            execute_create_auction(deps, env, info, class_id, token_id, starting_price, denom, end_time)
        },
        ExecuteMsg::PlaceBid { class_id, token_id, amount } => {
            execute_place_bid(deps, env, info, class_id, token_id, amount)
        },
        ExecuteMsg::FinalizeAuction { class_id, token_id } => {
            execute_finalize_auction(deps, env, info, class_id, token_id)
        },
    }
}

fn execute_update_collection_info(
    deps: DepsMut<CoreumQueries>,
    info: MessageInfo,
    class_id: String,
    description: Option<String>,
    royalty_rate: Option<Uint128>,
    royalty_address: Option<String>,
) -> StdResult<Response<CoreumMsg>> {
    let mut collection_info = COLLECTION_INFO.load(deps.storage, &class_id)?;
    
    if collection_info.owner != info.sender {
        return Err(StdError::generic_err("Only collection owner can update info"));
    }
    
    if let Some(desc) = description {
        collection_info.description = desc;
    }
    
    if let Some(rate) = royalty_rate {
        collection_info.royalty_rate = rate;
    }
    
    if let Some(addr) = royalty_address {
        let validated_addr = deps.api.addr_validate(&addr)?;
        collection_info.royalty_address = validated_addr;
    }
    
    COLLECTION_INFO.save(deps.storage, &class_id, &collection_info)?;
    
    Ok(Response::new()
        .add_attribute("method", "update_collection_info")
        .add_attribute("class_id", class_id))
}

#[entry_point]
pub fn reply(
    deps: DepsMut<CoreumQueries>,
    _env: Env,
    msg: Reply,
) -> StdResult<Response<CoreumMsg>> {
    match msg.id {
        ISSUE_CLASS_REPLY_ID => handle_issue_class_reply(deps, msg),
        _ => Err(StdError::generic_err("Unknown reply ID")),
    }
}

fn handle_issue_class_reply(deps: DepsMut<CoreumQueries>, msg: Reply) -> StdResult<Response<CoreumMsg>> {
    let class_id = find_class_id_from_events(&msg)?;
    let class_info = TEMP_CLASS_ISSUANCE.load(deps.storage)?;

    let collection_info = CollectionInfo {
        owner: class_info.owner.clone(),
        name: class_info.name,
        symbol: class_info.symbol,
        description: class_info.description,
        uri: class_info.uri,
        uri_hash: class_info.uri_hash,
        royalty_rate: Uint128::zero(),
        royalty_address: class_info.owner.clone(),
        verified: false,
        floor_price: Uint128::zero(),
        total_holders: 1,
        total_volume: Uint128::zero(),
        total_nfts: 0,
        average_price: Uint128::zero(),
        total_sales: 0,
        owners: vec![class_info.owner.clone()],
        nfts: vec![],
    };

    COLLECTION_INFO.save(deps.storage, &class_id, &collection_info)?;
    COLLECTION_OWNERS.save(deps.storage, (&class_id, &class_info.owner), &true)?;
    TEMP_CLASS_ISSUANCE.remove(deps.storage);

    Ok(Response::new()
        .add_attribute("method", "handle_issue_class_reply")
        .add_attribute("class_id", class_id)
        .add_attribute("owner", class_info.owner.to_string()))
}

fn find_class_id_from_events(msg: &Reply) -> StdResult<String> {
    if let Some(result) = msg.result.clone().into_result().ok() {
        for event in result.events {
            // Log the event for debugging
            println!("Event: {:?}", event);

            if event.ty == "coreum.asset.nft.v1.EventClassIssued" {
                for attr in event.attributes {
                    if attr.key == "class_id" {
                        return Ok(attr.value);
                    }
                }
            }
        }
    }
    
    Err(StdError::generic_err("Could not find class_id in reply events"))
}

fn execute_issue_class(
    deps: DepsMut<CoreumQueries>,
    env: Env,
    info: MessageInfo,
    _name: String,
    symbol: String,
    _description: String,
    uri: String,
    uri_hash: String,
) -> StdResult<Response<CoreumMsg>> {
    let class_id = format!("{}-{}", symbol.to_lowercase(), env.contract.address);

    let issue_class_msg = CoreumMsg::AssetNFT(coreum_wasm_sdk::assetnft::Msg::IssueClass {
        features: Some(vec![]),
        royalty_rate: Some(Uint128::zero().to_string()),
        name: _name.clone(),
        symbol: symbol.clone(),
        description: Some(_description.clone()),
        uri: Some(uri.clone()),
        uri_hash: Some(uri_hash.clone()),
        data: None,
    });

    let collection_info = CollectionInfo {
        owner: info.sender.clone(),
        name: _name,
        symbol,
        description: _description,
        uri,
        uri_hash,
        royalty_rate: Uint128::zero(),
        royalty_address: info.sender.clone(),
        verified: false,
        floor_price: Uint128::zero(),
        total_holders: 0,
        total_volume: Uint128::zero(),
        total_nfts: 0,
        average_price: Uint128::zero(),
        total_sales: 0,
        owners: vec![info.sender.clone()],
        nfts: vec![],
    };

    COLLECTION_INFO.save(deps.storage, &class_id, &collection_info)?;

    Ok(Response::new()
        .add_message(issue_class_msg)
        .add_attribute("method", "issue_class")
        .add_attribute("issuer", info.sender)
        .add_attribute("class_id", class_id))
}

fn execute_mint_nft(
    deps: DepsMut<CoreumQueries>,
    info: MessageInfo,
    class_id: String,
    _name: String,
    _description: String,
    uri: String,
    uri_hash: String,
    recipient: Option<String>,
) -> StdResult<Response<CoreumMsg>> {
    let recipient_addr = if let Some(recipient) = recipient {
        deps.api.addr_validate(&recipient)?
    } else {
        info.sender.clone()
    };

    let token_id = format!("nft-{}", uri_hash.chars().take(8).collect::<String>());

    let mint_msg = CoreumMsg::AssetNFT(coreum_wasm_sdk::assetnft::Msg::Mint {
        class_id: class_id.clone(),
        id: token_id.clone(),
        uri: Some(uri.clone()),
        uri_hash: Some(uri_hash.clone()),
        data: None,
    });

    let transfer_msg = CoreumMsg::NFT(nft::Msg::Send {
        class_id: class_id.clone(),
        id: token_id.clone(),
        receiver: recipient_addr.to_string(),
    });

    let mut collection_info = COLLECTION_INFO.load(deps.storage, &class_id)?;

    if !COLLECTION_OWNERS.has(deps.storage, (&class_id, &recipient_addr)) {
        collection_info.total_holders += 1;
        collection_info.owners.push(recipient_addr.clone());
        COLLECTION_OWNERS.save(deps.storage, (&class_id, &recipient_addr), &true)?;
    }

    collection_info.total_nfts += 1;

    // Create the NFT info and add it to the collection's list of NFTs
    let nft_info = NftInfo {
        class_id: class_id.clone(),
        token_id: token_id.clone(),
        owner: recipient_addr.clone(),
        price: None,
        denom: None,
        listed: false,
        metadata_uri: Some(uri),
        metadata_hash: Some(uri_hash),
    };
    collection_info.nfts.push(nft_info.clone());

    COLLECTION_INFO.save(deps.storage, &class_id, &collection_info)?;

    // Save the NFT to the NFTS map
    NFTS.save(deps.storage, (&class_id, &token_id), &nft_info)?;

    Ok(Response::new()
        .add_message(mint_msg)
        .add_message(transfer_msg)
        .add_attribute("method", "mint_nft")
        .add_attribute("class_id", class_id)
        .add_attribute("token_id", token_id)
        .add_attribute("recipient", recipient_addr))
}

fn execute_list_nft(
    deps: DepsMut<CoreumQueries>,
    env: Env,
    info: MessageInfo,
    class_id: String,
    token_id: String,
    price: Uint128,
    denom: String,
) -> StdResult<Response<CoreumMsg>> {
    // Validate denom
    if denom != "ucore" && denom != "utestcore" {
        return Err(StdError::generic_err("Invalid denom. Expected 'ucore' or 'utestcore'"));
    }

    // Check if the NFT is already listed
    if LISTINGS.has(deps.storage, (&class_id, &token_id)) {
        return Err(StdError::generic_err("NFT is already listed"));
    }

    let query_msg = cosmwasm_std::QueryRequest::Custom(CoreumQueries::NFT(nft::Query::Owner {
        class_id: class_id.clone(),
        id: token_id.clone(),
    }));

    let owner_response: nft::OwnerResponse = deps.querier.query(&query_msg)?;

    let owner_addr = deps.api.addr_validate(&owner_response.owner)?;
    if owner_addr != info.sender {
        return Err(StdError::generic_err("Only the owner can list this NFT"));
    }

    let listing = Listing {
        seller: info.sender.clone(),
        token_id: token_id.clone(),
        class_id: class_id.clone(),
        price,
        denom: denom.clone(),
    };

    LISTINGS.save(deps.storage, (&class_id, &token_id), &listing)?;

    let mut collection_info = COLLECTION_INFO.load(deps.storage, &class_id)?;
    if collection_info.floor_price.is_zero() || price < collection_info.floor_price {
        collection_info.floor_price = price;
    }

    // Update the NFT's listed status in the collection's list of NFTs
    if let Some(nft) = collection_info.nfts.iter_mut().find(|nft| nft.token_id == token_id) {
        nft.listed = true;
        nft.price = Some(price);
        nft.denom = Some(denom);
    }

    COLLECTION_INFO.save(deps.storage, &class_id, &collection_info)?;

    // Transfer the NFT to the contract address
    let transfer_msg = CoreumMsg::NFT(nft::Msg::Send {
        class_id: class_id.clone(),
        id: token_id.clone(),
        receiver: env.contract.address.to_string(),
    });

    Ok(Response::new()
        .add_message(transfer_msg)
        .add_attribute("method", "list_nft")
        .add_attribute("seller", info.sender)
        .add_attribute("class_id", class_id)
        .add_attribute("token_id", token_id)
        .add_attribute("price", price))
}

fn execute_cancel_listing(
    mut deps: DepsMut<CoreumQueries>,
    env: Env,
    info: MessageInfo,
    class_id: String,
    token_id: String,
) -> StdResult<Response<CoreumMsg>> {
    let listing = LISTINGS.may_load(deps.storage, (&class_id, &token_id))?;
    if listing.is_none() {
        return Err(cosmwasm_std::StdError::generic_err("Listing not found"));
    }

    let listing = listing.unwrap();
    if listing.seller != info.sender {
        return Err(cosmwasm_std::StdError::generic_err("Only the seller can cancel this listing"));
    }

    LISTINGS.remove(deps.storage, (&class_id, &token_id));

    recalculate_floor_price(&mut deps, &class_id)?;

    // Transfer the NFT back to the seller
    let transfer_msg = CoreumMsg::NFT(nft::Msg::Send {
        class_id: class_id.clone(),
        id: token_id.clone(),
        receiver: listing.seller.to_string(),
    });

    Ok(Response::new()
        .add_message(transfer_msg)
        .add_attribute("method", "cancel_listing")
        .add_attribute("class_id", class_id)
        .add_attribute("token_id", token_id))
}

fn recalculate_floor_price(deps: &mut DepsMut<CoreumQueries>, class_id: &str) -> StdResult<()> {
    let listings: Vec<Listing> = LISTINGS
        .prefix(class_id)
        .range(deps.storage, None, None, Order::Ascending)
        .map(|item| item.map(|(_, listing)| listing))
        .collect::<StdResult<Vec<Listing>>>()?;

    let mut floor_price = Uint128::zero();
    if !listings.is_empty() {
        floor_price = listings.iter().map(|l| l.price).min().unwrap();
    }

    let mut collection_info = COLLECTION_INFO.load(deps.storage, class_id)?;
    collection_info.floor_price = floor_price;
    COLLECTION_INFO.save(deps.storage, class_id, &collection_info)?;

    Ok(())
}

fn execute_buy_nft(
    mut deps: DepsMut<CoreumQueries>,
    env: Env,
    info: MessageInfo,
    class_id: String,
    token_id: String,
) -> StdResult<Response<CoreumMsg>> {
    let listing = LISTINGS.may_load(deps.storage, (&class_id, &token_id))?;

    let listing = match listing {
        Some(l) => l,
        None => return Err(StdError::generic_err("Listing not found")),
    };

    // Validate denom
    if listing.denom != "ucore" && listing.denom != "utestcore" {
        return Err(StdError::generic_err("Invalid denom in listing. Expected 'ucore' or 'utestcore'"));
    }

    // Verify the buyer sent enough funds
    let sent_fund = info.funds
        .iter()
        .find(|coin| coin.denom == listing.denom)
        .ok_or_else(|| StdError::generic_err(format!(
            "No funds sent in the required denomination: {}",
            listing.denom
        )))?;

    if sent_fund.amount < listing.price {
        return Err(StdError::generic_err(format!(
            "Insufficient funds sent. Required: {}, Sent: {}",
            listing.price, sent_fund.amount
        )));
    }

    // Verify NFT ownership - now the contract should own the NFT
    let query_msg = cosmwasm_std::QueryRequest::Custom(CoreumQueries::NFT(nft::Query::Owner {
        class_id: listing.class_id.clone(),
        id: listing.token_id.clone(),
    }));

    let owner_response: nft::OwnerResponse = deps.querier.query(&query_msg)?;
    let current_owner = deps.api.addr_validate(&owner_response.owner)?;

    if current_owner != env.contract.address {
        return Err(StdError::generic_err("Contract no longer owns the NFT"));
    }

    // Calculate fees
    let state = STATE.load(deps.storage)?;
    let fee_amount = listing.price * Uint128::from(state.marketplace_fee_percent) / Uint128::from(100u8);
    let seller_amount = listing.price - fee_amount;

    // Create transfer message - now from the contract to the buyer
    let transfer_msg = CoreumMsg::NFT(nft::Msg::Send {
        class_id: listing.class_id.clone(),
        id: listing.token_id.clone(),
        receiver: info.sender.to_string(),
    });

    // Create payment messages
    let payment_msg = CosmosMsg::Bank(BankMsg::Send {
        to_address: listing.seller.to_string(),
        amount: coins(seller_amount.u128(), &listing.denom),
    });

    // Count seller's NFTs before updating ownership
    let buyer_addr = info.sender.clone();
    let seller_addr = listing.seller.clone();
    
    let seller_nft_count = NFTS
        .prefix(&class_id)
        .range(deps.storage, None, None, Order::Ascending)
        .filter(|item| {
            if let Ok((_, nft)) = item {
                nft.owner == seller_addr && nft.token_id != token_id // Exclude the one being sold
            } else {
                false
            }
        })
        .count();

    // Update NFT info
    let mut nft_info = NFTS.load(deps.storage, (&class_id, &token_id))?;
    nft_info.owner = buyer_addr.clone();
    nft_info.listed = false;
    nft_info.price = None;
    nft_info.denom = None;
    NFTS.save(deps.storage, (&class_id, &token_id), &nft_info)?;

    // Remove listing
    LISTINGS.remove(deps.storage, (&class_id, &token_id));

    // Update collection info
    let mut collection_info = COLLECTION_INFO.may_load(deps.storage, &class_id)?
        .ok_or_else(|| StdError::generic_err("Collection info not found"))?;
    
    if !COLLECTION_OWNERS.has(deps.storage, (&class_id, &buyer_addr)) {
        collection_info.total_holders += 1;
        collection_info.owners.push(buyer_addr.clone());
        COLLECTION_OWNERS.save(deps.storage, (&class_id, &buyer_addr), &true)?;
    }
    
    if seller_nft_count == 0 {
        collection_info.total_holders -= 1;
        collection_info.owners.retain(|addr| addr != &seller_addr);
        COLLECTION_OWNERS.remove(deps.storage, (&class_id, &seller_addr));
    }
    
    collection_info.total_volume += listing.price;
    collection_info.total_sales += 1;
    
    if collection_info.total_sales > 0 {
        collection_info.average_price = collection_info.total_volume / Uint128::from(collection_info.total_sales);
    }
    
    // Update the NFT's owner in the collection's list of NFTs
    let nft_index = collection_info.nfts.iter().position(|nft| nft.token_id == token_id);
    if let Some(index) = nft_index {
        collection_info.nfts[index].owner = buyer_addr.clone();
        collection_info.nfts[index].listed = false;
        collection_info.nfts[index].price = None;
        collection_info.nfts[index].denom = None;
    }
    
    recalculate_floor_price(&mut deps, &class_id)?;
    
    COLLECTION_INFO.save(deps.storage, &class_id, &collection_info)?;

    // Build response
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

    if !fee_amount.is_zero() {
        response = response.add_message(CosmosMsg::Bank(BankMsg::Send {
            to_address: state.owner.to_string(),
            amount: coins(fee_amount.u128(), &listing.denom),
        }));
    }

    Ok(response)
}

fn execute_transfer_nft(
    mut deps: DepsMut<CoreumQueries>,
    info: MessageInfo,
    class_id: String,
    token_id: String,
    recipient: String,
) -> StdResult<Response<CoreumMsg>> {
    let recipient_addr = deps.api.addr_validate(&recipient)?;

    let mut nft_info = NFTS.load(deps.storage, (&class_id, &token_id))?;
    
    if nft_info.owner != info.sender {
        return Err(StdError::generic_err("Only the owner can transfer this NFT"));
    }

    if nft_info.listed {
        LISTINGS.remove(deps.storage, (&class_id, &token_id));
        nft_info.listed = false;
        nft_info.price = None;
        recalculate_floor_price(&mut deps, &class_id)?;
    }

    let old_owner = nft_info.owner.clone();
    nft_info.owner = recipient_addr.clone();
    NFTS.save(deps.storage, (&class_id, &token_id), &nft_info)?;

    let mut collection_info = COLLECTION_INFO.load(deps.storage, &class_id)?;
    
    if !COLLECTION_OWNERS.has(deps.storage, (&class_id, &recipient_addr)) {
        collection_info.total_holders += 1;
        collection_info.owners.push(recipient_addr.clone());
        COLLECTION_OWNERS.save(deps.storage, (&class_id, &recipient_addr), &true)?;
    }
    
    let old_owner_nft_count = NFTS
        .prefix(&class_id)
        .range(deps.storage, None, None, Order::Ascending)
        .filter(|item| {
            if let Ok((_, nft)) = item {
                nft.owner == old_owner
            } else {
                false
            }
        })
        .count();
    
    if old_owner_nft_count == 0 {
        collection_info.total_holders -= 1;
        collection_info.owners.retain(|addr| addr != &old_owner);
        COLLECTION_OWNERS.remove(deps.storage, (&class_id, &old_owner));
    }
    
    COLLECTION_INFO.save(deps.storage, &class_id, &collection_info)?;

    let transfer_msg = CoreumMsg::NFT(nft::Msg::Send {
        class_id: class_id.clone(),
        id: token_id.clone(),
        receiver: recipient_addr.to_string(),
    });

    Ok(Response::new()
        .add_message(transfer_msg)
        .add_attribute("method", "transfer_nft")
        .add_attribute("class_id", class_id)
        .add_attribute("token_id", token_id)
        .add_attribute("from", old_owner)
        .add_attribute("to", recipient))
}

fn execute_burn_nft(
    deps: DepsMut<CoreumQueries>,
    _env: Env,
    info: MessageInfo,
    class_id: String,
    token_id: String,
) -> StdResult<Response<CoreumMsg>> {
    let nft_info = NFTS.may_load(deps.storage, (&class_id, &token_id))?;
    if nft_info.is_none() {
        return Err(StdError::generic_err("NFT not found"));
    }

    let nft_info = nft_info.unwrap();
    if nft_info.owner != info.sender {
        return Err(StdError::generic_err("Only the owner can burn this NFT"));
    }

    NFTS.remove(deps.storage, (&class_id, &token_id));

    let mut collection_info = COLLECTION_INFO.load(deps.storage, &class_id)?;

    if collection_info.total_nfts > 0 {
        collection_info.total_nfts -= 1;
    }

    // Remove the NFT from the collection's list of NFTs
    collection_info.nfts.retain(|nft| nft.token_id != token_id);

    let owner_nft_count = NFTS
        .prefix(&class_id)
        .range(deps.storage, None, None, Order::Ascending)
        .filter(|item| {
            if let Ok((_, nft)) = item {
                nft.owner == info.sender
            } else {
                false
            }
        })
        .count();

    if owner_nft_count == 0 {
        collection_info.total_holders -= 1;
        collection_info.owners.retain(|addr| addr != &info.sender);
        COLLECTION_OWNERS.remove(deps.storage, (&class_id, &info.sender));
    }

    COLLECTION_INFO.save(deps.storage, &class_id, &collection_info)?;

    Ok(Response::new()
        .add_attribute("method", "burn_nft")
        .add_attribute("class_id", class_id)
        .add_attribute("token_id", token_id))
}

fn execute_create_auction(
    deps: DepsMut<CoreumQueries>,
    env: Env,
    info: MessageInfo,
    class_id: String,
    token_id: String,
    starting_price: Uint128,
    denom: String,
    end_time: u64,
) -> StdResult<Response<CoreumMsg>> {
    // Validate denom
    if denom != "ucore" && denom != "utestcore" {
        return Err(StdError::generic_err("Invalid denom. Expected 'ucore' or 'utestcore'"));
    }

    // Ensure the NFT is not already listed or in an auction
    if LISTINGS.has(deps.storage, (&class_id, &token_id)) || AUCTIONS.has(deps.storage, (&class_id, &token_id)) {
        return Err(StdError::generic_err("NFT is already listed or in an auction"));
    }

    let query_msg = cosmwasm_std::QueryRequest::Custom(CoreumQueries::NFT(nft::Query::Owner {
        class_id: class_id.clone(),
        id: token_id.clone(),
    }));

    let owner_response: nft::OwnerResponse = deps.querier.query(&query_msg)?;

    let owner_addr = deps.api.addr_validate(&owner_response.owner)?;
    if owner_addr != info.sender {
        return Err(StdError::generic_err("Only the owner can create an auction"));
    }

    if end_time <= env.block.time.seconds() {
        return Err(StdError::generic_err("End time must be in the future"));
    }

    let auction = Auction {
        seller: info.sender.clone(),
        class_id: class_id.clone(),
        token_id: token_id.clone(),
        starting_price,
        denom,
        end_time,
        highest_bid: None,
    };

    AUCTIONS.save(deps.storage, (&class_id, &token_id), &auction)?;
    
    Ok(Response::new()
        .add_attribute("method", "create_auction")
        .add_attribute("seller", info.sender)
        .add_attribute("class_id", class_id)
        .add_attribute("token_id", token_id)
        .add_attribute("starting_price", starting_price)
        .add_attribute("end_time", end_time.to_string()))
}
fn execute_place_bid(
    deps: DepsMut<CoreumQueries>,
    env: Env,
    info: MessageInfo,
    class_id: String,
    token_id: String,
    amount: Uint128,
) -> StdResult<Response<CoreumMsg>> {
    let mut auction = AUCTIONS.load(deps.storage, (&class_id, &token_id))?;

    if auction.end_time < env.block.time.seconds() {
        return Err(StdError::generic_err("Auction has ended"));
    }

    // Verify the bidder sent enough funds
    let sent_fund = info.funds
        .iter()
        .find(|coin| coin.denom == auction.denom)
        .ok_or_else(|| StdError::generic_err(format!(
            "No funds sent in the required denomination: {}",
            auction.denom
        )))?;

    if sent_fund.amount < amount {
        return Err(StdError::generic_err(format!(
            "Insufficient funds sent. Bid amount: {}, Sent: {}",
            amount, sent_fund.amount
        )));
    }

    // Check if there's a previous bid and handle refund
    let mut response = Response::new();
   
    // Clone the data we need from highest_bid before modifying it
    if let Some(highest_bid) = &auction.highest_bid {
        if amount <= highest_bid.amount {
            return Err(StdError::generic_err("Bid amount must be higher than the current highest bid"));
        }

        // Store the previous bidder and amount for refund
        let previous_bidder = highest_bid.bidder.clone();
        let previous_amount = highest_bid.amount;

        // Add refund message
        let refund_msg = CosmosMsg::Bank(BankMsg::Send {
            to_address: previous_bidder.to_string(),
            amount: coins(previous_amount.u128(), &auction.denom),
        });
       
        response = response
            .add_message(refund_msg)
            .add_attribute("refunded_bidder", previous_bidder.to_string())
            .add_attribute("refunded_amount", previous_amount);
    } else {
        if amount < auction.starting_price {
            return Err(StdError::generic_err("Bid amount must be at least the starting price"));
        }
    }

    // Now update the highest bid
    auction.highest_bid = Some(Bid {
        bidder: info.sender.clone(),
        amount,
    });

    AUCTIONS.save(deps.storage, (&class_id, &token_id), &auction)?;

    // Add the common attributes
    response = response
        .add_attribute("method", "place_bid")
        .add_attribute("bidder", info.sender)
        .add_attribute("class_id", class_id)
        .add_attribute("token_id", token_id)
        .add_attribute("amount", amount);

    Ok(response)
}

fn execute_finalize_auction(
    deps: DepsMut<CoreumQueries>,
    env: Env,
    info: MessageInfo,
    class_id: String,
    token_id: String,
) -> StdResult<Response<CoreumMsg>> {
    let auction = AUCTIONS.load(deps.storage, (&class_id, &token_id))?;

    if auction.end_time > env.block.time.seconds() {
        return Err(StdError::generic_err("Auction is still ongoing"));
    }

    if auction.seller != info.sender {
        return Err(StdError::generic_err("Only the seller can finalize the auction"));
    }

    if let Some(highest_bid) = auction.highest_bid {
        // Transfer NFT to the highest bidder
        let transfer_msg = CoreumMsg::NFT(nft::Msg::Send {
            class_id: class_id.clone(),
            id: token_id.clone(),
            receiver: highest_bid.bidder.to_string(),
        });

        // Transfer funds to the seller
        let payment_msg = CosmosMsg::Bank(BankMsg::Send {
            to_address: auction.seller.to_string(),
            amount: coins(highest_bid.amount.u128(), &auction.denom),
        });

        AUCTIONS.remove(deps.storage, (&class_id, &token_id));

        Ok(Response::new()
            .add_message(transfer_msg)
            .add_message(payment_msg)
            .add_attribute("method", "finalize_auction")
            .add_attribute("seller", auction.seller)
            .add_attribute("winner", highest_bid.bidder)
            .add_attribute("amount", highest_bid.amount))
    } else {
        AUCTIONS.remove(deps.storage, (&class_id, &token_id));
        Ok(Response::new()
            .add_attribute("method", "finalize_auction")
            .add_attribute("result", "no_bids")
            .add_attribute("seller", auction.seller))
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
        QueryMsg::GetCollectionsByOwner { owner } => to_binary(&query_collections_by_owner(deps, owner)?),
        QueryMsg::GetCollections {} => to_binary(&query_collections(deps)?),
        QueryMsg::GetDetailedCollections {} => to_binary(&query_detailed_collections(deps)?),
        QueryMsg::GetNftDetails { class_id, token_id } => to_binary(&query_nft_details(deps, class_id, token_id)?),
        QueryMsg::GetAllNfts {} => to_binary(&query_all_nfts(deps)?),
        QueryMsg::GetNftsByOwner { owner } => to_binary(&query_nfts_by_owner(deps, owner)?),
        QueryMsg::GetCollectionOwners { class_id } => to_binary(&query_collection_owners(deps, class_id)?),
        QueryMsg::GetCollectionStats { class_id } => to_binary(&query_collection_stats(deps, class_id)?),
        QueryMsg::GetFloorPrice { class_id } => to_binary(&query_floor_price(deps, class_id)?),
        QueryMsg::GetAuction { class_id, token_id } => to_binary(&query_auction(deps, class_id, token_id)?),
        QueryMsg::GetActiveAuctions {} => to_binary(&query_active_auctions(deps)?),
    }
}

fn query_state(deps: Deps<CoreumQueries>) -> StdResult<StateResponse> {
    let state = STATE.load(deps.storage)?;
    Ok(StateResponse { state })
}

fn query_collection_owners(deps: Deps<CoreumQueries>, class_id: String) -> StdResult<CollectionOwnersResponse> {
    let owners: Vec<Addr> = COLLECTION_OWNERS
        .prefix(&class_id)
        .keys(deps.storage, None, None, Order::Ascending)
        .map(|k| k.map(|addr| addr.clone()))
        .collect::<StdResult<Vec<Addr>>>()?;

    Ok(CollectionOwnersResponse { owners })
}

fn query_collection_stats(deps: Deps<CoreumQueries>, class_id: String) -> StdResult<CollectionStatsResponse> {
    let collection_info = COLLECTION_INFO.load(deps.storage, &class_id)?;
    
    let total_listed = LISTINGS
        .prefix(&class_id)
        .keys(deps.storage, None, None, Order::Ascending)
        .count() as u64;
    
    Ok(CollectionStatsResponse {
        floor_price: collection_info.floor_price,
        total_volume: collection_info.total_volume,
        average_price: collection_info.average_price,
        total_holders: collection_info.total_holders,
        total_nfts: collection_info.total_nfts,
        total_listed,
    })
}

fn query_floor_price(deps: Deps<CoreumQueries>, class_id: String) -> StdResult<FloorPriceResponse> {
    let collection_info = COLLECTION_INFO.load(deps.storage, &class_id)?;
    Ok(FloorPriceResponse {
        floor_price: collection_info.floor_price,
    })
}

fn query_listings(deps: Deps<CoreumQueries>) -> StdResult<ListingsResponse> {
    let listings: Vec<DetailedListing> = LISTINGS
        .range(deps.storage, None, None, Order::Ascending)
        .map(|item| {
            let ((class_id, token_id), listing) = item?;
            let nft_info = NFTS.load(deps.storage, (&class_id, &token_id))?;
            
            Ok(DetailedListing {
                listing,
                nft_info,
            })
        })
        .collect::<StdResult<Vec<DetailedListing>>>()?;
    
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

fn query_collections_by_owner(deps: Deps<CoreumQueries>, owner: String) -> StdResult<CollectionsResponse> {
    let owner_addr = deps.api.addr_validate(&owner)?;
    let collections: Vec<CollectionInfo> = COLLECTION_INFO
        .range(deps.storage, None, None, Order::Ascending)
        .filter_map(|item| {
            if let Ok((_, collection_info)) = item {
                if collection_info.owner == owner_addr {
                    Some(Ok(collection_info))
                } else {
                    None
                }
            } else {
                None
            }
        })
        .collect::<StdResult<Vec<CollectionInfo>>>()?;

    Ok(CollectionsResponse { collections })
}

fn query_collections(deps: Deps<CoreumQueries>) -> StdResult<CollectionsResponse> {
    let collections: Vec<CollectionInfo> = COLLECTION_INFO
        .range(deps.storage, None, None, Order::Ascending)
        .map(|item| item.map(|(_, collection_info)| collection_info))
        .collect::<StdResult<Vec<CollectionInfo>>>()?;

    Ok(CollectionsResponse { collections })
}

fn query_detailed_collections(deps: Deps<CoreumQueries>) -> StdResult<DetailedCollectionsResponse> {
    let mut collections_with_details = Vec::new();

    for item in COLLECTION_INFO.range(deps.storage, None, None, Order::Ascending) {
        let (class_id, collection_info) = item?;

        let nfts: Vec<NftInfo> = NFTS
            .prefix(&class_id)
            .range(deps.storage, None, None, Order::Ascending)
            .map(|item| {
                let (_, nft_info) = item?;
                Ok(nft_info)
            })
            .collect::<StdResult<Vec<NftInfo>>>()?;

        let owners: Vec<Addr> = COLLECTION_OWNERS
            .prefix(&class_id)
            .keys(deps.storage, None, None, Order::Ascending)
            .map(|k| k.map(|addr| addr.clone()))
            .collect::<StdResult<Vec<Addr>>>()?;

        collections_with_details.push(CollectionWithDetails {
            collection_info,
            nfts,
            owners,
        });
    }

    Ok(DetailedCollectionsResponse { collections: collections_with_details })
}

fn query_nft_details(
    deps: Deps<CoreumQueries>,
    class_id: String,
    token_id: String,
) -> StdResult<NftDetailsResponse> {
    let nft_info = NFTS.load(deps.storage, (&class_id, &token_id))?;
    let collection_info = COLLECTION_INFO.load(deps.storage, &class_id)?;
    let listing = LISTINGS.may_load(deps.storage, (&class_id, &token_id))?;

    Ok(NftDetailsResponse {
        nft_info,
        collection_info,
        listing,
    })
}

fn query_all_nfts(deps: Deps<CoreumQueries>) -> StdResult<Vec<NftInfo>> {
    let nfts: Vec<NftInfo> = NFTS
        .range(deps.storage, None, None, Order::Ascending)
        .map(|item| {
            let (_, mut nft_info) = item?;
            
            // Check if the NFT is listed and update its status
            if let Some(listing) = LISTINGS.may_load(deps.storage, (&nft_info.class_id, &nft_info.token_id))? {
                nft_info.price = Some(listing.price);
                nft_info.denom = Some(listing.denom);
                nft_info.listed = true;
            }
            
            Ok(nft_info)
        })
        .collect::<StdResult<Vec<NftInfo>>>()?;

    Ok(nfts)
}

fn query_nfts_by_owner(deps: Deps<CoreumQueries>, owner: String) -> StdResult<Vec<NftInfo>> {
    let owner_addr = deps.api.addr_validate(&owner)?;

    let nfts: Vec<NftInfo> = NFTS
        .range(deps.storage, None, None, Order::Ascending)
        .filter_map(|item| {
            if let Ok((_, mut nft_info)) = item {
                if nft_info.owner == owner_addr {
                    if let Some(listing) = LISTINGS.may_load(deps.storage, (&nft_info.class_id, &nft_info.token_id)).ok().flatten() {
                        nft_info.price = Some(listing.price);
                        nft_info.denom = Some(listing.denom);
                        nft_info.listed = true;
                    }
                    return Some(Ok(nft_info));
                }
            }
            None
        })
        .collect::<StdResult<Vec<NftInfo>>>()?;

    Ok(nfts)
}

fn query_auction(deps: Deps<CoreumQueries>, class_id: String, token_id: String) -> StdResult<DetailedAuction> {
    let auction = AUCTIONS.load(deps.storage, (&class_id, &token_id))?;
    let nft_info = NFTS.load(deps.storage, (&class_id, &token_id))?;
    
    Ok(DetailedAuction {
        auction,
        nft_info,
    })
}

fn query_active_auctions(deps: Deps<CoreumQueries>) -> StdResult<Vec<DetailedAuction>> {
    let auctions: Vec<DetailedAuction> = AUCTIONS
        .range(deps.storage, None, None, Order::Ascending)
        .map(|item| {
            let ((class_id, token_id), auction) = item?;
            let nft_info = NFTS.load(deps.storage, (&class_id, &token_id))?;
            
            Ok(DetailedAuction {
                auction,
                nft_info,
            })
        })
        .collect::<StdResult<Vec<DetailedAuction>>>()?;
    
    Ok(auctions)
}