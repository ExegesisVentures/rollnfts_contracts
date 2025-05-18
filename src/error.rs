use cosmwasm_std::StdError;
use thiserror::Error;

#[derive(Error, Debug, PartialEq)]
pub enum ContractError {
    #[error("{0}")]
    Std(#[from] StdError),

    #[error("Unauthorized")]
    Unauthorized {},

    #[error("Collection already exists")]
    CollectionExists {},

    #[error("Collection not found")]
    CollectionNotFound {},

    #[error("NFT already exists")]
    NFTAlreadyExists {},

    #[error("NFT not found")]
    NFTNotFound {},

    #[error("Invalid URI format")]
    InvalidUri {},

    #[error("Invalid URI hash format")]
    InvalidUriHash {},

    #[error("Data too large")]
    DataTooLarge {},

    #[error("Collection is frozen")]
    CollectionFrozen {},

    #[error("Arithmetic overflow")]
    Overflow {},
} 