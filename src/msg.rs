use cosmwasm_schema::cw_serde;
use cosmwasm_std::Binary;

#[cw_serde]
pub struct InstantiateMsg {}

#[cw_serde]
pub enum ExecuteMsg {
    CreateCollection {
        name: String,
        symbol: String,
        description: Option<String>,
        uri: Option<String>,
        uri_hash: Option<String>,
        data: Option<Binary>,
        features: Option<Vec<i32>>,
        royalty_rate: Option<String>,
    },
    MintMutable {
        class_id: String,
        id: String,
        uri: Option<String>,
        uri_hash: Option<String>,
        data: Option<Binary>,
        recipient: Option<String>,
    },
    MintImmutable {
        class_id: String,
        id: String,
        uri: Option<String>,
        uri_hash: Option<String>,
        data: Option<Binary>,
        recipient: Option<String>,
    },
    ModifyData {
        class_id: String,
        id: String,
        data: Binary,
    },
    Burn {
        class_id: String,
        id: String,
    },
    Freeze {
        class_id: String,
        id: String,
    },
    Unfreeze {
        class_id: String,
        id: String,
    },
    ClassFreeze {
        class_id: String,
        account: String,
    },
    ClassUnfreeze {
        class_id: String,
        account: String,
    },
    AddToWhitelist {
        class_id: String,
        id: String,
        account: String,
    },
    RemoveFromWhitelist {
        class_id: String,
        id: String,
        account: String,
    },
    AddToClassWhitelist {
        class_id: String,
        account: String,
    },
    RemoveFromClassWhitelist {
        class_id: String,
        account: String,
    },
    Send {
        class_id: String,
        id: String,
        receiver: String,
    },
}

#[cw_serde]
pub enum QueryMsg {
    Params {},
    Class { class_id: String },
    Classes { issuer: String },
    Frozen { class_id: String, id: String },
    ClassFrozen { class_id: String, account: String },
    ClassFrozenAccounts { class_id: String },
    Whitelisted { class_id: String, id: String, account: String },
    WhitelistedAccountsForNft { class_id: String, id: String },
    ClassWhitelistedAccounts { class_id: String },
    Balance { class_id: String, owner: String },
    Owner { class_id: String, id: String },
    Supply { class_id: String },
    Nft { class_id: String, id: String },
    Nfts { class_id: String, owner: Option<String> },
    ClassNft { class_id: String },
    ClassesNft {},
    BurntNft { class_id: String, nft_id: String },
    BurntNftsInClass { class_id: String },
    ExternalNft { class_id: String, id: String },
    Creator {},
    CreatorCollections { creator: String },
}