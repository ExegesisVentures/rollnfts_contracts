use coreum_wasm_sdk::shim;
use coreum_wasm_sdk::types::coreum::asset::nft::v1::{
    self, DataBytes, DataDynamic, DataDynamicIndexedItem, DataDynamicItem, DataEditor,
    MsgAddToClassWhitelist, MsgAddToWhitelist, MsgBurn, MsgClassFreeze, MsgClassUnfreeze,
    MsgFreeze, MsgIssueClass, MsgMint, MsgRemoveFromClassWhitelist, MsgRemoveFromWhitelist,
    MsgUnfreeze, MsgUpdateData, QueryBurntNfTsInClassRequest, QueryBurntNfTsInClassResponse,
    QueryBurntNftRequest, QueryBurntNftResponse, QueryClassFrozenAccountsRequest,
    QueryClassFrozenAccountsResponse, QueryClassFrozenRequest, QueryClassFrozenResponse,
    QueryClassWhitelistedAccountsRequest, QueryClassWhitelistedAccountsResponse,
    QueryFrozenRequest, QueryFrozenResponse, QueryParamsRequest, QueryParamsResponse,
    QueryWhitelistedAccountsForNftRequest, QueryWhitelistedAccountsForNftResponse,
    QueryWhitelistedRequest, QueryWhitelistedResponse,
};
use coreum_wasm_sdk::types::cosmos::nft::v1beta1::{
    self, QueryBalanceRequest, QueryBalanceResponse, QueryNfTsRequest, QueryNfTsResponse,
    QueryNftRequest, QueryNftResponse, QueryOwnerRequest, QueryOwnerResponse, QuerySupplyRequest,
    QuerySupplyResponse,
};
use coreum_wasm_sdk::types::cosmos::base::query::v1beta1::PageRequest;
use coreum_wasm_sdk::types::cosmos::nft::v1beta1::MsgSend;
use cosmwasm_schema::cw_serde;
use cosmwasm_std::{
    entry_point, to_json_binary, Binary, CosmosMsg, Deps, DepsMut, Env, MessageInfo, Response,
    StdResult,
};
use cw2::set_contract_version;
use cw_ownable::{assert_owner, initialize_owner};

use crate::error::ContractError;
use crate::msg::{ExecuteMsg, InstantiateMsg, QueryMsg};
use crate::state::{COLLECTIONS, CREATOR_COLLECTIONS, CollectionInfo};
// version info for migration info
const CONTRACT_NAME: &str = env!("CARGO_PKG_NAME");
const CONTRACT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[cw_serde]
pub struct CreatorResponse {
    pub creator: String,
}

#[cw_serde]
pub struct CreatorCollectionsResponse {
    pub collections: Vec<String>,
}

// ********** Instantiate **********

#[cfg_attr(not(feature = "library"), entry_point)]
pub fn instantiate(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    _msg: InstantiateMsg,
) -> Result<Response, ContractError> {
    set_contract_version(deps.storage, CONTRACT_NAME, CONTRACT_VERSION)?;
    initialize_owner(deps.storage, deps.api, Some(info.sender.as_ref()))?;

    Ok(Response::new()
        .add_attribute("method", "instantiate")
        .add_attribute("owner", info.sender))
}

// ********** Execute **********

#[cfg_attr(not(feature = "library"), entry_point)]
pub fn execute(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    msg: ExecuteMsg,
) -> Result<Response, ContractError> {
    match msg {
        ExecuteMsg::CreateCollection {
            name,
            symbol,
            description,
            uri,
            uri_hash,
            data,
            features,
            royalty_rate,
        } => create_collection(
            deps,
            env,
            info,
            name,
            symbol,
            description,
            uri,
            uri_hash,
            data,
            features,
            royalty_rate,
        ),
        ExecuteMsg::MintImmutable {
            class_id,
            id,
            uri,
            uri_hash,
            data,
            recipient,
        } => mint_immutable(deps, info, env, class_id, id, uri, uri_hash, data, recipient),
        ExecuteMsg::MintMutable {
            class_id,
            id,
            uri,
            uri_hash,
            data,
            recipient,
        } => mint_mutable(deps, info, env, class_id, id, uri, uri_hash, data, recipient),
        ExecuteMsg::Burn { class_id, id } => burn(deps, env, info, class_id, id),
        ExecuteMsg::Freeze { class_id, id } => freeze(deps, env, info, class_id, id),
        ExecuteMsg::Unfreeze { class_id, id } => unfreeze(deps, env, info, class_id, id),
        ExecuteMsg::AddToWhitelist { class_id, id, account } => {
            add_to_white_list(deps, env, info, class_id, id, account)
        }
        ExecuteMsg::RemoveFromWhitelist { class_id, id, account } => {
            remove_from_white_list(deps, env, info, class_id, id, account)
        }
        ExecuteMsg::Send { class_id, id, receiver } => send(deps, env, info, class_id, id, receiver),
        ExecuteMsg::ClassFreeze { class_id, account } => class_freeze(deps, env, info, class_id, account),
        ExecuteMsg::ClassUnfreeze { class_id, account } => class_unfreeze(deps, env, info, class_id, account),
        ExecuteMsg::AddToClassWhitelist { class_id, account } => {
            add_to_class_whitelist(deps, env, info, class_id, account)
        }
        ExecuteMsg::RemoveFromClassWhitelist { class_id, account } => {
            remove_from_class_whitelist(deps, env, info, class_id, account)
        }
        ExecuteMsg::ModifyData { class_id, id, data } => modify_data(deps, info, env, class_id, id, data),
    }
}

// ********** Transactions **********

#[allow(clippy::too_many_arguments)]
fn mint_immutable(
    deps: DepsMut,
    info: MessageInfo,
    env: Env,
    class_id: String,
    id: String,
    uri: Option<String>,
    uri_hash: Option<String>,
    data: Option<Binary>,
    recipient: Option<String>,
) -> Result<Response, ContractError> {
    /// assert_owner(deps.storage, &info.sender)?;

    let data = data.map(|data| {
        DataBytes {
            data: data.to_vec(),
        }
        .to_any()
    });

    let mint = MsgMint {
        sender: env.contract.address.to_string(),
        class_id: class_id.clone(),
        id: id.clone(),
        uri: uri.unwrap_or_default(),
        uri_hash: uri_hash.unwrap_or_default(),
        data: data.map(|d| shim::Any {
            type_url: d.type_url,
            value: d.value.to_vec(),
        }),
        recipient: recipient.unwrap_or_default(),
    };

    Ok(Response::new()
        .add_attribute("method", "mint_immutable")
        .add_attribute("class_id", class_id)
        .add_attribute("id", id)
        .add_message(CosmosMsg::Any(mint.to_any())))
}

#[allow(clippy::too_many_arguments)]
fn mint_mutable(
    deps: DepsMut,
    info: MessageInfo,
    env: Env,
    class_id: String,
    id: String,
    uri: Option<String>,
    uri_hash: Option<String>,
    data: Option<Binary>,
    recipient: Option<String>,
) -> Result<Response, ContractError> {
    // assert_owner(deps.storage, &info.sender)?;

    let data = data.map(|data| {
        DataDynamic {
            items: [DataDynamicItem {
                editors: [DataEditor::Admin as i32, DataEditor::Owner as i32].to_vec(),
                data: data.to_vec(),
            }]
            .to_vec(),
        }
        .to_any()
    });

    let mint = MsgMint {
        sender: env.contract.address.to_string(),
        class_id: class_id.clone(),
        id: id.clone(),
        uri: uri.unwrap_or_default(),
        uri_hash: uri_hash.unwrap_or_default(),
        data: data.map(|d| shim::Any {
            type_url: d.type_url,
            value: d.value.to_vec(),
        }),
        recipient: recipient.unwrap_or_default(),
    };

    Ok(Response::new()
        .add_attribute("method", "mint_mutable")
        .add_attribute("class_id", class_id)
        .add_attribute("id", id)
        .add_message(CosmosMsg::Any(mint.to_any())))
}

fn modify_data(
    deps: DepsMut,
    info: MessageInfo,
    env: Env,
    class_id: String,
    id: String,
    data: Binary,
) -> Result<Response, ContractError> {
    // assert_owner(deps.storage, &info.sender)?;

    let modify_data = MsgUpdateData {
        sender: env.contract.address.to_string(),
        class_id: class_id.clone(),
        id: id.clone(),
        items: [DataDynamicIndexedItem {
            index: 0,
            data: data.to_vec(),
        }]
        .to_vec(),
    };

    Ok(Response::new()
        .add_attribute("method", "modify_data")
        .add_attribute("class_id", class_id)
        .add_attribute("id", id)
        .add_message(CosmosMsg::Any(modify_data.to_any())))
}

fn burn(deps: DepsMut, env: Env, info: MessageInfo, class_id: String, id: String) -> Result<Response, ContractError> {
    // assert_owner(deps.storage, &info.sender)?;

    let burn = MsgBurn {
        sender: env.contract.address.to_string(),
        class_id: class_id.clone(),
        id: id.clone(),
    };

    Ok(Response::new()
        .add_attribute("method", "burn")
        .add_attribute("class_id", class_id)
        .add_attribute("id", id)
        .add_message(CosmosMsg::Any(burn.to_any())))
}

fn freeze(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    class_id: String,
    id: String,
) -> Result<Response, ContractError> {
    // assert_owner(deps.storage, &info.sender)?;

    let freeze = MsgFreeze {
        sender: env.contract.address.to_string(),
        class_id: class_id.clone(),
        id: id.clone(),
    };

    Ok(Response::new()
        .add_attribute("method", "freeze")
        .add_attribute("class_id", class_id)
        .add_attribute("id", id)
        .add_message(CosmosMsg::Any(freeze.to_any())))
}

fn unfreeze(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    class_id: String,
    id: String,
) -> Result<Response, ContractError> {
    // assert_owner(deps.storage, &info.sender)?;

    let unfreeze = MsgUnfreeze {
        sender: env.contract.address.to_string(),
        class_id: class_id.clone(),
        id: id.clone(),
    };

    Ok(Response::new()
        .add_attribute("method", "unfreeze")
        .add_attribute("class_id", class_id)
        .add_attribute("id", id)
        .add_message(CosmosMsg::Any(unfreeze.to_any())))
}

fn add_to_white_list(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    class_id: String,
    id: String,
    account: String,
) -> Result<Response, ContractError> {
    // assert_owner(deps.storage, &info.sender)?;

    let add_to_whitelist = MsgAddToWhitelist {
        sender: env.contract.address.to_string(),
        class_id: class_id.clone(),
        id: id.clone(),
        account: account.clone(),
    };

    Ok(Response::new()
        .add_attribute("method", "add_to_white_list")
        .add_attribute("class_id", class_id)
        .add_attribute("id", id)
        .add_message(CosmosMsg::Any(add_to_whitelist.to_any())))
}

fn remove_from_white_list(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    class_id: String,
    id: String,
    account: String,
) -> Result<Response, ContractError> {
    // assert_owner(deps.storage, &info.sender)?;

    let remove_from_whitelist = MsgRemoveFromWhitelist {
        sender: env.contract.address.to_string(),
        class_id: class_id.clone(),
        id: id.clone(),
        account: account.clone(),
    };

    Ok(Response::new()
        .add_attribute("method", "remove_from_white_list")
        .add_attribute("class_id", class_id)
        .add_attribute("id", id)
        .add_message(CosmosMsg::Any(remove_from_whitelist.to_any())))
}

fn send(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    class_id: String,
    id: String,
    receiver: String,
) -> Result<Response, ContractError> {
    assert_owner(deps.storage, &info.sender)?;

    let send = MsgSend {
        sender: env.contract.address.to_string(),
        class_id: class_id.clone(),
        id: id.clone(),
        receiver: receiver.clone(),
    };

    Ok(Response::new()
        .add_attribute("method", "send")
        .add_attribute("class_id", class_id)
        .add_attribute("id", id)
        .add_message(CosmosMsg::Any(send.to_any())))
}

fn class_freeze(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    class_id: String,
    account: String,
) -> Result<Response, ContractError> {
    // assert_owner(deps.storage, &info.sender)?;

    let class_freeze = MsgClassFreeze {
        sender: env.contract.address.to_string(),
        class_id: class_id.clone(),
        account: account.clone(),
    };

    Ok(Response::new()
        .add_attribute("method", "class_freeze")
        .add_attribute("class_id", class_id)
        .add_attribute("account", account)
        .add_message(CosmosMsg::Any(class_freeze.to_any())))
}

fn class_unfreeze(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    class_id: String,
    account: String,
) -> Result<Response, ContractError> {
    // assert_owner(deps.storage, &info.sender)?;

    let class_unfreeze = MsgClassUnfreeze {
        sender: env.contract.address.to_string(),
        class_id: class_id.clone(),
        account: account.clone(),
    };

    Ok(Response::new()
        .add_attribute("method", "class_unfreeze")
        .add_attribute("class_id", class_id)
        .add_attribute("account", account)
        .add_message(CosmosMsg::Any(class_unfreeze.to_any())))
}

fn add_to_class_whitelist(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    class_id: String,
    account: String,
) -> Result<Response, ContractError> {
    // assert_owner(deps.storage, &info.sender)?;

    let add_to_class_whitelist = MsgAddToClassWhitelist {
        sender: env.contract.address.to_string(),
        class_id: class_id.clone(),
        account: account.clone(),
    };

    Ok(Response::new()
        .add_attribute("method", "add_to_class_whitelist")
        .add_attribute("class_id", class_id)
        .add_attribute("account", account)
        .add_message(CosmosMsg::Any(add_to_class_whitelist.to_any())))
}

fn remove_from_class_whitelist(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    class_id: String,
    account: String,
) -> Result<Response, ContractError> {
    // assert_owner(deps.storage, &info.sender)?;

    let remove_from_class_whitelist = MsgRemoveFromClassWhitelist {
        sender: env.contract.address.to_string(),
        class_id: class_id.clone(),
        account: account.clone(),
    };

    Ok(Response::new()
        .add_attribute("method", "remove_from_class_whitelist")
        .add_attribute("class_id", class_id)
        .add_attribute("account", account)
        .add_message(CosmosMsg::Any(remove_from_class_whitelist.to_any())))
}

fn create_collection(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    name: String,
    symbol: String,
    description: Option<String>,
    uri: Option<String>,
    uri_hash: Option<String>,
    data: Option<Binary>,
    features: Option<Vec<i32>>,
    royalty_rate: Option<String>,
) -> Result<Response, ContractError> {
    let data = data.map(|data| {
        DataBytes {
            data: data.to_vec(),
        }
        .to_any()
    });

    let issue = MsgIssueClass {
        issuer: env.contract.address.to_string(),
        name: name.clone(),
        symbol: symbol.clone(),
        description: description.clone().unwrap_or_default(),
        uri: uri.clone().unwrap_or_default(),
        uri_hash: uri_hash.clone().unwrap_or_default(),
        data: data.map(|d| shim::Any {
            type_url: d.type_url,
            value: d.value.to_vec(),
        }),
        features: features.clone().unwrap_or_default(),
        royalty_rate: royalty_rate.clone().unwrap_or_default(),
    };

    let class_id = format!("{}-{}", symbol, env.contract.address).to_lowercase();

    // Save collection info
    COLLECTIONS.save(
        deps.storage,
        &class_id,
        &CollectionInfo {
            name: name.clone(),
            symbol: symbol.clone(),
            description: description.unwrap_or_default(),
            uri: uri.unwrap_or_default(),
            uri_hash: uri_hash.unwrap_or_default(),
            features: features.unwrap_or_default(),
            royalty_rate: royalty_rate.unwrap_or_default(),
        },
    )?;

    // Add this collection to creator's collections list
    CREATOR_COLLECTIONS.update(
        deps.storage,
        &info.sender,
        |collections| -> Result<Vec<String>, ContractError> {
            let mut collections = collections.unwrap_or_default();
            collections.push(class_id.clone());
            Ok(collections)
        },
    )?;

    Ok(Response::new()
        .add_attribute("method", "create_collection")
        .add_attribute("creator", info.sender)
        .add_attribute("class_id", class_id.clone())
        .add_message(CosmosMsg::Any(issue.to_any())))
}

// ********** Queries **********

#[cfg_attr(not(feature = "library"), entry_point)]
pub fn query(deps: Deps, _env: Env, msg: QueryMsg) -> StdResult<Binary> {
    match msg {
        QueryMsg::Params {} => to_json_binary(&query_params(deps)?),
        QueryMsg::Class { class_id } => to_json_binary(&query_class(deps, class_id)?),
        QueryMsg::Classes { issuer } => to_json_binary(&query_classes(deps, issuer)?),
        QueryMsg::Frozen { class_id, id } => to_json_binary(&query_frozen(deps, class_id, id)?),
        QueryMsg::ClassFrozen { class_id, account } => to_json_binary(&query_class_frozen(deps, class_id, account)?),
        QueryMsg::ClassFrozenAccounts { class_id } => to_json_binary(&query_class_frozen_accounts(deps, class_id)?),
        QueryMsg::Whitelisted { class_id, id, account } => {
            to_json_binary(&query_whitelisted(deps, class_id, id, account)?)
        }
        QueryMsg::WhitelistedAccountsForNft { class_id, id } => {
            to_json_binary(&query_whitelisted_accounts_for_nft(deps, class_id, id)?)
        }
        QueryMsg::ClassWhitelistedAccounts { class_id } => {
            to_json_binary(&query_class_whitelisted_accounts(deps, class_id)?)
        }
        QueryMsg::Balance { class_id, owner } => to_json_binary(&query_balance(deps, class_id, owner)?),
        QueryMsg::Owner { class_id, id } => to_json_binary(&query_owner(deps, class_id, id)?),
        QueryMsg::Supply { class_id } => to_json_binary(&query_supply(deps, class_id)?),
        QueryMsg::Nft { class_id, id } => to_json_binary(&query_nft(deps, class_id, id)?),
        QueryMsg::Nfts { class_id, owner } => to_json_binary(&query_nfts(deps, class_id, owner)?),
        QueryMsg::ClassNft { class_id } => to_json_binary(&query_nft_class(deps, class_id)?),
        QueryMsg::ClassesNft {} => to_json_binary(&query_nft_classes(deps)?),
        QueryMsg::BurntNft { class_id, nft_id } => to_json_binary(&query_burnt_nft(deps, class_id, nft_id)?),
        QueryMsg::BurntNftsInClass { class_id } => to_json_binary(&query_burnt_nfts_in_class(deps, class_id)?),
        QueryMsg::ExternalNft { class_id, id } => {
            to_json_binary(&query_external_nft(deps, class_id, id)?)
        }
        QueryMsg::Creator {} => to_json_binary(&query_creator(deps)?),
        QueryMsg::CreatorCollections { creator } => {
            to_json_binary(&query_creator_collections(deps, creator)?)
        }
    }
}

fn query_params(deps: Deps) -> StdResult<QueryParamsResponse> {
    let req = QueryParamsRequest {};
    req.query(&deps.querier)
}

fn query_class(deps: Deps, class_id: String) -> StdResult<v1::QueryClassResponse> {
    let req = v1::QueryClassRequest { id: class_id };
    req.query(&deps.querier)
}

fn query_classes(deps: Deps, issuer: String) -> StdResult<v1::QueryClassesResponse> {
    let mut pagination = None;
    let mut classes = vec![];
    let mut res: v1::QueryClassesResponse;
    loop {
        let req = v1::QueryClassesRequest {
            pagination,
            issuer: issuer.clone(),
        };
        res = req.query(&deps.querier)?;
        classes.append(&mut res.classes);
        let next_key = res.pagination.clone().and_then(|p| p.next_key);
        if next_key.is_none() {
            break;
        } else {
            pagination = Some(PageRequest {
                key: next_key.unwrap(),
                offset: 0,
                limit: 0,
                count_total: false,
                reverse: false,
            })
        }
    }
    let res = v1::QueryClassesResponse {
        pagination: res.pagination,
        classes,
    };
    Ok(res)
}

fn query_frozen(deps: Deps, class_id: String, id: String) -> StdResult<QueryFrozenResponse> {
    let req = QueryFrozenRequest { id, class_id };
    req.query(&deps.querier)
}

fn query_whitelisted(
    deps: Deps,
    class_id: String,
    id: String,
    account: String,
) -> StdResult<QueryWhitelistedResponse> {
    let req = QueryWhitelistedRequest {
        id,
        class_id,
        account,
    };
    req.query(&deps.querier)
}

fn query_whitelisted_accounts_for_nft(
    deps: Deps,
    class_id: String,
    id: String,
) -> StdResult<QueryWhitelistedAccountsForNftResponse> {
    let mut pagination = None;
    let mut accounts = vec![];
    let mut res: QueryWhitelistedAccountsForNftResponse;
    loop {
        let req = QueryWhitelistedAccountsForNftRequest {
            pagination,
            id: id.clone(),
            class_id: class_id.clone(),
        };
        res = req.query(&deps.querier)?;
        accounts.append(&mut res.accounts);
        let next_key = res.pagination.clone().and_then(|p| p.next_key);
        if next_key.is_none() {
            break;
        } else {
            pagination = Some(PageRequest {
                key: next_key.unwrap(),
                offset: 0,
                limit: 0,
                count_total: false,
                reverse: false,
            })
        }
    }
    let res = QueryWhitelistedAccountsForNftResponse {
        pagination: res.pagination,
        accounts,
    };
    Ok(res)
}

fn query_burnt_nft(deps: Deps, class_id: String, nft_id: String) -> StdResult<QueryBurntNftResponse> {
    let req = QueryBurntNftRequest { class_id, nft_id };
    req.query(&deps.querier)
}

fn query_burnt_nfts_in_class(deps: Deps, class_id: String) -> StdResult<QueryBurntNfTsInClassResponse> {
    let mut pagination = None;
    let mut nft_ids = vec![];
    let mut res: QueryBurntNfTsInClassResponse;
    loop {
        let req = QueryBurntNfTsInClassRequest {
            pagination,
            class_id: class_id.clone(),
        };
        res = req.query(&deps.querier)?;
        nft_ids.append(&mut res.nft_ids);
        let next_key = res.pagination.clone().and_then(|p| p.next_key);
        if next_key.is_none() {
            break;
        } else {
            pagination = Some(PageRequest {
                key: next_key.unwrap(),
                offset: 0,
                limit: 0,
                count_total: false,
                reverse: false,
            })
        }
    }
    let res = QueryBurntNfTsInClassResponse {
        pagination: res.pagination,
        nft_ids,
    };
    Ok(res)
}

fn query_class_frozen(deps: Deps, class_id: String, account: String) -> StdResult<QueryClassFrozenResponse> {
    let req = QueryClassFrozenRequest { class_id, account };
    req.query(&deps.querier)
}

fn query_class_frozen_accounts(deps: Deps, class_id: String) -> StdResult<QueryClassFrozenAccountsResponse> {
    let mut pagination = None;
    let mut accounts = vec![];
    let mut res: QueryClassFrozenAccountsResponse;
    loop {
        let req = QueryClassFrozenAccountsRequest {
            pagination,
            class_id: class_id.clone(),
        };
        res = req.query(&deps.querier)?;
        accounts.append(&mut res.accounts);
        let next_key = res.pagination.clone().and_then(|p| p.next_key);
        if next_key.is_none() {
            break;
        } else {
            pagination = Some(PageRequest {
                key: next_key.unwrap(),
                offset: 0,
                limit: 0,
                count_total: false,
                reverse: false,
            })
        }
    }
    let res = QueryClassFrozenAccountsResponse {
        pagination: res.pagination,
        accounts,
    };
    Ok(res)
}

fn query_class_whitelisted_accounts(
    deps: Deps,
    class_id: String,
) -> StdResult<QueryClassWhitelistedAccountsResponse> {
    let mut pagination = None;
    let mut accounts = vec![];
    let mut res: QueryClassWhitelistedAccountsResponse;
    loop {
        let req = QueryClassWhitelistedAccountsRequest {
            pagination,
            class_id: class_id.clone(),
        };
        res = req.query(&deps.querier)?;
        accounts.append(&mut res.accounts);
        let next_key = res.pagination.clone().and_then(|p| p.next_key);
        if next_key.is_none() {
            break;
        } else {
            pagination = Some(PageRequest {
                key: next_key.unwrap(),
                offset: 0,
                limit: 0,
                count_total: false,
                reverse: false,
            })
        }
    }
    let res = QueryClassWhitelistedAccountsResponse {
        pagination: res.pagination,
        accounts,
    };
    Ok(res)
}

// ********** NFT **********

fn query_balance(deps: Deps, class_id: String, owner: String) -> StdResult<QueryBalanceResponse> {
    let req = QueryBalanceRequest { class_id, owner };
    req.query(&deps.querier)
}

fn query_owner(deps: Deps, class_id: String, id: String) -> StdResult<QueryOwnerResponse> {
    let req = QueryOwnerRequest { class_id, id };
    req.query(&deps.querier)
}

fn query_supply(deps: Deps, class_id: String) -> StdResult<QuerySupplyResponse> {
    let req = QuerySupplyRequest { class_id };
    req.query(&deps.querier)
}

fn query_nft(deps: Deps, class_id: String, id: String) -> StdResult<QueryNftResponse> {
    let req = QueryNftRequest { class_id, id };
    req.query(&deps.querier)
}

fn query_nfts(deps: Deps, class_id: String, owner: Option<String>) -> StdResult<QueryNfTsResponse> {
    let mut pagination = None;
    let mut nfts = vec![];
    let mut res: QueryNfTsResponse;
    if owner.is_none() {
        loop {
            let req = QueryNfTsRequest {
                class_id: class_id.clone(),
                owner: "".to_string(),
                pagination,
            };
            res = req.query(&deps.querier)?;
            nfts.append(&mut res.nfts);
            let next_key = res.pagination.clone().and_then(|p| p.next_key);
            if next_key.is_none() {
                break;
            } else {
                pagination = Some(PageRequest {
                    key: next_key.unwrap(),
                    offset: 0,
                    limit: 0,
                    count_total: false,
                    reverse: false,
                })
            }
        }
        let res = QueryNfTsResponse {
            nfts,
            pagination: res.pagination,
        };
        Ok(res)
    } else {
        loop {
            let req = QueryNfTsRequest {
                class_id: "".to_string(),
                owner: owner.clone().unwrap(),
                pagination,
            };
            res = req.query(&deps.querier)?;
            nfts.append(&mut res.nfts);
            let next_key = res.pagination.clone().and_then(|p| p.next_key);
            if next_key.is_none() {
                break;
            } else {
                pagination = Some(PageRequest {
                    key: next_key.unwrap(),
                    offset: 0,
                    limit: 0,
                    count_total: false,
                    reverse: false,
                })
            }
        }
        let res = QueryNfTsResponse {
            nfts,
            pagination: res.pagination,
        };
        Ok(res)
    }
}

fn query_nft_class(deps: Deps, class_id: String) -> StdResult<v1beta1::QueryClassResponse> {
    let req = v1beta1::QueryClassRequest { class_id };
    req.query(&deps.querier)
}

fn query_nft_classes(deps: Deps) -> StdResult<v1beta1::QueryClassesResponse> {
    let mut pagination = None;
    let mut classes = vec![];
    let mut res: v1beta1::QueryClassesResponse;
    loop {
        let req = v1beta1::QueryClassesRequest { pagination };
        res = req.query(&deps.querier)?;
        classes.append(&mut res.classes);
        let next_key = res.pagination.clone().and_then(|p| p.next_key);
        if next_key.is_none() {
            break;
        } else {
            pagination = Some(PageRequest {
                key: next_key.unwrap(),
                offset: 0,
                limit: 0,
                count_total: false,
                reverse: false,
            })
        }
    }
    let res = v1beta1::QueryClassesResponse {
        classes,
        pagination: res.pagination,
    };
    Ok(res)
}

fn query_external_nft(deps: Deps, class_id: String, id: String) -> StdResult<QueryNftResponse> {
    let req = QueryNftRequest { class_id, id };
    req.query(&deps.querier)
}

fn query_creator(deps: Deps) -> StdResult<CreatorResponse> {
    // Get the first collection's creator from CREATOR_COLLECTIONS
    let collections = CREATOR_COLLECTIONS
        .range(deps.storage, None, None, cosmwasm_std::Order::Ascending)
        .next()
        .ok_or_else(|| cosmwasm_std::StdError::generic_err("No creator found"))??;

    Ok(CreatorResponse {
        creator: collections.0.to_string(),
    })
}

fn query_creator_collections(deps: Deps, creator: String) -> StdResult<CreatorCollectionsResponse> {
    let creator_addr = deps.api.addr_validate(&creator)?;
    let collections = CREATOR_COLLECTIONS
        .may_load(deps.storage, &creator_addr)?
        .ok_or_else(|| cosmwasm_std::StdError::generic_err(format!("No collections found for creator {}", creator)))?;
    
    Ok(CreatorCollectionsResponse { collections })
}