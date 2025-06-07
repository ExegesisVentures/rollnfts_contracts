use cosmwasm_schema::cw_serde;
use cosmwasm_std::Coin;
use crate::state::CollectionStats;

#[cw_serde]
pub struct InstantiateMsg {}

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
    UpdateAdmin {
        new_admin: String,
    },
    UpdateTreasury {
        new_treasury: String,
    },
    UpdateFeePercentage {
        new_fee_percentage: u64,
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