use cosmwasm_schema::cw_serde;
use cosmwasm_std::Coin;

#[cw_serde]
pub struct InstantiateMsg {}

#[cw_serde]
pub enum ExecuteMsg {
    CreateLaunchpad {
        class_id: String,
        owner: String,
        price: Coin,
    },
    DepositNft {
        class_id: String,
        id: String,
    },
    WithdrawAllNfts {
        class_id: String,
    },
    BuyNfts {
        class_id: String,
        quantity: u32,
    },
    RemoveNft {
        class_id: String,
        id: String,
    },
}