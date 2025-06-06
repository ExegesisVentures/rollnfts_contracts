cargo build --release --target wasm32-unknown-unknown

cargo run --bin schema

<!-- docker build -t coreum-dev . -->


docker run --rm -v "$(pwd)":/code --mount type=volume,source="$(basename "$(pwd)")-cache",target=/target --mount type=volume,source=registry_cache,target=/usr/local/cargo/registry cosmwasm/rust-optimizer:0.16.0

docker run --rm -it
-v "$(pwd)":/app
-w /app
coreum-cored
bash


 <!-- to download cored on macOS -->
 <!-- curl -LO https://github.com/CoreumFoundation/coreum/releases/download/v5.0.0/cored-darwin-amd64 && chmod +x cored-darwin-amd64 && sudo mv cored-darwin-amd64 /usr/local/bin/cored -->

<!-- on macOS after deployement to docker container-->

<!-- docker exec -it coreum-cored-container /bin/bash -->

export COREUM_CHAIN_ID_ARGS="--chain-id=coreum-mainnet-1"
export COREUM_NODE_ARGS="--node=https://coreum-rpc.publicnode.com:443"
export COREUM_DENOM="ucore"

cored keys add mainnet-wallet $COREUM_CHAIN_ID_ARGS


<!-- //first fund the wallet on faucet then proceed
https://docs.coreum.dev/docs/v4/tools-and-ecosystem/faucet
-->

RES=$(cored tx wasm store artifacts/coreum_nft_marketplace.wasm \
 --from mainnet-wallet --gas auto --gas-adjustment 1.3 -y -b block --output json $COREUM_NODE_ARGS $COREUM_CHAIN_ID_ARGS)

<!-- echo $RES -->

<!-- CODE_ID=$(echo $RES | jq -r '.logs[0].events[-1].attributes[-1].value') -->
<!-- you can get the code_id from the scan instead -->

CODE_ID=269 <!-- //code from scan -->

<!-- echo "Contract code ID: $CODE_ID" -->

cored q wasm code-info $CODE_ID $COREUM_NODE_ARGS $COREUM_CHAIN_ID_ARGS

INIT='{}'

cored tx wasm instantiate $CODE_ID "$INIT" \
 --from mainnet-wallet \
 --label "NFT Marketplace" \
 -b block -y \
 --no-admin $COREUM_NODE_ARGS $COREUM_CHAIN_ID_ARGS

cored q wasm list-contract-by-code $CODE_ID --output json $COREUM_NODE_ARGS $COREUM_CHAIN_ID_ARGS

<!-- CONTRACT_ADDRESS=$(cored q wasm list-contract-by-code $CODE_ID --output json $COREUM_NODE_ARGS $COREUM_CHAIN_ID_ARGS | jq -r '.contracts[-1]') -->
<!-- you can get the contract address from the scan instead -->

<!-- this is the contract -->

testcore1a3zu80wspztxpfkzt5njveqkaz8sy3zg5lfdu7w0v5rlxyyy3ecs4q6dk9
