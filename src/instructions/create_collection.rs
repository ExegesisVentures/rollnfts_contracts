use cosmwasm_std::{DepsMut, Env, MessageInfo, Response};
use coreum_wasm_sdk::{
    assetnft::Msg as AssetNFTMsg,
    core::CoreumMsg,
};

use crate::{
    error::ContractError,
    state::collections::{Collection, COLLECTIONS},
};

pub fn execute(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    name: String,
    symbol: String,
    uri: String,
    data: Option<cosmwasm_std::Binary>,
) -> Result<Response<CoreumMsg>, ContractError> {
    let data_str = data.clone().map(|b| String::from_utf8(b.to_vec()).unwrap_or_default());
    let collection = Collection {
        name: name.clone(),
        symbol: symbol.clone(),
        uri: uri.clone(),
        data: data_str,
        creator: info.sender.clone(),
    };

    COLLECTIONS.save(deps.storage, symbol.to_string(), &collection)?;

    let msg = AssetNFTMsg::IssueClass {
        name,
        symbol: symbol.clone(),
        description: None,
        uri: Some(uri),
        uri_hash: None,
        data,
        features: None,
        royalty_rate: Some("0".to_string()),
    };

    Ok(Response::new()
        .add_message(CoreumMsg::AssetNFT(msg))
        .add_attribute("method", "create_collection")
        .add_attribute("collection_symbol", symbol))
} 