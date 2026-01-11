use thiserror::Error;

#[derive(Error, Debug)]
pub enum OrderBookError {
    #[error("Order with ID {0} not found")]
    OrderNotFound(u64),
    #[error("Order wih ID {0} already exists")]
    OrderAlreadyExists(u64),
    #[error("Invalid order parameters: {0}")]
    InvalidOrder(String),
    #[error("Insufficient quantity")]
    InsufficientQuantity,
    #[error("Unknown error")]
    Unknown,
}
