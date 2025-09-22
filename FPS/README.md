# FPS Netcode - Call of Duty MW2019 Inspired

High-performance netcode for FPS games with MW2019-style movement mechanics, built in Rust for AWS infrastructure.

## Features

- **60 tick rate** server with UDP networking
- **Lag compensation** system for fair gameplay
- **MW2019 movement mechanics**: sprint, crouch, prone, jump
- **Memory-safe** Rust implementation
- **AWS-optimized** deployment
- **Comprehensive unit tests**

## Movement System

Based on Call of Duty Modern Warfare 2019:
- Walk speed: 4.5 m/s
- Sprint speed: 6.8 m/s  
- Crouch speed: 2.2 m/s
- Prone speed: 1.1 m/s
- Jump velocity: 8.0 m/s

## Quick Start

```bash
# Build and run locally
cargo build --release
cargo run

# Run tests
cargo test

# Test locally with multiple clients
# Terminal 1: cargo run
# Terminal 2: cargo run --example test_local
# Or on Windows: test-local.bat

# Deploy to AWS ECS (Recommended)
./deploy-ecs.sh

# Or deploy to EC2
aws cloudformation deploy --template-file aws-deploy.yml --stack-name fps-server --parameter-overrides KeyPairName=your-key

# Docker deployment
docker build -t fps-netcode .
docker run -p 7777:7777/udp fps-netcode
```

## Architecture

- **Server**: Authoritative game state at 60Hz
- **Networking**: UDP with packet serialization via bincode
- **Lag Compensation**: 1-second player history buffer
- **Physics**: Gravity simulation with ground collision

## Performance

- Sub-millisecond packet processing
- Memory-safe with zero-copy serialization
- Optimized for AWS EC2 c5.large instances
- Handles 64+ concurrent players