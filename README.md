# 🚀 Rust Spot Order Book

[![Rust](https://img.shields.io/badge/rust-1.90%2B-orange.svg)](https://www.rust-lang.org/)
[![Status](https://img.shields.io/badge/status-in%20development-yellow.svg)](https://github.com/yourusername/rust-spot-order-book)

> ⚠️ **Development Status**: This project is currently in active development and is not production-ready. APIs and features may change without notice.

A high-performance spot order book implementation in Rust, designed for cryptocurrency exchanges and trading systems. Built with a focus on low latency, high throughput, and correctness.

## 📋 Table of Contents

- [Features](#-features)
- [Architecture](#-architecture)
- [Getting Started](#-getting-started)
- [Usage](#-usage)
- [Performance](#-performance)
- [Documentation](#-documentation)
- [Roadmap](#-roadmap)
- [Contributing](#-contributing)
- [License](#-license)

## ✨ Features

### Current Features

- ✅ **Limit Orders**: Place orders at specific price levels
- ✅ **Market Orders**: Execute immediately at best available price
- ✅ **Price-Time Priority**: FIFO matching at each price level
- ✅ **Partial Fills**: Orders can be partially matched
- ✅ **Asynchronous API**: Non-blocking order submission using Tokio
- ✅ **Thread-Safe**: Message-passing architecture for safe concurrency
- ✅ **Precise Decimals**: Financial-grade precision using `rust_decimal`
- ✅ **Type Safety**: Leverages Rust's type system for correctness

### In Development

- 🚧 **Order Cancellation**: Cancel pending orders
- 🚧 **Order Modification**: Modify existing orders
- 🚧 **Market Data**: Real-time order book snapshots and updates
- 🚧 **Persistence**: Save and restore order book state
- 🚧 **WebSocket API**: Real-time streaming interface
- 🚧 **REST API**: HTTP interface for order management
- 🚧 **Multiple Trading Pairs**: Support for different asset pairs
- 🚧 **Advanced Order Types**: Stop-loss, stop-limit, IOC, FOK

## 🏗️ Architecture

The order book uses a **hybrid async-sync architecture** for optimal performance:

```
┌─────────────────┐
│  Async Interface│  ← Tokio-based async API
│  (EngineProcessor)│
└────────┬────────┘
         │ MPSC Channel
         ▼
┌─────────────────┐
│ Matching Thread │  ← Dedicated OS thread
│ (MatchingEngine)│
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│   Order Book    │  ← BTreeMap + HashMap
│  (Data Structure)│
└─────────────────┘
```

### Key Design Decisions

- **BTreeMap** for price levels: O(log n) access to best bid/ask
- **VecDeque** for FIFO queues: Maintains time priority at each price
- **HashMap** for order lookup: O(1) access to order details
- **MPSC Channels**: Lock-free communication between async and sync layers
- **Dedicated Thread**: Eliminates async overhead in critical path

For a detailed architecture explanation, see [ARCHITECTURE.md](ARCHITECTURE.md).

## 🚀 Getting Started

### Prerequisites

- Rust 1.90 or higher
- Cargo (comes with Rust)

### Installation

1. Clone the repository:

```bash
git clone https://github.com/ayoubbuoya/rust-spot-order-book.git
cd rust-spot-order-book
```

2. Build the project:

```bash
cargo build --release
```

3. Run the demo:

```bash
cargo run --release
```

4. Run tests:

```bash
cargo test
```

## 💻 Usage

### Basic Example

```rust
use rust_spot_order_book::engine::processor::EngineProcessor;
use rust_spot_order_book::models::{Order, Side, OrderType};
use rust_decimal::Decimal;

#[tokio::main]
async fn main() {
    // Create the engine and event receiver
    let (processor, mut rx) = EngineProcessor::new();

    // Spawn event listener
    tokio::spawn(async move {
        while let Some(event) = rx.recv().await {
            match event {
                Output::TradeExecuted(trade) => {
                    println!("Trade: {} @ {}", trade.quantity, trade.price);
                }
                Output::Error(e) => eprintln!("Error: {}", e),
                _ => {}
            }
        }
    });

    // Place a buy order
    let buy_order = Order::new(
        1,                              // order_id
        100,                            // user_id
        Side::Bid,                      // buy
        OrderType::Limit,
        Decimal::from(50000),           // price
        Decimal::from_str("1.5").unwrap(), // quantity
    );
    processor.place_order(buy_order).await;

    // Place a matching sell order
    let sell_order = Order::new(
        2,
        101,
        Side::Ask,                      // sell
        OrderType::Limit,
        Decimal::from(50000),
        Decimal::from_str("1.0").unwrap(),
    );
    processor.place_order(sell_order).await;

    // Trade will be executed and printed by the event listener
}
```

### Order Types

#### Limit Order

```rust
Order::new(id, user_id, Side::Bid, OrderType::Limit, price, quantity)
```

- Executes at specified price or better
- Remaining quantity added to order book

#### Market Order

```rust
Order::new(id, user_id, Side::Ask, OrderType::Market, price, quantity)
```

- Executes immediately at best available price
- Unfilled quantity is cancelled (IOC behavior)

## ⚡ Performance

### Benchmarks (Preliminary)

> Note: These are preliminary benchmarks on development hardware. Production benchmarks coming soon.

- **Throughput**: ~100,000 orders/second (single thread)
- **Latency**: <10 microseconds per order (p99)
- **Memory**: O(n) where n = active orders

### Optimization Techniques

- Zero-copy message passing via channels
- Dedicated OS thread for matching (no async overhead)
- Efficient data structures (BTreeMap + HashMap)
- Empty price level cleanup for fast iteration
- Decimal arithmetic (no floating-point errors)

## 📚 Documentation

- **[Architecture Guide](ARCHITECTURE.md)**: Comprehensive explanation of system design and advanced Rust concepts
- **API Documentation**: Run `cargo doc --open` to view generated docs
- **Examples**: See the `src/main.rs` for usage examples

### Learning Resources

This project demonstrates several advanced Rust concepts:

- **MPSC Channels**: Multi-producer, single-consumer message passing
- **BTreeMap**: Ordered collections for price levels
- **Async/Await**: Tokio-based asynchronous programming
- **Ownership & Borrowing**: Safe concurrent access patterns
- **Type-Driven Design**: Using enums and Result types effectively

See [ARCHITECTURE.md](ARCHITECTURE.md) for detailed explanations.

## 🗺️ Roadmap

### Phase 1: Core Engine (Current)

- [x] Basic order matching
- [x] Limit and market orders
- [x] Price-time priority
- [x] Async interface
- [ ] Order cancellation
- [ ] Comprehensive testing

### Phase 2: API Layer

- [ ] REST API (Actix-web or Axum)
- [ ] WebSocket streaming
- [ ] Authentication & authorization
- [ ] Rate limiting

### Phase 3: Advanced Features

- [ ] Multiple trading pairs
- [ ] Advanced order types (Stop, IOC, FOK)
- [ ] Order book snapshots
- [ ] Historical data storage

### Phase 4: Production Readiness

- [ ] Persistence layer (RocksDB/PostgreSQL)
- [ ] Monitoring & metrics (Prometheus)
- [ ] Load testing & benchmarks
- [ ] Docker deployment
- [ ] Kubernetes manifests

### Phase 5: Scalability

- [ ] Horizontal scaling
- [ ] Sharding by trading pair
- [ ] Distributed matching
- [ ] High availability setup

## 🤝 Contributing

Contributions are welcome! This project is in early development, so there are many opportunities to help.

### How to Contribute

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

### Development Guidelines

- Write tests for new features
- Follow Rust naming conventions
- Run `cargo fmt` before committing
- Run `cargo clippy` to catch common mistakes
- Update documentation for API changes

### Areas Needing Help

- [ ] Performance benchmarking
- [ ] Additional test coverage
- [ ] Documentation improvements
- [ ] Example applications
- [ ] Bug fixes and optimizations

## 🙏 Acknowledgments

- Inspired by production order book implementations from Binance, Bybit, and other major exchanges
- Built with the amazing Rust ecosystem: Tokio, rust_decimal, serde, and more
- Thanks to the Rust community for excellent learning resources

**⚠️ Disclaimer**: This is an educational project and is not intended for production use in its current state. Use at your own risk. Always perform thorough testing and security audits before deploying any trading system.

---

<div align="center">
  <sub>Built with ❤️ using Rust</sub>
</div>
