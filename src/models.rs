use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Side {
    Bid,
    Ask,
}

impl Side {
    pub fn opposite(&self) -> Self {
        match self {
            Side::Bid => Side::Ask,
            Side::Ask => Side::Bid,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OrderType {
    Limit,
    Market,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Order {
    pub id: u64,
    pub side: Side,
    pub order_type: OrderType,
    pub price: Decimal,
    pub quantity: Decimal,
    /// Initial quantity ordered
    pub initial_quantity: Decimal,
    /// Remaining quantity to be filled
    pub remaining_quantity: Decimal,
    pub timestamp: DateTime<Utc>,
    pub user_id: u64,
}

impl Order {
    pub fn new(id: u64, user_id: u64, side: Side, order_type: OrderType, price: Decimal, quantity: Decimal) -> Self {
        Self {
            id,
            user_id,
            side,
            order_type,
            price,
            quantity,
            initial_quantity: quantity,
            remaining_quantity: quantity,
            timestamp: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Trade {
    pub maker_order_id: u64,
    pub taker_order_id: u64,
    pub price: Decimal,
    pub quantity: Decimal,
    pub timestamp: DateTime<Utc>,
}
