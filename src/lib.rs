use cosmwasm_std::{
    entry_point, to_binary, Binary, Deps, DepsMut, Env, MessageInfo, StdResult, Response,
};
use coreum_wasm_sdk::core::{CoreumMsg, CoreumQueries};

use crate::{
    error::ContractError,
    msg::{ExecuteMsg, InstantiateMsg, QueryMsg},
    state::collections::ADMIN,
};

pub mod error;
pub mod instructions;
pub mod msg;
pub mod state;
pub mod events;

#[entry_point]
pub fn instantiate(
    deps: DepsMut,
    _env: Env,
    _info: MessageInfo,
    msg: InstantiateMsg,
) -> Result<Response<CoreumMsg>, ContractError> {
    let admin_addr = deps.api.addr_validate(&msg.admin)?;
    ADMIN.save(deps.storage, &admin_addr, &())?;
    Ok(Response::new().add_attribute("method", "instantiate"))
}

#[entry_point]
pub fn execute(
    deps: DepsMut<CoreumQueries>,
    env: Env,
    info: MessageInfo,
    msg: ExecuteMsg,
) -> Result<Response<CoreumMsg>, ContractError> {
    match msg {
        ExecuteMsg::CreateCollection {
            name,
            symbol,
            uri,
            data,
            description,
            uri_hash,
            features,
            royalty_rate,
        } => instructions::create_collection::execute(
            deps,
            env,
            info,
            name,
            symbol,
            uri,
            data,
            description,
            uri_hash,
            features,
            royalty_rate,
        ),
        ExecuteMsg::MintNFT {
            class_id,
            uri,
            uri_hash,
            data,
        } => instructions::mint_nft::execute(
            deps,
            env,
            info,
            class_id,
            uri,
            uri_hash,
            data,
        ),
        ExecuteMsg::CreateListing {
            class_id,
            nft_id,
            price,
        } => instructions::create_listing::execute(
            deps,
            env,
            info,
            class_id,
            nft_id,
            price,
        ),
    }
}

#[entry_point]
pub fn query(deps: Deps, env: Env, msg: QueryMsg) -> StdResult<Binary> {
    match msg {
        QueryMsg::GetCollection { symbol } => {
            state::collections::get_collection(deps, &symbol)
                .map_err(|e| cosmwasm_std::StdError::generic_err(e.to_string()))
                .and_then(|c| to_binary(&c))
        }
        QueryMsg::ListCollections { start_after, limit } => {
            to_binary(&state::collections::list_collections(deps, start_after, limit)?)
        }
        QueryMsg::GetCollectionsByCreator { creator } => {
            let creator_addr = deps.api.addr_validate(&creator)?;
            to_binary(&state::collections::get_collections_by_creator(deps, creator_addr)?)
        }
        QueryMsg::GetCollectionStats { symbol } => {
            let stats = state::collections::COLLECTION_STATS.load(deps.storage, &symbol)?;
            to_binary(&crate::msg::CollectionStatsResponse {
                total_supply: stats.total_supply,
                total_holders: stats.total_holders,
                floor_price: stats.floor_price,
                volume_24h: stats.volume_24h,
                volume_7d: stats.volume_7d,
                volume_30d: stats.volume_30d,
                last_updated: stats.last_updated,
            })
        }
        QueryMsg::ListNFTsInClass { symbol, start_after, limit } => {
            to_binary(&state::nfts::list_nfts_in_class(deps, symbol, start_after, limit)?)
        }
        QueryMsg::ListNFTsByMinter { minter, start_after, limit } => {
            to_binary(&state::nfts::list_nfts_by_minter(deps, minter, start_after, limit)?)
        }
        QueryMsg::ListAllNFTs { start_after, limit } => {
            to_binary(&state::nfts::list_all_nfts(deps, start_after, limit)?)
        }
        QueryMsg::GetRandomNFTs { limit } => {
            to_binary(&state::nfts::get_random_nfts(deps, env, limit)?)
        }
        QueryMsg::GetListing { class_id, nft_id } => {
            to_binary(&state::listings::get_listing(deps.storage, &class_id, &nft_id)?)
        }
        QueryMsg::ListActiveListings { start_after, limit } => {
            to_binary(&state::listings::list_active_listings(deps, start_after, limit)?)
        }
        QueryMsg::ListSellerListings { seller, start_after, limit } => {
            let seller_addr = deps.api.addr_validate(&seller)?;
            to_binary(&state::listings::list_seller_listings(deps, seller_addr, start_after, limit)?)
        }
        QueryMsg::ListCollectionListings { class_id, start_after, limit } => {
            to_binary(&state::listings::list_collection_listings(deps, class_id, start_after, limit)?)
        }
    }
} 