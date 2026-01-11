use rust_spot_order_book::engine::processor::{EngineProcessor, Output};
use rust_spot_order_book::models::{Order, Side, OrderType};
use rust_decimal::Decimal;
use rust_decimal::prelude::FromPrimitive;
use tokio::time::Duration;

#[tokio::main]
async fn main() {
    println!("Starting Spot Order Book Demo...");

    let (processor, mut rx) = EngineProcessor::new();

    // Spawn listener
    tokio::spawn(async move {
        while let Some(evt) = rx.recv().await {
            match evt {
                Output::TradeExecuted(trade) => {
                    println!("TRADE ::: {} @ {} (Maker: {}, Taker: {})", trade.quantity, trade.price, trade.maker_order_id, trade.taker_order_id);
                }
                Output::Error(e) => {
                    eprintln!("ERROR ::: {}", e);
                }
                _ => {}
            }
        }
    });

    println!("Placing orders...");
    
    // 1. Place a Buy Order (Bid)
    let order1 = Order::new(
        1,
        100, // User 100
        Side::Bid,
        OrderType::Limit,
        Decimal::from_u64(50000).unwrap(),
        Decimal::from_f64(1.0).unwrap(),
    );
    processor.place_order(order1).await;
    println!("Placed Bid: 1.0 @ 50000");

    tokio::time::sleep(Duration::from_millis(100)).await;

    // 2. Place a Sell Order (Ask) matching it
    let order2 = Order::new(
        2,
        101, // User 101
        Side::Ask,
        OrderType::Limit,
        Decimal::from_u64(50000).unwrap(),
        Decimal::from_f64(0.5).unwrap(),
    );
    processor.place_order(order2).await;
    println!("Placed Ask: 0.5 @ 50000 (Should match 0.5)");

    tokio::time::sleep(Duration::from_millis(100)).await;

    // 3. Place another Sell Order (Ask) lower price (50000 limit)
    let order3 = Order::new(
        3,
        102, 
        Side::Ask,
        OrderType::Limit,
        Decimal::from_u64(49000).unwrap(), // Willing to sell cheaper, should match remaining 0.5 at 50000 (Maker price)
        Decimal::from_f64(1.0).unwrap(),
    );
    processor.place_order(order3).await;
    println!("Placed Ask: 1.0 @ 49000 (Should match remaining 0.5 from Bid #1)");

    tokio::time::sleep(Duration::from_secs(1)).await;
    println!("Done.");
}
