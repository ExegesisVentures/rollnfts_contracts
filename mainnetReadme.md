cargo build --release --target wasm32-unknown-unknown

cargo run --bin schema

docker run --rm -v "$(pwd)":/code --mount type=volume,source="$(basename "$(pwd)")-cache",target=/target --mount type=volume,source=registry_cache,target=/usr/local/cargo/registry cosmwasm/rust-optimizer:0.16.0

docker run --rm -it -v "$(pwd)":/app -w /app coreum-cored bash

export COREUM_CHAIN_ID_ARGS="--chain-id=coreum-mainnet-1" export COREUM_NODE_ARGS="--node=https://coreum-rpc.publicnode.com:443" export COREUM_DENOM="ucore"

cored keys add mainnet-wallet $COREUM_CHAIN_ID_ARGS

RES=$(cored tx wasm store artifacts/coreum_nft_marketplace.wasm
--from mainnet-wallet --gas auto --gas-adjustment 1.3 -y -b block --output json $COREUM_NODE_ARGS $COREUM_CHAIN_ID_ARGS)

CODE_ID=

cored q wasm code-info $CODE_ID $COREUM_NODE_ARGS $COREUM_CHAIN_ID_ARGS

INIT='{}'

cored tx wasm instantiate $CODE_ID "$INIT" \
 --from wallet \
 --label "NFT Marketplace" \
 -b block -y \
 --no-admin $COREUM_NODE_ARGS $COREUM_CHAIN_ID_ARGS



Developer@2022



cored q wasm list-contract-by-code $CODE_ID --output json $COREUM_NODE_ARGS $COREUM_CHAIN_ID_ARGS

<!-- CONTRACT_ADDRESS=$(cored q wasm list-contract-by-code $CODE_ID --output json $COREUM_NODE_ARGS $COREUM_CHAIN_ID_ARGS | jq -r '.contracts[-1]') -->
<!-- you can get the contract address from the scan instead -->

<!-- this is the contract. -->

testcore1aejtl4nefgyhf3chqmpqtfgwwqjnk9g86rs93l0cn54ycn88at7saqv5zy
