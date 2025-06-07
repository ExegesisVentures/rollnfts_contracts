use coreum_wasm_sdk::deprecated::core::CoreumResult;
use coreum_wasm_sdk::shim;
use coreum_wasm_sdk::types::cosmos::authz::v1beta1::MsgExec;
use coreum_wasm_sdk::types::cosmos::bank::v1beta1::MsgSend as BankMsg;
use coreum_wasm_sdk::types::cosmos::base::v1beta1::Coin;
use coreum_wasm_sdk::types::cosmos::nft::v1beta1::MsgSend;

#[cfg(not(feature = "library"))]
use cosmwasm_std::entry_point;
use cosmwasm_std::{to_json_binary, Binary, CosmosMsg, Deps, DepsMut, Env, MessageInfo, Response, StdResult};
use cw2::set_contract_version;
use cw_utils::one_coin;
use cosmwasm_schema::cw_serde;

use crate::error::ContractError;
use crate::msg::{ExecuteMsg, InstantiateMsg, QueryMsg, CollectionStatsResponse};
use crate::state::{Offer, NFT_OFFERS, CollectionStats, COLLECTION_STATS, ADMIN, TREASURY, FEE_PERCENTAGE, HOLDERS};

const CONTRACT_NAME: &str = env!("CARGO_PKG_NAME");
const CONTRACT_VERSION: &str = env!("CARGO_PKG_VERSION");

// Add these constants at the top of the file after the existing constants
const DEFAULT_TREASURY: &str = "core17w0x8gmxdd03kztlsnlwp7qhyh3hl7ycenelfy"; // Replace with your desired default treasury address
const DEFAULT_FEE_PERCENTAGE: u64 = 25; // 25% fee (0.25)

#[cw_serde]
pub struct OfferResponse {
    pub offer: Option<Offer>,
}

#[cw_serde]
pub struct OffersResponse {
    pub offers: Vec<(String, String, Offer)>, // (class_id, id, offer)
}

#[cfg_attr(not(feature = "library"), entry_point)]
pub fn instantiate(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    _msg: InstantiateMsg,
) -> Result<Response, ContractError> {
    set_contract_version(deps.storage, CONTRACT_NAME, CONTRACT_VERSION)?;

    // Save the contract admin (the address that instantiated the contract)
    ADMIN.save(deps.storage, &info.sender)?;

    // Validate and save the treasury address
    let treasury = deps.api.addr_validate(DEFAULT_TREASURY)?;
    TREASURY.save(deps.storage, &treasury)?;

    // Validate fee percentage is between 0 and 100
    if DEFAULT_FEE_PERCENTAGE > 100 {
        return Err(ContractError::InvalidFeePercentage {});
    }
    FEE_PERCENTAGE.save(deps.storage, &DEFAULT_FEE_PERCENTAGE)?;

    Ok(Response::new()
        .add_attribute("contract", CONTRACT_NAME)
        .add_attribute("action", "instantiate")
        .add_attribute("admin", info.sender)
        .add_attribute("treasury", treasury)
        .add_attribute("fee", format!("{:.2}", DEFAULT_FEE_PERCENTAGE as f64 / 100.0)))
}

// Helper function to calculate fee amount
fn calculate_fee(amount: u128, fee_percentage: u64) -> u128 {
    // Convert fee_percentage to decimal (e.g., 25 -> 0.25)
    let decimal_fee = fee_percentage as f64 / 100.0;
    // Calculate fee amount
    (amount as f64 * decimal_fee) as u128
}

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
        ExecuteMsg::UpdateAdmin { new_admin } => update_admin(deps, info, new_admin),
        ExecuteMsg::UpdateTreasury { new_treasury } => update_treasury(deps, info, new_treasury),
        ExecuteMsg::UpdateFeePercentage { new_fee_percentage } => {
            update_fee_percentage(deps, info, new_fee_percentage)
        }
    }
}

// Helper function to check if sender is admin
fn assert_admin(deps: &Deps, info: &MessageInfo) -> Result<(), ContractError> {
    let admin = ADMIN.load(deps.storage)?;
    if info.sender != admin {
        return Err(ContractError::Unauthorized {});
    }
    Ok(())
}

// Update admin function
fn update_admin(
    deps: DepsMut,
    info: MessageInfo,
    new_admin: String,
) -> CoreumResult<ContractError> {
    // Check if sender is current admin
    assert_admin(&deps.as_ref(), &info)?;

    // Validate new admin address
    let new_admin_addr = deps.api.addr_validate(&new_admin)?;

    // Update admin
    ADMIN.save(deps.storage, &new_admin_addr)?;

    Ok(Response::new()
        .add_attribute("method", "update_admin")
        .add_attribute("new_admin", new_admin))
}

// Update treasury function
fn update_treasury(
    deps: DepsMut,
    info: MessageInfo,
    new_treasury: String,
) -> CoreumResult<ContractError> {
    // Check if sender is admin
    assert_admin(&deps.as_ref(), &info)?;

    // Validate new treasury address
    let new_treasury_addr = deps.api.addr_validate(&new_treasury)?;

    // Update treasury
    TREASURY.save(deps.storage, &new_treasury_addr)?;

    Ok(Response::new()
        .add_attribute("method", "update_treasury")
        .add_attribute("new_treasury", new_treasury))
}

// Update fee percentage function
fn update_fee_percentage(
    deps: DepsMut,
    info: MessageInfo,
    new_fee_percentage: u64,
) -> CoreumResult<ContractError> {
    // Check if sender is admin
    assert_admin(&deps.as_ref(), &info)?;

    // Validate fee percentage
    if new_fee_percentage > 100 {
        return Err(ContractError::InvalidFeePercentage {});
    }

    // Update fee percentage
    FEE_PERCENTAGE.save(deps.storage, &new_fee_percentage)?;

    Ok(Response::new()
        .add_attribute("method", "update_fee_percentage")
        .add_attribute("new_fee_percentage", new_fee_percentage.to_string()))
}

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

    // Update collection statistics
    let stats = COLLECTION_STATS.may_load(deps.storage, class_id.clone())?;
    let new_stats = match stats {
        Some(mut stats) => {
            // Update floor price if new price is lower
            if price.amount < stats.floor_price.amount {
                stats.last_floor_price = Some(stats.floor_price.clone());
                stats.floor_price = price.clone();
            }
            // Update average price
            let total = stats.average_price.amount.parse::<u128>().unwrap() * stats.listed_count as u128;
            let new_total = total + price.amount.parse::<u128>().unwrap();
            stats.average_price = Coin {
                denom: price.denom.clone(),
                amount: (new_total / (stats.listed_count + 1) as u128).to_string(),
            };
            stats.listed_count += 1;
            stats.total_nfts_listed += 1;
            stats.last_update_time = env.block.time.seconds();
            stats
        }
        None => CollectionStats {
            floor_price: price.clone(),
            average_price: price.clone(),
            listed_count: 1,
            total_nfts_listed: 1,
            total_sales: 0,
            total_volume: Coin {
                denom: price.denom.clone(),
                amount: "0".to_string(),
            },
            unique_holders: 1,
            top_sale_price: Coin {
                denom: price.denom.clone(),
                amount: "0".to_string(),
            },
            last_floor_price: None,
            last_update_time: env.block.time.seconds(),
        },
    };
    COLLECTION_STATS.save(deps.storage, class_id.clone(), &new_stats)?;

    // Update holders list
    let mut holders = HOLDERS.may_load(deps.storage, class_id.clone())?.unwrap_or_default();
    if !holders.contains(&info.sender) {
        holders.push(info.sender.clone());
        HOLDERS.save(deps.storage, class_id.clone(), &holders)?;
    }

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

    // Calculate fee amount
    let price_amount = offer.price.amount.parse::<u128>()?;
    let fee_percentage = FEE_PERCENTAGE.load(deps.storage)?;
    let fee_amount = calculate_fee(price_amount, fee_percentage);
    let seller_amount = price_amount - fee_amount;

    // Clone denom for multiple uses
    let denom = offer.price.denom.clone();

    // Update collection statistics
    let mut stats = COLLECTION_STATS.load(deps.storage, class_id.clone())?;
    
    // Update sales statistics
    stats.total_sales += 1;
    let current_volume = stats.total_volume.amount.parse::<u128>()?;
    stats.total_volume = Coin {
        denom: denom.clone(),
        amount: (current_volume + price_amount).to_string(),
    };

    // Update top sale price if current sale is higher
    let current_top = stats.top_sale_price.amount.parse::<u128>()?;
    if price_amount > current_top {
        stats.top_sale_price = Coin {
            denom: denom.clone(),
            amount: price_amount.to_string(),
        };
    }
    
    // Update average price
    if stats.listed_count > 1 {
        let total = stats.average_price.amount.parse::<u128>().unwrap() * stats.listed_count as u128;
        let new_total = total - offer.price.amount.parse::<u128>().unwrap();
        stats.average_price = Coin {
            denom: offer.price.denom.clone(),
            amount: (new_total / (stats.listed_count - 1) as u128).to_string(),
        };
    } else {
        // If this was the last NFT, keep the stats but set prices to 0
        stats.average_price = Coin {
            denom: offer.price.denom.clone(),
            amount: "0".to_string(),
        };
    }
    stats.listed_count -= 1;

    // Update holders
    let mut holders = HOLDERS.load(deps.storage, class_id.clone())?;
    if !holders.contains(&info.sender) {
        holders.push(info.sender.clone());
        stats.unique_holders += 1;
    }
    HOLDERS.save(deps.storage, class_id.clone(), &holders)?;

    // If this was the floor price, find new floor price
    if offer.price.amount == stats.floor_price.amount {
        let mut new_floor: Option<Coin> = None;
        for item in NFT_OFFERS.range(deps.storage, None, None, cosmwasm_std::Order::Ascending) {
            let ((offer_class_id, _), offer) = item?;
            if offer_class_id == class_id {
                if new_floor.is_none() || offer.price.amount < new_floor.as_ref().unwrap().amount {
                    new_floor = Some(offer.price.clone());
                }
            }
        }
        stats.last_floor_price = Some(stats.floor_price.clone());
        stats.floor_price = new_floor.unwrap_or(Coin {
            denom: offer.price.denom,
            amount: "0".to_string(),
        });
    }

    stats.last_update_time = env.block.time.seconds();
    COLLECTION_STATS.save(deps.storage, class_id.clone(), &stats)?;

    NFT_OFFERS.remove(deps.storage, (class_id.clone(), id.clone()));

    // Send NFT to buyer
    let nft_send = MsgSend {
        class_id,
        id,
        sender: env.contract.address.to_string(),
        receiver: info.sender.to_string(),
    };

    // Send payment to seller (minus fee)
    let send_to_seller = BankMsg {
        from_address: env.contract.address.to_string(),
        to_address: offer.address.to_string(),
        amount: vec![Coin {
            denom: denom.clone(),
            amount: seller_amount.to_string(),
        }],
    };

    // Send fee to treasury
    let treasury = TREASURY.load(deps.storage)?;
    let send_to_treasury = BankMsg {
        from_address: env.contract.address.to_string(),
        to_address: treasury.to_string(),
        amount: vec![Coin {
            denom,
            amount: fee_amount.to_string(),
        }],
    };

    Ok(Response::new()
        .add_attribute("method", "execute_accept_nft_offer")
        .add_attribute("fee_amount", fee_amount.to_string())
        .add_attribute("seller_amount", seller_amount.to_string())
        .add_attribute("total_sales", stats.total_sales.to_string())
        .add_attribute("total_volume", stats.total_volume.amount)
        .add_attribute("unique_holders", stats.unique_holders.to_string())
        .add_attribute("top_sale_price", stats.top_sale_price.amount)
        .add_messages([
            CosmosMsg::Any(nft_send.to_any()),
            CosmosMsg::Any(send_to_seller.to_any()),
            CosmosMsg::Any(send_to_treasury.to_any()),
        ]))
}

#[cfg_attr(not(feature = "library"), entry_point)]
pub fn query(deps: Deps, _env: Env, msg: QueryMsg) -> StdResult<Binary> {
    match msg {
        QueryMsg::Offer { class_id, id } => to_json_binary(&query_offer(deps, class_id, id)?),
        QueryMsg::Offers {} => to_json_binary(&query_offers(deps)?),
        QueryMsg::CollectionStats { class_id } => to_json_binary(&query_collection_stats(deps, class_id)?),
    }
}

fn query_offer(deps: Deps, class_id: String, id: String) -> StdResult<OfferResponse> {
    let offer = NFT_OFFERS.may_load(deps.storage, (class_id, id))?;
    Ok(OfferResponse { offer })
}

fn query_offers(deps: Deps) -> StdResult<OffersResponse> {
    let offers = NFT_OFFERS
        .range(deps.storage, None, None, cosmwasm_std::Order::Ascending)
        .map(|item| {
            let ((class_id, id), offer) = item?;
            Ok((class_id, id, offer))
        })
        .collect::<StdResult<Vec<_>>>()?;
    
    Ok(OffersResponse { offers })
}

fn query_collection_stats(deps: Deps, class_id: String) -> StdResult<CollectionStatsResponse> {
    let stats = COLLECTION_STATS.may_load(deps.storage, class_id)?;
    Ok(CollectionStatsResponse { stats })
}