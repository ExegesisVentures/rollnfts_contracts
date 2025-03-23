use cosmwasm_std::{
    to_binary, Binary, Deps, DepsMut, Env, MessageInfo, Response, StdResult,
    Uint128, CosmosMsg, Addr, entry_point, Order, BankMsg, coins, SubMsg, Reply, ReplyOn,
    Event, Attribute,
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
    pub royalty_rate: Uint128,
    pub royalty_address: Addr,
    pub verified: bool,
    pub floor_price: Uint128,
    pub total_holders: u64,
    pub total_volume: Uint128,
    pub total_nfts: u64,
}

// Temporary storage for class creation
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct ClassIssuanceInfo {
    pub owner: Addr,
    pub name: String,
    pub symbol: String,
    pub description: String,
}

// Storage
const STATE: Item<State> = Item::new("state");
const LISTINGS: Map<(&str, &str), Listing> = Map::new("listings");
const COLLECTION_INFO: Map<&str, CollectionInfo> = Map::new("collection_info");
const TEMP_CLASS_ISSUANCE: Item<ClassIssuanceInfo> = Item::new("temp_class_issuance");
const NFTS: Map<(&str, &str), NftInfo> = Map::new("nfts");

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
    // Transfer an NFT
    TransferNft {
        class_id: String,
        token_id: String,
        recipient: String,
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
    // Get collections by owner
    GetCollectionsByOwner { owner: String },
    // Get all collections
    GetCollections {},
    GetDetailedCollections {},  // New query for detailed collections
    GetNftDetails { class_id: String, token_id: String },  // New query for NFT details
    GetAllNfts {},  // New query for all NFTs
    GetNftsByOwner { owner: String },  // New query for NFTs by owner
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
pub struct CollectionsResponse {
    pub collections: Vec<CollectionInfo>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct NftInfo {
    pub class_id: String,
    pub token_id: String,
    pub price: Option<Uint128>,
    pub denom: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct CollectionWithDetails {
    pub collection_info: CollectionInfo,
    pub nfts: Vec<NftInfo>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct DetailedCollectionsResponse {
    pub collections: Vec<CollectionWithDetails>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct NftDetailsResponse {
    pub nft_info: NftInfo,
    pub collection_info: CollectionInfo,
    pub nfts_in_collection: Vec<NftInfo>,
    pub listing: Option<Listing>,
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
        ExecuteMsg::TransferNft { class_id, token_id, recipient } => {
            execute_transfer_nft(deps, env, info, class_id, token_id, recipient)
        },
    }
}

#[entry_point]
pub fn reply(
    deps: DepsMut<CoreumQueries>,
    _env: Env,
    msg: Reply,
) -> StdResult<Response<CoreumMsg>> {
    match msg.id {
        ISSUE_CLASS_REPLY_ID => handle_issue_class_reply(deps, msg),
        _ => Err(cosmwasm_std::StdError::generic_err("Unknown reply ID")),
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
        royalty_rate: Uint128::zero(),
        royalty_address: class_info.owner.clone(),
        verified: false,
        floor_price: Uint128::zero(),
        total_holders: 0,
        total_volume: Uint128::zero(),
        total_nfts: 0,
    };

    COLLECTION_INFO.save(deps.storage, &class_id, &collection_info)?;
    TEMP_CLASS_ISSUANCE.remove(deps.storage);

    Ok(Response::new()
        .add_attribute("method", "handle_issue_class_reply")
        .add_attribute("class_id", class_id)
        .add_attribute("owner", class_info.owner.to_string()))
}

fn find_class_id_from_events(msg: &Reply) -> StdResult<String> {
    // Implementation details depend on the event structure from Coreum
    // This is a corrected implementation that works with the CosmWasm Event structure
    if let Some(result) = msg.result.clone().into_result().ok() {
        for event in result.events {
            // Check if this is the class issued event (use the type field, not type_str)
            if event.ty == "coreum.asset.nft.v1.EventClassIssued" {
                // Look for class_id attribute
                for attr in event.attributes {
                    if attr.key == "class_id" {
                        return Ok(attr.value);
                    }
                }
            }
        }
    }
    
    Err(cosmwasm_std::StdError::generic_err("Could not find class_id in reply events"))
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
    }
}

fn query_state(deps: Deps<CoreumQueries>) -> StdResult<StateResponse> {
    let state = STATE.load(deps.storage)?;
    Ok(StateResponse { state })
}

// Handler functions
fn execute_issue_class(
    deps: DepsMut<CoreumQueries>,
    env: Env,
    info: MessageInfo,
    name: String,
    symbol: String,
    description: String,
    uri: String,
    uri_hash: String,
) -> StdResult<Response<CoreumMsg>> {
    // Convert the symbol to lowercase
    let symbol_lowercase = symbol.to_lowercase();

    // Use the contract address and the lowercase symbol to generate a unique class_id
    let class_id = format!("{}-{}", symbol_lowercase, env.contract.address);

    // Create the message to issue a new NFT class
    let issue_class_msg = CoreumMsg::AssetNFT(coreum_wasm_sdk::assetnft::Msg::IssueClass {
        features: Some(vec![]),
        royalty_rate: Some(Uint128::zero().to_string()),
        name: name.clone(),
        symbol: symbol.clone(),
        description: Some(description.clone()),
        uri: Some(uri.clone()),
        uri_hash: Some(uri_hash.clone()),
        data: None,
    });

    // Create the collection info with default values, using the caller's address as the owner
    let collection_info = CollectionInfo {
        owner: info.sender.clone(),  // Set the owner to the caller's address
        name: name.clone(),
        symbol: symbol.clone(),
        description: description.clone(),
        royalty_rate: Uint128::zero(),
        royalty_address: info.sender.clone(),
        verified: false,
        floor_price: Uint128::zero(),
        total_holders: 0,
        total_volume: Uint128::zero(),
        total_nfts: 0,
    };

    // Save the collection info using the class_id as the key
    COLLECTION_INFO.save(deps.storage, &class_id, &collection_info)?;

    // Log the creation of the collection
    deps.api.debug(&format!("Collection created with class_id: {}", class_id));

    // Return the response with the class_id and collection details
    Ok(Response::new()
        .add_message(issue_class_msg)
        .add_attribute("method", "issue_class")
        .add_attribute("issuer", info.sender)
        .add_attribute("class_id", class_id))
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
    // Always set the recipient to the sender's address
    let recipient_addr = info.sender.clone();
    
    let token_id = format!("nft-{}", uri_hash.chars().take(8).collect::<String>());
    
    let mint_msg = CoreumMsg::AssetNFT(coreum_wasm_sdk::assetnft::Msg::Mint {
        class_id: class_id.clone(),
        id: token_id.clone(),
        uri: Some(uri),
        uri_hash: Some(uri_hash),
        data: None,
    });
    
    let mut collection_info = COLLECTION_INFO.load(deps.storage, &class_id)?;
    
    // Check if the recipient is a new holder
    let is_new_holder = NFTS
        .range(deps.storage, None, None, Order::Ascending)
        .filter(|item| {
            if let Ok(((_, _), nft_info)) = item {
                nft_info.class_id == class_id && nft_info.token_id == token_id && nft_info.price.is_none()
            } else {
                false
            }
        })
        .count() == 0;

    if is_new_holder {
        collection_info.total_holders += 1;
    }

    collection_info.total_nfts += 1;
    COLLECTION_INFO.save(deps.storage, &class_id, &collection_info)?;

    // Save the NFT to the NFTS map
    let nft_info = NftInfo {
        class_id: class_id.clone(),
        token_id: token_id.clone(),
        price: None,
        denom: None,
    };
    NFTS.save(deps.storage, (&class_id, &token_id), &nft_info)?;
    
    let response = Response::new()
        .add_message(mint_msg)
        .add_attribute("method", "mint_nft")
        .add_attribute("class_id", class_id.clone())
        .add_attribute("token_id", token_id.clone())
        .add_attribute("minter", info.sender.clone())
        .add_attribute("recipient", recipient_addr);
    
    Ok(response)
}

fn execute_list_nft(
    deps: DepsMut<CoreumQueries>,
    _env: Env,
    info: MessageInfo,
    class_id: String,
    token_id: String,
    price: Uint128,
    denom: String,
) -> StdResult<Response<CoreumMsg>> {
    let query_msg = cosmwasm_std::QueryRequest::Custom(CoreumQueries::NFT(nft::Query::Owner {
        class_id: class_id.clone(),
        id: token_id.clone(),
    }));

    let owner_response: nft::OwnerResponse = deps.querier.query(&query_msg)?;

    let owner_addr = deps.api.addr_validate(&owner_response.owner)?;
    if owner_addr != info.sender {
        return Err(cosmwasm_std::StdError::generic_err("Only the owner can list this NFT"));
    }

    let listing = Listing {
        seller: info.sender.clone(),
        token_id: token_id.clone(),
        class_id: class_id.clone(),
        price,
        denom,
    };

    LISTINGS.save(deps.storage, (&class_id, &token_id), &listing)?;

    let mut collection_info = COLLECTION_INFO.load(deps.storage, &class_id)?;
    if collection_info.floor_price.is_zero() || price < collection_info.floor_price {
        collection_info.floor_price = price;
    }
    COLLECTION_INFO.save(deps.storage, &class_id, &collection_info)?;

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
    let listing = LISTINGS.may_load(deps.storage, (&class_id, &token_id))?;

    let listing = match listing {
        Some(l) => l,
        None => return Err(cosmwasm_std::StdError::generic_err("Listing not found")),
    };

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

    let state = STATE.load(deps.storage)?;

    let fee_amount = listing.price * Uint128::from(state.marketplace_fee_percent) / Uint128::from(100u8);
    let seller_amount = listing.price - fee_amount;

    let transfer_msg = CoreumMsg::NFT(nft::Msg::Send {
        class_id: listing.class_id.clone(),
        id: listing.token_id.clone(),
        receiver: info.sender.to_string(),
    });

    let payment_msg = CosmosMsg::Bank(BankMsg::Send {
        to_address: listing.seller.to_string(),
        amount: coins(seller_amount.u128(), &listing.denom),
    });

    let fee_msg = CosmosMsg::Bank(BankMsg::Send {
        to_address: state.owner.to_string(),
        amount: coins(fee_amount.u128(), &listing.denom),
    });

    LISTINGS.remove(deps.storage, (&class_id, &token_id));

    let mut collection_info = COLLECTION_INFO.load(deps.storage, &class_id)?;
    collection_info.total_volume += listing.price;
    if collection_info.floor_price.is_zero() || listing.price < collection_info.floor_price {
        collection_info.floor_price = listing.price;
    }
    COLLECTION_INFO.save(deps.storage, &class_id, &collection_info)?;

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
        response = response.add_message(fee_msg);
    }

    Ok(response)
}

fn execute_transfer_nft(
    deps: DepsMut<CoreumQueries>,
    _env: Env,
    info: MessageInfo,
    class_id: String,
    token_id: String,
    recipient: String,
) -> StdResult<Response<CoreumMsg>> {
    let recipient_addr = deps.api.addr_validate(&recipient)?;

    // Load the listing to get the current owner
    let listing = LISTINGS.load(deps.storage, (&class_id, &token_id))?;

    // Check if the recipient is a new holder
    let is_new_holder = LISTINGS
        .range(deps.storage, None, None, Order::Ascending)
        .filter(|item| {
            if let Ok((_, listing)) = item {
                listing.seller == recipient_addr
            } else {
                false
            }
        })
        .count() == 0;

    // Check if the current owner will no longer hold any NFTs
    let is_old_holder_empty = LISTINGS
        .range(deps.storage, None, None, Order::Ascending)
        .filter(|item| {
            if let Ok((_, listing)) = item {
                listing.seller == listing.seller
            } else {
                false
            }
        })
        .count() == 1; // Only this NFT is held

    let mut collection_info = COLLECTION_INFO.load(deps.storage, &class_id)?;

    if is_new_holder {
        collection_info.total_holders += 1;
    }

    if is_old_holder_empty {
        collection_info.total_holders -= 1;
    }

    COLLECTION_INFO.save(deps.storage, &class_id, &collection_info)?;

    // Transfer the NFT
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
        .add_attribute("recipient", recipient))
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
    let mut collections_map: std::collections::HashMap<String, CollectionWithDetails> = std::collections::HashMap::new();

    // Iterate over all collections
    for item in COLLECTION_INFO.range(deps.storage, None, None, Order::Ascending) {
        let (class_id, collection_info) = item?;

        // Gather all NFTs in the collection
        let nfts_in_collection: Vec<NftInfo> = LISTINGS
            .prefix(&class_id)
            .range(deps.storage, None, None, Order::Ascending)
            .map(|item| {
                let (_, listing) = item?;
                Ok(NftInfo {
                    class_id: listing.class_id,
                    token_id: listing.token_id,
                    price: Some(listing.price),
                    denom: Some(listing.denom),
                })
            })
            .collect::<StdResult<Vec<NftInfo>>>()?;

        // Add the collection and its NFTs to the map
        collections_map.insert(class_id.clone(), CollectionWithDetails {
            collection_info: collection_info.clone(),
            nfts: nfts_in_collection,
        });
    }

    let collections: Vec<CollectionWithDetails> = collections_map.into_iter().map(|(_, v)| v).collect();

    Ok(DetailedCollectionsResponse { collections })
}

fn query_nft_details(
    deps: Deps<CoreumQueries>,
    class_id: String,
    token_id: String,
) -> StdResult<NftDetailsResponse> {
    // Load the collection info
    let collection_info = COLLECTION_INFO.load(deps.storage, &class_id)?;

    // Load the listing info if it exists
    let listing = LISTINGS.may_load(deps.storage, (&class_id, &token_id))?;

    // Create the NFT info
    let nft_info = NftInfo {
        class_id: class_id.clone(),
        token_id: token_id.clone(),
        price: listing.as_ref().map(|l| l.price),
        denom: listing.as_ref().map(|l| l.denom.clone()),
    };

    // Gather all NFTs in the collection
    let nfts_in_collection: Vec<NftInfo> = LISTINGS
        .prefix(&class_id)
        .range(deps.storage, None, None, Order::Ascending)
        .map(|item| {
            let (_, listing) = item?;
            Ok(NftInfo {
                class_id: listing.class_id,
                token_id: listing.token_id,
                price: Some(listing.price),
                denom: Some(listing.denom),
            })
        })
        .collect::<StdResult<Vec<NftInfo>>>()?;

    Ok(NftDetailsResponse {
        nft_info,
        collection_info,
        nfts_in_collection,
        listing,
    })
}

fn query_all_nfts(deps: Deps<CoreumQueries>) -> StdResult<Vec<NftInfo>> {
    let nfts: Vec<NftInfo> = NFTS
        .range(deps.storage, None, None, Order::Ascending)
        .map(|item| {
            let ((class_id, token_id), mut nft_info) = item?;
            if let Some(listing) = LISTINGS.may_load(deps.storage, (&class_id, &token_id))? {
                nft_info.price = Some(listing.price);
                nft_info.denom = Some(listing.denom);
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
            if let Ok(((class_id, token_id), mut nft_info)) = item {
                // Query the owner of the NFT
                let query_msg = cosmwasm_std::QueryRequest::Custom(CoreumQueries::NFT(nft::Query::Owner {
                    class_id: class_id.clone(),
                    id: token_id.clone(),
                }));

                if let Ok(owner_response) = deps.querier.query::<nft::OwnerResponse>(&query_msg) {
                    if owner_response.owner == owner_addr {
                        // Check if the NFT is listed
                        if let Some(listing) = LISTINGS.may_load(deps.storage, (&class_id, &token_id)).ok().flatten() {
                            nft_info.price = Some(listing.price);
                            nft_info.denom = Some(listing.denom);
                        }
                        return Some(Ok(nft_info));
                    }
                }
            }
            None
        })
        .collect::<StdResult<Vec<NftInfo>>>()?;

    Ok(nfts)
}