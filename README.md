# bitcoin-in-rust

Toy Bitcoin-like blockchain in Rust for learning the basic structure of a blockchain codebase.

This project implements (in a simplified way) a UTXO-based chain, a TCP message protocol between components, PoW-style mining via “block templates”, and a minimal wallet that fetches UTXOs and submits signed transactions (workspace: `lib`, `node`, `miner`, `wallet`).

## Quickstart

### 1) Run a node

```bash
cargo run -p node -- --port 9000 --blockchain-file ./blockchain.cbor
```

### 2) Generate a keypair (used by miner/wallet)

```bash
# generates ./mykey.pub.pem and ./mykey.priv.cbor
cargo run -p btclib --bin key_gen mykey
```

### 3) Mine to your public key (to get funds)

```bash
cargo run -p miner -- 127.0.0.1:9000 mykey.pub.pem
```

### 4) Create wallet config

Generate a starter config:

```bash
cargo run -p wallet -- generate-config --output wallet_config.toml
```

Edit `wallet_config.toml` and add your keypair:

```toml
[[my_keys]]
public = "mykey.pub.pem"
private = "mykey.priv.cbor"
```

Update contacts to point at real `*.pub.pem` files (names must match what you type in `send`).

### 5) Run the wallet

```bash
cargo run -p wallet -- --config wallet_config.toml
```

Commands at the `>` prompt:

- `balance`
- `send <recipient> <amount>`
- `exit`

## Notes

- Keys are loaded from `my_keys` (`*.pub.pem` + matching `*.priv.cbor`).
- `fee_type = "Percent"` uses `value / 100.0` (so `value = 0.1` means 0.1%).

