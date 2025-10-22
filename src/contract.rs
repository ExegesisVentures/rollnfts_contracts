use coreum_wasm_sdk::deprecated::core::CoreumResult;
 
 

#[cfg(not(feature = "library"))]
use cosmwasm_std::entry_point;
use cosmwasm_std::{Deps, DepsMut, Env, MessageInfo, Response, StdResult, to_json_binary, Binary};
use cw2::set_contract_version;
 

use crate::error::ContractError;
use crate::msg::{ExecuteMsg, InstantiateMsg, ClaimerWalletInput, QueryMsg, ListSpinsResponse, SpinSummary};
use crate::state::{ADMIN, FREE_SPIN_POOLS, FreeSpinPool, Claimer};
use coreum_wasm_sdk::shim;
use coreum_wasm_sdk::types::cosmos::authz::v1beta1::MsgExec;
use coreum_wasm_sdk::types::cosmos::nft::v1beta1::MsgSend;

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
        ExecuteMsg::CreateFreeSpin { class_id, owner, nfts, claimers_wallet_addresses } => create_free_spin(deps, env, info, class_id, owner, nfts, claimers_wallet_addresses),
        ExecuteMsg::PauseSpin { class_id } => pause_spin(deps, info, class_id),
        ExecuteMsg::ResumeSpin { class_id } => resume_spin(deps, info, class_id),
        ExecuteMsg::ClaimNft { class_id } => claim_nft(deps, env, info, class_id),
        ExecuteMsg::AddNfts { class_id, nfts } => add_nfts(deps, env, info, class_id, nfts),
        ExecuteMsg::WithdrawAllNfts { class_id } => admin_withdraw_all_nfts(deps, env, info, class_id),
    }
}

#[cfg_attr(not(feature = "library"), entry_point)]
pub fn query(deps: Deps, _env: Env, msg: QueryMsg) -> StdResult<Binary> {
    match msg {
        QueryMsg::ListSpins {} => to_json_binary(&list_spins(deps)?),
    }
}

fn list_spins(deps: Deps) -> StdResult<ListSpinsResponse> {
    let mut spins: Vec<SpinSummary> = Vec::new();
    for item in crate::state::FREE_SPIN_POOLS.range(deps.storage, None, None, cosmwasm_std::Order::Ascending) {
        let (class_id, pool) = item?;
        spins.push(SpinSummary {
            class_id,
            owner: pool.owner.to_string(),
            paused: pool.paused,
            nfts_count: pool.nfts.len() as u32,
            claimers_count: pool.claimers.len() as u32,
        });
    }
    Ok(ListSpinsResponse { spins })
}

// No admin/treasury/fees in simplified contract

fn create_free_spin(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    class_id: String,
    owner: String,
    nfts: Vec<String>,
    claimers_wallet_addresses: Vec<ClaimerWalletInput>,
) -> CoreumResult<ContractError> {
    // Admin-only
    let admin = ADMIN.load(deps.storage)?;
    if info.sender != admin {
        return Err(ContractError::Unauthorized {});
    }

    // Validate owner
    let owner_addr = deps.api.addr_validate(&owner)?;

    // Reject duplicate pool
    if FREE_SPIN_POOLS.may_load(deps.storage, class_id.clone())?.is_some() {
        return Err(ContractError::PoolAlreadyExists {});
    }

    // Build messages to pull NFTs into contract via authz
    let mut messages: Vec<cosmwasm_std::CosmosMsg<coreum_wasm_sdk::deprecated::core::CoreumMsg>> = Vec::new();
    for id in nfts.iter() {
        let nft_send = MsgSend { class_id: class_id.clone(), id: id.clone(), sender: owner.clone(), receiver: env.contract.address.to_string() }.to_any();
        let exec = MsgExec { grantee: env.contract.address.to_string(), msgs: vec![shim::Any { type_url: nft_send.type_url, value: nft_send.value.to_vec() }] };
        messages.push(cosmwasm_std::CosmosMsg::Any(exec.to_any()));
    }

    // Map claimers
    let mut claimers: Vec<Claimer> = Vec::new();
    for c in claimers_wallet_addresses.into_iter() {
        let addr = deps.api.addr_validate(&c.claimer_wallet_address)?;
        claimers.push(Claimer { address: addr, available_claims: c.available_claims });
    }

    let pool = FreeSpinPool { class_id: class_id.clone(), owner: owner_addr, nfts, claimers, paused: false };
    FREE_SPIN_POOLS.save(deps.storage, class_id.clone(), &pool)?;

    Ok(Response::new()
        .add_attribute("method", "create_free_spin")
        .add_attribute("class_id", class_id)
        .add_messages(messages))
}

fn add_nfts(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    class_id: String,
    nfts: Vec<String>,
) -> CoreumResult<ContractError> {
    let admin = ADMIN.load(deps.storage)?;
    if info.sender != admin { return Err(ContractError::Unauthorized {}); }

    let mut pool = match FREE_SPIN_POOLS.may_load(deps.storage, class_id.clone())? {
        Some(p) => p,
        None => return Err(ContractError::PoolNotFound {}),
    };

    let mut messages: Vec<cosmwasm_std::CosmosMsg<coreum_wasm_sdk::deprecated::core::CoreumMsg>> = Vec::new();
    let mut added_ids: Vec<String> = Vec::new();
    for id in nfts.iter() {
        // skip if already present
        if pool.nfts.iter().any(|t| t == id) { continue; }
        let nft_send = MsgSend { class_id: class_id.clone(), id: id.clone(), sender: pool.owner.to_string(), receiver: env.contract.address.to_string() }.to_any();
        let exec = MsgExec { grantee: env.contract.address.to_string(), msgs: vec![shim::Any { type_url: nft_send.type_url, value: nft_send.value.to_vec() }] };
        messages.push(cosmwasm_std::CosmosMsg::Any(exec.to_any()));
        pool.nfts.push(id.clone());
        added_ids.push(id.clone());
    }

    FREE_SPIN_POOLS.save(deps.storage, class_id.clone(), &pool)?;

    // Encode added ids for attribute
    let added_attr = format!(
        "[{}]",
        added_ids
            .iter()
            .map(|id| format!("\"{}\"", id))
            .collect::<Vec<_>>()
            .join(",")
    );

    Ok(Response::new()
        .add_attribute("method", "add_nfts")
        .add_attribute("class_id", class_id)
        .add_attribute("added_count", messages.len().to_string())
        .add_attribute("added_ids", added_attr)
        .add_messages(messages))
}

// Admin-only pause/resume
fn pause_spin(deps: DepsMut, info: MessageInfo, class_id: String) -> CoreumResult<ContractError> {
    let admin = ADMIN.load(deps.storage)?;
    if info.sender != admin { return Err(ContractError::Unauthorized {}); }
    let mut pool = match FREE_SPIN_POOLS.may_load(deps.storage, class_id.clone())? {
        Some(p) => p,
        None => return Err(ContractError::PoolNotFound {}),
    };
    pool.paused = true;
    FREE_SPIN_POOLS.save(deps.storage, class_id.clone(), &pool)?;
    Ok(Response::new().add_attribute("method", "pause_spin").add_attribute("class_id", class_id))
}

fn resume_spin(deps: DepsMut, info: MessageInfo, class_id: String) -> CoreumResult<ContractError> {
    let admin = ADMIN.load(deps.storage)?;
    if info.sender != admin { return Err(ContractError::Unauthorized {}); }
    let mut pool = match FREE_SPIN_POOLS.may_load(deps.storage, class_id.clone())? {
        Some(p) => p,
        None => return Err(ContractError::PoolNotFound {}),
    };
    pool.paused = false;
    FREE_SPIN_POOLS.save(deps.storage, class_id.clone(), &pool)?;
    Ok(Response::new().add_attribute("method", "resume_spin").add_attribute("class_id", class_id))
}

fn admin_withdraw_all_nfts(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    class_id: String,
) -> CoreumResult<ContractError> {
    let admin = ADMIN.load(deps.storage)?;
    if info.sender != admin { return Err(ContractError::Unauthorized {}); }
    let mut pool = match FREE_SPIN_POOLS.may_load(deps.storage, class_id.clone())? {
        Some(p) => p,
        None => return Err(ContractError::PoolNotFound {}),
    };

    // Take a snapshot of ids to be returned in the event
    let withdrawn: Vec<String> = pool.nfts.clone();

    let mut messages: Vec<cosmwasm_std::CosmosMsg<coreum_wasm_sdk::deprecated::core::CoreumMsg>> = Vec::new();
    for id in withdrawn.iter() {
        let nft_send = MsgSend {
            class_id: class_id.clone(),
            id: id.clone(),
            sender: env.contract.address.to_string(),
            receiver: pool.owner.to_string(),
        }
        .to_any();
        messages.push(cosmwasm_std::CosmosMsg::Any(nft_send));
    }

    pool.nfts.clear();
    FREE_SPIN_POOLS.save(deps.storage, class_id.clone(), &pool)?;

    // Encode withdrawn ids as a JSON-like array string for indexing
    let withdrawn_attr = format!(
        "[{}]",
        withdrawn
            .iter()
            .map(|id| format!("\"{}\"", id))
            .collect::<Vec<_>>()
            .join(",")
    );

    Ok(Response::new()
        .add_attribute("method", "admin_withdraw_all_nfts")
        .add_attribute("class_id", class_id)
        .add_attribute("withdrawn_ids", withdrawn_attr)
        .add_messages(messages))
}

fn claim_nft(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    class_id: String,
) -> CoreumResult<ContractError> {
    let mut pool = FREE_SPIN_POOLS.load(deps.storage, class_id.clone())?;
    if pool.paused {
        return Err(ContractError::Std(cosmwasm_std::StdError::generic_err("spin is paused")));
    }
    if pool.nfts.is_empty() {
        return Err(ContractError::Std(cosmwasm_std::StdError::generic_err("no nfts available")));
    }

    // Find claimer entry
    let sender = info.sender.clone();
    let Some(entry) = pool.claimers.iter_mut().find(|c| c.address == sender) else {
        return Err(ContractError::Std(cosmwasm_std::StdError::generic_err("not eligible")));
    };
    if entry.available_claims == 0 {
        return Err(ContractError::Std(cosmwasm_std::StdError::generic_err("no claims left")));
    }

    // Claim up to available_claims or remaining NFTs
    let claim_now: u32 = core::cmp::min(entry.available_claims, pool.nfts.len() as u32);
    if claim_now == 0 {
        return Err(ContractError::Std(cosmwasm_std::StdError::generic_err("no nfts available")));
    }

    // Take the first `claim_now` NFTs deterministically
    let claimed: Vec<String> = pool.nfts.drain(0..claim_now as usize).collect();
    entry.available_claims -= claim_now;
    FREE_SPIN_POOLS.save(deps.storage, class_id.clone(), &pool)?;

    // Build transfer messages
    let mut messages: Vec<cosmwasm_std::CosmosMsg<coreum_wasm_sdk::deprecated::core::CoreumMsg>> = Vec::new();
    for id in claimed.iter() {
        let nft_send = MsgSend { class_id: class_id.clone(), id: id.clone(), sender: env.contract.address.to_string(), receiver: sender.to_string() }.to_any();
        messages.push(cosmwasm_std::CosmosMsg::Any(nft_send));
    }

    // Encode claimed ids for attribute
    let claimed_attr = format!(
        "[{}]",
        claimed
            .iter()
            .map(|id| format!("\"{}\"", id))
            .collect::<Vec<_>>()
            .join(",")
    );

    Ok(Response::new()
        .add_attribute("method", "claim_nft")
        .add_attribute("class_id", class_id)
        .add_attribute("claimed_count", claim_now.to_string())
        .add_attribute("claimed_ids", claimed_attr)
        .add_messages(messages))
}

// The contract must have been granted authorization to send the NFT before execution or it will fail.
// We will send the NFT to the contract to be able to sell it when someone provides the price.