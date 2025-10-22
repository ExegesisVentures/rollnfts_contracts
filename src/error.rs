use cosmwasm_std::StdError;
use cw_utils::PaymentError;
use thiserror::Error;
use std::num::ParseIntError;

#[derive(Error, Debug)]
pub enum ContractError {
    #[error("{0}")]
    Std(#[from] StdError),

    #[error("Payment error: {0}")]
    Payment(#[from] PaymentError),

    #[error("Need to send exactly the NFT price")]
    InvalidFundsAmount {},

    #[error("Fee percentage must be between 0 and 100 (0% to 100%)")]
    InvalidFeePercentage {},

    #[error("Failed to parse integer: {0}")]
    ParseInt(#[from] ParseIntError),

    #[error("Unauthorized: only admin can perform this action")]
    Unauthorized {},

    #[error("Free spin pool for given class_id does not exist")]
    PoolNotFound {},

    #[error("Free spin pool for given class_id already exists")]
    PoolAlreadyExists {},
}