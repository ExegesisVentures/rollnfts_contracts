ISSUE_MSG='{
  "issue_class": {
    "name": "MyNFTCollection",
    "symbol": "MNFT",
    "description": "My awesome NFT collection",
    "uri": "https://mycollection.metadata.url",
    "uri_hash": "abc123"
  }
}'

cored tx wasm execute $CONTRACT_ADDRESS "$ISSUE_MSG" \
  --from wallet -y --gas auto --gas-adjustment 1.3 $COREUM_NODE_ARGS $COREUM_CHAIN_ID_ARGS




MINT_MSG='{
  "mint_nft": {
    "class_id": "mnft-testcore1ep2k54tvclguy6r53vx8gwne00ypfq26mh2cllmqjvlat5mgnadqh8g03l",
    "name": "MyFirstNFT",
    "description": "This is my first NFT",
    "uri": "https://nft.metadata.url",
    "uri_hash": "def456",
    "recipient": "wallet_address"
  }
}'

cored tx wasm execute $CONTRACT_ADDRESS "$MINT_MSG" \
  --from wallet -y --gas auto --gas-adjustment 1.3 $COREUM_NODE_ARGS $COREUM_CHAIN_ID_ARGS




CANCEL_MSG='{
  "cancel_listing": {
    "class_id": "mnft-wallet_address",
    "token_id": "nft-def456"
  }
}'

cored tx wasm execute $CONTRACT_ADDRESS "$CANCEL_MSG" \
  --from wallet -y --gas auto --gas-adjustment 1.3 $COREUM_NODE_ARGS $COREUM_CHAIN_ID_ARGS




BUY_MSG='{
  "buy_nft": {
    "class_id": "mnft-wallet_address",
    "token_id": "nft-def456"
  }
}'

cored tx wasm execute $CONTRACT_ADDRESS "$BUY_MSG" \
  --from wallet -y --gas auto --gas-adjustment 1.3 $COREUM_NODE_ARGS $COREUM_CHAIN_ID_ARGS




TRANSFER_MSG='{
  "transfer_nft": {
    "class_id": "mnft-wallet_address",
    "token_id": "nft-def456",
    "recipient": "recipient_wallet_address"
  }
}'

cored tx wasm execute $CONTRACT_ADDRESS "$TRANSFER_MSG" \
  --from wallet -y --gas auto --gas-adjustment 1.3 $COREUM_NODE_ARGS $COREUM_CHAIN_ID_ARGS
