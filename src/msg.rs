use cosmwasm_schema::cw_serde;
use cosmwasm_std::Coin;
use crate::state::CollectionStats;

#[cw_serde]
pub struct InstantiateMsg {
    pub treasury: String,
    pub fee_percentage: u64, // as decimal (e.g., 0.25 = 25%)
}

#[cw_serde]
pub enum ExecuteMsg {
    OfferNft {
        class_id: String,
        id: String,
        price: Coin,
    },
    AcceptNftOffer {
        class_id: String,
        id: String,
    },
}

#[cw_serde]
pub enum QueryMsg {
    // Query to get NFT offer details
    Offer { class_id: String, id: String },
    // Query to get all offers
    Offers {},
    // Query to get collection statistics
    CollectionStats { class_id: String },
}

#[cw_serde]
pub struct CollectionStatsResponse {
    pub stats: Option<CollectionStats>,
}