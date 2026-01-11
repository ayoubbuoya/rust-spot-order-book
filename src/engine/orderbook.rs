use crate::models::{Order, Side, Trade};
use crate::error::OrderBookError;
use rust_decimal::Decimal;
use chrono::Utc;
use std::collections::{BTreeMap, HashMap, VecDeque};

#[derive(Debug)]
pub struct OrderBook {
    /// Bids: Buy orders. Sorted by Price.
    /// Accessing `bids.iter().next_back()` gives the highest bid (Best Bid).
    /// Or use `rev()` on iterator.
    pub bids: BTreeMap<Decimal, VecDeque<u64>>, 
    
    /// Asks: Sell orders. Sorted by Price.
    /// Accessing `asks.iter().next()` gives the lowest ask (Best Ask).
    pub asks: BTreeMap<Decimal, VecDeque<u64>>,
    
    /// Fast lookup for orders by ID.
    pub orders: HashMap<u64, Order>,
}

impl OrderBook {
    pub fn new() -> Self {
        Self {
            bids: BTreeMap::new(),
            asks: BTreeMap::new(),
            orders: HashMap::new(),
        }
    }

    /// Add an order to the book.
    /// Returns Ok(()) if successful.
    pub fn add_order(&mut self, order: Order) -> Result<(), OrderBookError> {
        if self.orders.contains_key(&order.id) {
            return Err(OrderBookError::OrderAlreadyExists(order.id));
        }

        let price = order.price;
        let side = order.side;
        let id = order.id;

        self.orders.insert(id, order);

        match side {
            Side::Bid => {
                self.bids.entry(price).or_default().push_back(id);
            }
            Side::Ask => {
                self.asks.entry(price).or_default().push_back(id);
            }
        }
        
        Ok(())
    }

    /// Remove an order from the book.
    /// Returns the removed Order or error.
    pub fn remove_order(&mut self, order_id: u64) -> Result<Order, OrderBookError> {
        // 1. Remove from map to take ownership
        let order = self.orders.remove(&order_id)
            .ok_or(OrderBookError::OrderNotFound(order_id))?;

        // 2. Remove from BTreeMap
        // We know the price and side, so we can go directly to the bucket
        let price = order.price;
        let side = order.side;

        let should_remove_level = {
            let book_side = match side {
                Side::Bid => &mut self.bids,
                Side::Ask => &mut self.asks,
            };

            if let Some(queue) = book_side.get_mut(&price) {
                // O(N) scan to remove. In high perf system, we might use lazy delete,
                // but strict removal is cleaner for this stage.
                if let Some(pos) = queue.iter().position(|&x| x == order_id) {
                    queue.remove(pos);
                }
                queue.is_empty()
            } else {
                false // Should not happen if data consistency is maintained
            }
        };

        // Cleanup empty price levels to keep iteration fast
        if should_remove_level {
            match side {
                Side::Bid => { self.bids.remove(&price); },
                Side::Ask => { self.asks.remove(&price); },
            }
        }

        Ok(order)
    }

    /// Get reference to an order
    pub fn get_order(&self, order_id: u64) -> Option<&Order> {
        self.orders.get(&order_id)
    }

    /// Helper to get Best Bid price
    pub fn best_bid(&self) -> Option<Decimal> {
        self.bids.keys().next_back().cloned()
    }

    /// Process an incoming order.
    /// Returns a tuple: (Executed Trades, Remaining Order (if not fully filled and should be added))
    pub fn process_order(&mut self, mut order: Order) -> Result<(Vec<Trade>, Option<Order>), OrderBookError> {
        let mut trades = Vec::new();

        // 1. Try to match against opposite side
        match order.side {
            Side::Bid => {
                self.match_order(&mut order, &mut trades, true)?;
            }
            Side::Ask => {
                self.match_order(&mut order, &mut trades, false)?;
            }
        }

        // 2. If order still has quantity and is Limit, add to book
        if order.remaining_quantity > Decimal::ZERO {
            match order.order_type {
                crate::models::OrderType::Limit => {
                    self.add_order(order.clone())?; // Add the remaining part
                    Ok((trades, Some(order))) // Return it so caller knows it was added? Or just internal?
                    // The prompt implies we want to be "Organized".
                    // Returning the added order is useful for event logs.
                }
                crate::models::OrderType::Market => {
                    // Market order not fully filled = liquidity dried up.
                    // Usually we kill the rest (IOC) or it stays (unlikely for pure market).
                    // Standard spot often cancels remaining if no liquidity.
                    Ok((trades, None))
                }
            }
        } else {
            Ok((trades, None))
        }
    }

    fn match_order(
        &mut self,
        incoming: &mut Order,
        trades: &mut Vec<Trade>,
        is_bid: bool,
    ) -> Result<(), OrderBookError> {
        // Loop while incoming has qty
        while incoming.remaining_quantity > Decimal::ZERO {
            // Get best price from opposite book
            let (best_price, best_order_id) = {
                let opposite_book = if is_bid { &mut self.asks } else { &mut self.bids };
                
                // For Bids (Buying), we match against Asks (Selling). Lowest Ask is best.
                // For Asks (Selling), we match against Bids (Buying). Highest Bid is best.
                
                let best_entry = if is_bid {
                    // Matching Bid vs Asks (Lowest first)
                     opposite_book.iter().next().map(|(p, q)| (*p, q.front().cloned()))
                } else {
                    // Matching Ask vs Bids (Highest first)
                     opposite_book.iter().next_back().map(|(p, q)| (*p, q.front().cloned()))
                };

                match best_entry {
                    Some((p, Some(id))) => (p, id),
                    _ => break, // Book empty
                }
            };

            // Check price crossing for Limit orders
            if let crate::models::OrderType::Limit = incoming.order_type {
                if is_bid && best_price > incoming.price {
                    break; // Best ask is too high for our bid
                }
                if !is_bid && best_price < incoming.price {
                    break; // Best bid is too low for our ask
                }
            }

            // Execute match
            let matched_qty = {
                // We need to get the maker order mutably to update it
                // We cannot hold mutable ref to `self.bids/asks` and `self.orders` at same time easily if we aren't careful.
                // But we have IDs.
                
                // We can drop the immutable borrow of book above.
                let maker_order = self.orders.get_mut(&best_order_id)
                    .ok_or(OrderBookError::Unknown)?; // Should not happen

                let trade_qty = std::cmp::min(incoming.remaining_quantity, maker_order.remaining_quantity);
                let trade_price = maker_order.price; // Maker price triggers trade

                maker_order.remaining_quantity -= trade_qty;
                incoming.remaining_quantity -= trade_qty;

                trades.push(Trade {
                    maker_order_id: maker_order.id,
                    taker_order_id: incoming.id,
                    price: trade_price,
                    quantity: trade_qty,
                    timestamp: Utc::now(),
                });

                trade_qty
            };

            // Cleanup Maker order if filled
            let maker_order_filled = {
                 let maker_order = self.orders.get(&best_order_id).unwrap();
                 maker_order.remaining_quantity == Decimal::ZERO
            };

            if maker_order_filled {
                self.remove_order(best_order_id)?;
            }
        }
#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal::prelude::FromPrimitive;

    fn decimal(f: f64) -> Decimal {
        Decimal::from_f64(f).unwrap()
    }

    fn new_order(id: u64, side: Side, price: f64, qty: f64) -> Order {
        Order::new(
            id,
            id, // user_id same as id for simple test
            side,
            crate::models::OrderType::Limit,
            decimal(price),
            decimal(qty),
        )
    }

    #[test]
    fn test_simple_match() {
        let mut book = OrderBook::new();
        
        let bid = new_order(1, Side::Bid, 100.0, 10.0);
        book.process_order(bid).unwrap();

        let ask = new_order(2, Side::Ask, 100.0, 5.0);
        let (trades, remaining) = book.process_order(ask).unwrap();

        assert_eq!(trades.len(), 1);
        assert_eq!(trades[0].quantity, decimal(5.0));
        assert_eq!(trades[0].price, decimal(100.0));
        assert_eq!(remaining, None); // Full fill of ask

        // Check book state
        assert_eq!(book.bids.len(), 1);
        // remaining bid qty should be 5
        let best_bid = book.bids.values().next_back().unwrap().front().unwrap();
        let bid_order = book.orders.get(best_bid).unwrap();
        assert_eq!(bid_order.remaining_quantity, decimal(5.0));
    }

    #[test]
    fn test_price_time_priority() {
        let mut book = OrderBook::new();

        // 1. Bid A: 100 @ 10
        book.process_order(new_order(1, Side::Bid, 100.0, 10.0)).unwrap();
        // 2. Bid B: 100 @ 10 (Later time)
        book.process_order(new_order(2, Side::Bid, 100.0, 10.0)).unwrap();
        // 3. Bid C: 99 @ 10 (Worse price)
        book.process_order(new_order(3, Side::Bid, 99.0, 10.0)).unwrap();

        // Check Order: Best bid is 100. FIFO: 1 then 2.
        
        // Sell 15
        let ask = new_order(4, Side::Ask, 90.0, 15.0); // Crossing price
        let (trades, _) = book.process_order(ask).unwrap();

        assert_eq!(trades.len(), 2);
        
        // First trade with Bid A (1)
        assert_eq!(trades[0].maker_order_id, 1);
        assert_eq!(trades[0].quantity, decimal(10.0));
        assert_eq!(trades[0].price, decimal(100.0)); // Executed at Bid price

        // Second trade with Bid B (2)
        assert_eq!(trades[1].maker_order_id, 2);
        assert_eq!(trades[1].quantity, decimal(5.0));
        assert_eq!(trades[1].price, decimal(100.0));
    }
}
        Ok(())
    }
}

