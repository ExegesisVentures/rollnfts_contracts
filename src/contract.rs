use coreum_wasm_sdk::deprecated::core::CoreumResult;
use coreum_wasm_sdk::shim;
use coreum_wasm_sdk::types::cosmos::authz::v1beta1::MsgExec;
use coreum_wasm_sdk::types::cosmos::bank::v1beta1::MsgSend as BankMsg;
use coreum_wasm_sdk::types::cosmos::base::v1beta1::Coin;
use coreum_wasm_sdk::types::cosmos::nft::v1beta1::MsgSend;

#[cfg(not(feature = "library"))]
use cosmwasm_std::entry_point;
use cosmwasm_std::{CosmosMsg, DepsMut, Env, MessageInfo, Response};
use cw2::set_contract_version;
use cw_utils::one_coin;

use crate::error::ContractError;
use crate::msg::{ExecuteMsg, InstantiateMsg};
use crate::state::{Offer, NFT_OFFERS, ADMIN};

const CONTRACT_NAME: &str = env!("CARGO_PKG_NAME");
const CONTRACT_VERSION: &str = env!("CARGO_PKG_VERSION");

// No treasury/fees in simplified contract

// No query response types in simplified contract

#[cfg_attr(not(feature = "library"), entry_point)]
pub fn instantiate(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    _msg: InstantiateMsg,
) -> Result<Response, ContractError> {
    set_contract_version(deps.storage, CONTRACT_NAME, CONTRACT_VERSION)?;
    ADMIN.save(deps.storage, &info.sender)?;
    Ok(Response::new()
        .add_attribute("contract", CONTRACT_NAME)
        .add_attribute("action", "instantiate")
        .add_attribute("sender", info.sender))
}

// No fee calculation in simplified contract

#[cfg_attr(not(feature = "library"), entry_point)]
pub fn execute(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    msg: ExecuteMsg,
) -> CoreumResult<ContractError> {
    match msg {
        ExecuteMsg::OfferNft {
            class_id,
            id,
            price,
        } => offer_nft(
            deps,
            env,
            info,
            class_id,
            id,
            Coin {
                denom: price.denom.to_string(),
                amount: price.amount.to_string(),
            },
        ),
        ExecuteMsg::AcceptNftOffer { class_id, id } => accept_offer(deps, env, info, class_id, id),
        ExecuteMsg::DelistNft { class_id, id } => delist_nft(deps, env, info, class_id, id),
        ExecuteMsg::AdminDelistAll {} => admin_delist_all(deps, env, info),
        ExecuteMsg::TransferNft { class_id, id, to_address } => transfer_nft(deps, env, info, class_id, id, to_address),
    }
}

// No admin/treasury/fees in simplified contract

// The contract must have been granted authorization to send the NFT before execution or it will fail.
// We will send the NFT to the contract to be able to sell it when someone provides the price.
fn offer_nft(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    class_id: String,
    id: String,
    price: Coin,
) -> CoreumResult<ContractError> {
    let nft_send = MsgSend {
        class_id: class_id.clone(),
        id: id.clone(),
        sender: info.sender.to_string(),
        receiver: env.contract.address.to_string(),
    }
    .to_any();

    let exec = MsgExec {
        grantee: env.contract.address.to_string(),
        msgs: vec![shim::Any {
            type_url: nft_send.type_url,
            value: nft_send.value.to_vec(),
        }],
    };

    NFT_OFFERS.save(
        deps.storage,
        (class_id, id),
        &Offer {
            address: info.sender,
            price,
        },
    )?;

    Ok(Response::new()
        .add_attribute("method", "execute_offer_nft_authz")
        .add_message(CosmosMsg::Any(exec.to_any())))
}

fn accept_offer(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    class_id: String,
    id: String,
) -> CoreumResult<ContractError> {
    let offer = NFT_OFFERS.load(deps.storage, (class_id.clone(), id.clone()))?;

    let coin = one_coin(&info)?;
    let coin = Coin {
        denom: coin.denom.to_string(),
        amount: coin.amount.to_string(),
    };
    if coin != offer.price {
        return Err(ContractError::InvalidFundsAmount {});
    }

    NFT_OFFERS.remove(deps.storage, (class_id.clone(), id.clone()));

    // Send NFT to buyer
    let nft_send = MsgSend {
        class_id,
        id,
        sender: env.contract.address.to_string(),
        receiver: info.sender.to_string(),
    };

    // Forward full payment to seller
    let send_to_seller = BankMsg {
        from_address: env.contract.address.to_string(),
        to_address: offer.address.to_string(),
        amount: vec![Coin {
            denom: coin.denom.clone(),
            amount: coin.amount.clone(),
        }],
    };

    Ok(Response::new()
        .add_attribute("method", "execute_accept_nft_offer")
        .add_messages([
            CosmosMsg::Any(nft_send.to_any()),
            CosmosMsg::Any(send_to_seller.to_any()),
        ]))
}

// No queries in simplified contract

fn delist_nft(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    class_id: String,
    id: String,
) -> CoreumResult<ContractError> {
    let offer = NFT_OFFERS.load(deps.storage, (class_id.clone(), id.clone()))?;
    if info.sender != offer.address {
        return Err(ContractError::Unauthorized {});
    }
    NFT_OFFERS.remove(deps.storage, (class_id.clone(), id.clone()));

    // Return NFT from contract back to the lister
    let nft_send_back = MsgSend {
        class_id,
        id,
        sender: env.contract.address.to_string(),
        receiver: offer.address.to_string(),
    };

    Ok(Response::new()
        .add_attribute("method", "execute_delist_nft")
        .add_messages([
            CosmosMsg::Any(nft_send_back.to_any()),
        ]))
}

fn admin_delist_all(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
) -> CoreumResult<ContractError> {
    let admin = ADMIN.load(deps.storage)?;
    if info.sender != admin {
        return Err(ContractError::Unauthorized {});
    }

    // First collect all keys to avoid mutably borrowing storage while iterating it
    let mut keys: Vec<(String, String)> = Vec::new();
    for item in NFT_OFFERS.range(deps.storage, None, None, cosmwasm_std::Order::Ascending) {
        let ((class_id, id), _offer) = item?;
        keys.push((class_id, id));
    }

    let mut messages = Vec::new();
    for (class_id, id) in keys.into_iter() {
        // Load offer, remove it, and return NFT to lister
        let offer = NFT_OFFERS.load(deps.storage, (class_id.clone(), id.clone()))?;
        NFT_OFFERS.remove(deps.storage, (class_id.clone(), id.clone()));
        let nft_send_back = MsgSend {
            class_id,
            id,
            sender: env.contract.address.to_string(),
            receiver: offer.address.to_string(),
        };
        messages.push(CosmosMsg::Any(nft_send_back.to_any()));
    }

    Ok(Response::new()
        .add_attribute("method", "execute_admin_delist_all")
        .add_messages(messages))
}

fn transfer_nft(
    _deps: DepsMut,
    env: Env,
    info: MessageInfo,
    class_id: String,
    id: String,
    to_address: String,
) -> CoreumResult<ContractError> {
    // Build NFT send from caller to target via authz
    let nft_send = MsgSend {
        class_id,
        id,
        sender: info.sender.to_string(),
        receiver: to_address,
    }
    .to_any();

    let exec = MsgExec {
        grantee: env.contract.address.to_string(),
        msgs: vec![shim::Any {
            type_url: nft_send.type_url,
            value: nft_send.value.to_vec(),
        }],
    };

    Ok(Response::new()
        .add_attribute("method", "execute_transfer_nft")
        .add_messages([
            CosmosMsg::Any(exec.to_any()),
        ]))
}