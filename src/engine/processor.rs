use tokio::sync::mpsc;
use crate::models::{Order, Trade};
use crate::engine::matching::{MatchingEngine};
use crate::error::OrderBookError;

#[derive(Debug)]
pub enum Command {
    PlaceOrder(Order),
    CancelOrder(u64),
}

#[derive(Debug)]
pub enum Output {
    TradeExecuted(Trade),
    OrderAdded(Order),
    Error(String),
}

pub struct EngineProcessor {
    tx: mpsc::Sender<Command>,
}

impl EngineProcessor {
    pub fn new() -> (Self, mpsc::Receiver<Output>) {
        // High capacity channel to buffer bursts
        let (cmd_tx, mut cmd_rx) = mpsc::channel(10000); 
        let (evt_tx, evt_rx) = mpsc::channel(10000);

        std::thread::spawn(move || {
            let mut engine = MatchingEngine::new();
            println!("Engine thread started");

            while let Some(cmd) = cmd_rx.blocking_recv() {
                match cmd {
                    Command::PlaceOrder(order) => {
                        // println!("Processing order {}", order.id);
                        match engine.place_order(order) {
                            Ok(trades) => {
                                for trade in trades {
                                    if let Err(_) = evt_tx.blocking_send(Output::TradeExecuted(trade)) {
                                        break;
                                    }
                                }
                                // Ideally we also emit OrderAdded if not full fill, but MatchingEngine need to return that info.
                                // For now, simple trade reporting.
                            }
                            Err(e) => {
                                let _ = evt_tx.blocking_send(Output::Error(e.to_string()));
                            }
                        }
                    }
                    Command::CancelOrder(id) => {
                         match engine.orderbook.remove_order(id) {
                            Ok(_) => {
                                // confirm cancel
                            }
                            Err(e) => {
                                let _ = evt_tx.blocking_send(Output::Error(e.to_string()));
                            }
                         }
                    }
                }
            }
            println!("Engine thread stopped");
        });

        (Self { tx: cmd_tx }, evt_rx)
    }

    pub async fn place_order(&self, order: Order) {
        self.tx.send(Command::PlaceOrder(order)).await.unwrap();
    }
}
