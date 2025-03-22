cargo build --release --target wasm32-unknown-unknown

cargo run --bin schema


export COREUM_CHAIN_ID_ARGS="--chain-id coreum-testnet-1"
export COREUM_NODE_ARGS="--node https://full-node.testnet-1.coreum.dev:26657"
export COREUM_DENOM="utestcore"



docker run --rm -v "$(pwd)":/code \
  --mount type=volume,source="$(basename "$(pwd)")_cache",target=/target \
  --mount type=volume,source=registry_cache,target=/usr/local/cargo/registry \
  cosmwasm/optimizer:0.15.0


cored keys add wallet $COREUM_CHAIN_ID_ARGS

export WALLET_ADDRESS=$(cored keys show wallet $COREUM_CHAIN_ID_ARGS)


//first fund the wallet on faucet then proceed
https://docs.coreum.dev/docs/tools/faucet#faucet


RES=$(cored tx wasm store artifacts/coreum_nft_marketplace.wasm \
    --from wallet --gas auto --gas-adjustment 1.3 -y -b block --output json $COREUM_NODE_ARGS $COREUM_CHAIN_ID_ARGS)


echo $RES




CODE_ID=$(echo $RES | jq -r '.logs[0].events[-1].attributes[-1].value')


echo "Contract code ID: $CODE_ID"

cored q wasm code-info $CODE_ID $COREUM_NODE_ARGS $COREUM_CHAIN_ID_ARGS




INIT='{"marketplace_fee_percent": 5}'


cored tx wasm instantiate $CODE_ID "$INIT" \
    --from wallet \
    --label "NFT Marketplace" \
    -b block -y \
    --no-admin $COREUM_NODE_ARGS $COREUM_CHAIN_ID_ARGS



cored q wasm list-contract-by-code $CODE_ID --output json $COREUM_NODE_ARGS $COREUM_CHAIN_ID_ARGS
CONTRACT_ADDRESS=$(cored q wasm list-contract-by-code $CODE_ID --output json $COREUM_NODE_ARGS $COREUM_CHAIN_ID_ARGS | jq -r '.contracts[-1]')export WALLET_NAME=
echo "Contract address: $CONTRACT_ADDRESS"




// contract address
testcore1nns2lsd0qtkqgacxm0dc58c55haffqvfs82zwrqj8yze4qgu6v4s78zltm

// wallet address
testcore1ymve7ylnlhk0c3fc95u2zs79fydth9k6vp3c2l