use crate::engine::orderbook::OrderBook;
use crate::models::{Order, Trade};
use crate::error::OrderBookError;

pub enum MatchingEvent {
    OrderPlaced(Order),
    OrderFilled(Trade),
    // ... canceled, partial etc
}

pub struct MatchingEngine {
    pub orderbook: OrderBook,
}

impl MatchingEngine {
    pub fn new() -> Self {
        Self {
            orderbook: OrderBook::new(),
        }
    }

    pub fn place_order(&mut self, order: Order) -> Result<Vec<Trade>, OrderBookError> {
        let (trades, _) = self.orderbook.process_order(order)?;
        Ok(trades)
    }
}
