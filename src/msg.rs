use cosmwasm_schema::cw_serde;

#[cw_serde]
pub struct InstantiateMsg {}

#[cw_serde]
pub enum ExecuteMsg {
    CreateFreeSpin {
        class_id: String,
        owner: String,
        nfts: Vec<String>,
        #[serde(rename = "claimersWalletAddresses")]
        claimers_wallet_addresses: Vec<ClaimerWalletInput>,
    },
    PauseSpin { class_id: String },
    ResumeSpin { class_id: String },
    ClaimNft { class_id: String },
    AddNfts { class_id: String, nfts: Vec<String> },
    WithdrawAllNfts { class_id: String },
}

#[cw_serde]
pub enum QueryMsg {
    ListSpins {},
}

#[cw_serde]
pub struct SpinSummary {
    pub class_id: String,
    pub owner: String,
    pub paused: bool,
    pub nfts_count: u32,
    pub claimers_count: u32,
}

#[cw_serde]
pub struct ListSpinsResponse {
    pub spins: Vec<SpinSummary>,
}

#[cw_serde]
pub struct ClaimerWalletInput {
    #[serde(rename = "claimerWalletAddress")]
    pub claimer_wallet_address: String,
    #[serde(rename = "availableClaims")]
    pub available_claims: u32,
}