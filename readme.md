cargo build --release --target wasm32-unknown-unknown

cargo run --bin schema

<!--
docker run --rm -v "$(pwd)":/code \
  --mount type=volume,source="$(basename "$(pwd)")\_cache",target=/target \
 --mount type=volume,source=registry_cache,target=/usr/local/cargo/registry \
 cosmwasm/optimizer:0.15.0 -->


 <!-- to download cored on macOS -->
 <!-- curl -LO https://github.com/CoreumFoundation/coreum/releases/download/v5.0.0/cored-darwin-amd64 && chmod +x cored-darwin-amd64 && sudo mv cored-darwin-amd64 /usr/local/bin/cored -->

docker run --rm -v "$(pwd)":/code --mount type=volume,source="coreum_rust_contract_cache",target=/target --mount type=volume,source=registry_cache,target=/usr/local/cargo/registry cosmwasm/optimizer:0.15.0

<!-- on macOS after deployement to docker container-->

docker exec -it coreum-cored-container /bin/bash

cd app

export COREUM_CHAIN_ID_ARGS="--chain-id coreum-testnet-1"
export COREUM_NODE_ARGS="--node https://full-node-pluto.testnet-1.coreum.dev:26657"
export COREUM_DENOM="utestcore"


<!-- cored init my-node --chain-id coreum-testnet-1 -->

<!-- cored keys add wallet $COREUM_CHAIN_ID_ARGS -->

<!-- //first fund the wallet on faucet then proceed
https://docs.coreum.dev/docs/next/tools-and-ecosystem/faucet-->

RES=$(cored tx wasm store artifacts/coreum_nft_marketplace.wasm \
 --from wallet --gas auto --gas-adjustment 1.3 -y -b block --output json $COREUM_NODE_ARGS $COREUM_CHAIN_ID_ARGS)

<!-- echo $RES -->

<!-- CODE_ID=$(echo $RES | jq -r '.logs[0].events[-1].attributes[-1].value') -->
<!-- you can get the code_id from the scan instead -->

CODE_ID=2399 <!-- //code from scan -->

<!-- echo "Contract code ID: $CODE_ID" -->

cored q wasm code-info $CODE_ID $COREUM_NODE_ARGS $COREUM_CHAIN_ID_ARGS

INIT='{"admin": "testcore1ngjmekz96368znv9yk4k5ake08ecfc4vzpdten", "marketplace_fee_percent": 5}'

cored tx wasm instantiate $CODE_ID "$INIT" \
 --from wallet \
 --label "NFT Marketplace" \
 -b block -y \
 --no-admin $COREUM_NODE_ARGS $COREUM_CHAIN_ID_ARGS

cored q wasm list-contract-by-code $CODE_ID --output json $COREUM_NODE_ARGS $COREUM_CHAIN_ID_ARGS

<!-- CONTRACT_ADDRESS=$(cored q wasm list-contract-by-code $CODE_ID --output json $COREUM_NODE_ARGS $COREUM_CHAIN_ID_ARGS | jq -r '.contracts[-1]') -->
<!-- you can get the contract address from the scan instead -->

CONTRACT_ADDRESS=testcore1pxzkfvpeexk29z5uc5flhlfdeyv0upewszjdtes0k0u94ympgf6q08gcct <!-- //address from the scan -->

echo "Contract address: $CONTRACT_ADDRESS"

git add .
git commit -m 'bug fixes'
git push origin main

- address: testcore1ngjmekz96368znv9yk4k5ake08ecfc4vzpdten
  name: wallet
  pubkey: '{"@type":"/cosmos.crypto.secp256k1.PubKey","key":"Au0Dqfcchr11vW2jGEjhhOYw8URUVhXuhOaXTR2qive9"}'
  type: local

<!-- /////////////////////////////
/////////////////////////////////!SECTION
 interaction section for terminal interactions -->

CREATE_COLLECTION_MSG='{
"create_collection": {
"name": "MyCollection",
"symbol": "MC",
"uri": "https://mycollection.metadata.url"
}
}'

cored tx wasm execute $CONTRACT_ADDRESS "$CREATE_COLLECTION_MSG" \
 --from wallet \
 --gas auto \
 --gas-adjustment 1.3 \
 -y \
 -b block \
 $COREUM_NODE_ARGS \
 $COREUM_CHAIN_ID_ARGS
