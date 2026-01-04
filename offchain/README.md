# Offchain

... via
[`cardano-tx-builder`](https://cardano-lightning.github.io/konduit/rust/cardano_tx_builder/).

## Usage

This tool uses, and expects, a dotenv file (`.env`). There is an
[`.env.example`](./.env.example) as an example with comments on how to set it
up.

The wallet address can be seen via:

```sh
cargo run -- show config
```

The wallet requires sufficient funds in order to complete a transaction.

App details should also be filled in. Once everything is setup, then mint the
ticket with the following

```sh
cargo run -- tx mint
```
