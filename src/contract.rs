use coreum_wasm_sdk::deprecated::core::CoreumResult;
use coreum_wasm_sdk::types::cosmos::base::v1beta1::Coin;
use coreum_wasm_sdk::shim;
use coreum_wasm_sdk::types::cosmos::authz::v1beta1::MsgExec;
use coreum_wasm_sdk::types::cosmos::nft::v1beta1::MsgSend;
use coreum_wasm_sdk::types::cosmos::bank::v1beta1::MsgSend as BankMsg;

#[cfg(not(feature = "library"))]
use cosmwasm_std::entry_point;
use cosmwasm_std::{DepsMut, Env, MessageInfo, Response};
use cw_utils::one_coin;
use cw2::set_contract_version;
 

use crate::error::ContractError;
use crate::msg::{ExecuteMsg, InstantiateMsg};
use crate::state::{ADMIN, LAUNCHPADS, Launchpad};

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
        ExecuteMsg::CreateLaunchpad { class_id, owner, price } => create_launchpad(deps, info, class_id, owner, price.into()),
        ExecuteMsg::DepositNft { class_id, id } => deposit_nft(deps, env, info, class_id, id),
        ExecuteMsg::WithdrawAllNfts { class_id } => withdraw_all_nfts(deps, env, info, class_id),
        ExecuteMsg::BuyNfts { class_id, quantity } => buy_nfts(deps, env, info, class_id, quantity),
        ExecuteMsg::RemoveNft { class_id, id } => remove_nft(deps, env, info, class_id, id),
    }
}

// No admin/treasury/fees in simplified contract

fn create_launchpad(
    deps: DepsMut,
    info: MessageInfo,
    class_id: String,
    owner: String,
    price: Coin,
) -> CoreumResult<ContractError> {
    // Only admin can create a launchpad
    let admin = ADMIN.load(deps.storage)?;
    if info.sender != admin {
        return Err(ContractError::Unauthorized {});
    }

    // Save launchpad keyed by class_id
    let owner_addr = deps.api.addr_validate(&owner)?;
    let launchpad = Launchpad {
        class_id: class_id.clone(),
        owner: owner_addr,
        price,
        nfts: Vec::new(),
    };
    LAUNCHPADS.save(deps.storage, class_id.clone(), &launchpad)?;

    Ok(Response::new()
        .add_attribute("method", "create_launchpad")
        .add_attribute("class_id", class_id))
}

fn deposit_nft(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    class_id: String,
    id: String,
) -> CoreumResult<ContractError> {
    let mut lp = LAUNCHPADS.load(deps.storage, class_id.clone())?;
    if info.sender != lp.owner {
        return Err(ContractError::Unauthorized {});
    }

    // Move NFT from owner to contract via authz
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

    // Record deposited NFT id
    if !lp.nfts.iter().any(|t| t == &id) {
        lp.nfts.push(id.clone());
    }
    LAUNCHPADS.save(deps.storage, class_id.clone(), &lp)?;

    Ok(Response::new()
        .add_attribute("method", "deposit_nft")
        .add_attribute("class_id", class_id)
        .add_attribute("id", id)
        .add_message(cosmwasm_std::CosmosMsg::Any(exec.to_any())))
}

fn withdraw_all_nfts(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    class_id: String,
) -> CoreumResult<ContractError> {
    let mut lp = LAUNCHPADS.load(deps.storage, class_id.clone())?;
    if info.sender != lp.owner {
        return Err(ContractError::Unauthorized {});
    }

    let mut messages: Vec<cosmwasm_std::CosmosMsg<coreum_wasm_sdk::deprecated::core::CoreumMsg>> = Vec::new();
    for id in lp.nfts.iter() {
        let nft_send = MsgSend {
            class_id: class_id.clone(),
            id: id.clone(),
            sender: env.contract.address.to_string(),
            receiver: lp.owner.to_string(),
        }
        .to_any();
        messages.push(cosmwasm_std::CosmosMsg::Any(nft_send));
    }

    // Clear stored list
    lp.nfts.clear();
    LAUNCHPADS.save(deps.storage, class_id.clone(), &lp)?;

    Ok(Response::new()
        .add_attribute("method", "withdraw_all_nfts")
        .add_attribute("class_id", class_id)
        .add_messages(messages))
}

fn buy_nfts(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    class_id: String,
    quantity: u32,
) -> CoreumResult<ContractError> {
    if quantity == 0 {
        return Err(ContractError::InvalidFundsAmount {});
    }

    let mut lp = LAUNCHPADS.load(deps.storage, class_id.clone())?;
    let available = lp.nfts.len() as u32;
    if quantity > available {
        return Err(ContractError::Std(cosmwasm_std::StdError::generic_err("insufficient inventory")));
    }

    // Validate funds: must send exactly price * quantity, denom must match
    let paid = one_coin(&info)?;
    let unit_amount_u128 = lp.price.amount.parse::<u128>()?;
    let expected_amount_u128 = unit_amount_u128
        .checked_mul(quantity as u128)
        .ok_or(cosmwasm_std::StdError::generic_err("overflow computing expected amount"))?;
    let expected_amount = cosmwasm_std::Uint128::from(expected_amount_u128);
    if paid.denom != lp.price.denom || paid.amount != expected_amount {
        return Err(ContractError::InvalidFundsAmount {});
    }

    // Select NFTs to transfer
    let to_transfer: Vec<String> = lp.nfts.drain(0..quantity as usize).collect();
    LAUNCHPADS.save(deps.storage, class_id.clone(), &lp)?;

    // Build messages: send NFTs to buyer and forward funds to owner
    let mut messages: Vec<cosmwasm_std::CosmosMsg<coreum_wasm_sdk::deprecated::core::CoreumMsg>> = Vec::new();
    for id in to_transfer.into_iter() {
        let nft_send = MsgSend {
            class_id: class_id.clone(),
            id,
            sender: env.contract.address.to_string(),
            receiver: info.sender.to_string(),
        }
        .to_any();
        messages.push(cosmwasm_std::CosmosMsg::Any(nft_send));
    }

    let bank_msg = BankMsg {
        from_address: env.contract.address.to_string(),
        to_address: lp.owner.to_string(),
        amount: vec![Coin { denom: lp.price.denom.clone(), amount: expected_amount.to_string() }],
    };
    messages.push(cosmwasm_std::CosmosMsg::Any(bank_msg.to_any()));

    Ok(Response::new()
        .add_attribute("method", "buy_nfts")
        .add_attribute("class_id", class_id)
        .add_attribute("quantity", quantity.to_string())
        .add_messages(messages))
}

fn remove_nft(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    class_id: String,
    id: String,
) -> CoreumResult<ContractError> {
    let mut lp = LAUNCHPADS.load(deps.storage, class_id.clone())?;
    if info.sender != lp.owner {
        return Err(ContractError::Unauthorized {});
    }

    // Find and remove id from list
    if let Some(pos) = lp.nfts.iter().position(|t| t == &id) {
        lp.nfts.remove(pos);
    } else {
        return Err(ContractError::Std(cosmwasm_std::StdError::not_found("nft id")));
    }
    LAUNCHPADS.save(deps.storage, class_id.clone(), &lp)?;

    // Send NFT back to owner
    let nft_send = MsgSend {
        class_id: class_id.clone(),
        id,
        sender: env.contract.address.to_string(),
        receiver: lp.owner.to_string(),
    }
    .to_any();

    Ok(Response::new()
        .add_attribute("method", "remove_nft")
        .add_attribute("class_id", class_id)
        .add_message(cosmwasm_std::CosmosMsg::Any(nft_send)))
}

// The contract must have been granted authorization to send the NFT before execution or it will fail.
// We will send the NFT to the contract to be able to sell it when someone provides the price.