# Offchain

... via cardano-tx-builder

## Usage

This tool uses, and expects a `.env`. There is an
[`.env.example`](./.env.example) as an example.

The tool expects a Blockfrost Project ID to be present. See Blockfrost for
details.

The tool expects a wallet key (hex encoded bytes). Generate a wallet key via the
following.

```sh
cargo run -- gen wallet >> .env
```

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
