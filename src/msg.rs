use cosmwasm_schema::cw_serde;
use cosmwasm_std::Coin;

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
    DelistNft {
        class_id: String,
        id: String,
    },
    AdminDelistAll {},
    TransferNft {
        class_id: String,
        id: String,
        to_address: String,
    },
}