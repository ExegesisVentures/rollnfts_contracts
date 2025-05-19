use cosmwasm_std::{Addr, Event, Attribute};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub enum NFTEvent {
    Minted {
        class_id: String,
        nft_id: String,
        minter: Addr,
        uri: Option<String>,
        data: Option<String>,
    },
    Transferred {
        class_id: String,
        nft_id: String,
        from: Addr,
        to: Addr,
    },
    Listed {
        class_id: String,
        nft_id: String,
        seller: Addr,
        price: String,
    },
}

impl NFTEvent {
    pub fn into_event(self) -> Event {
        match self {
            NFTEvent::Minted {
                class_id,
                nft_id,
                minter,
                uri,
                data,
            } => Event::new("nft_minted")
                .add_attribute("class_id", class_id)
                .add_attribute("nft_id", nft_id)
                .add_attribute("minter", minter)
                .add_attributes(uri.map(|u| Attribute::new("uri", u)))
                .add_attributes(data.map(|d| Attribute::new("data", d))),
            
            NFTEvent::Transferred {
                class_id,
                nft_id,
                from,
                to,
            } => Event::new("nft_transferred")
                .add_attribute("class_id", class_id)
                .add_attribute("nft_id", nft_id)
                .add_attribute("from", from)
                .add_attribute("to", to),
            
            NFTEvent::Listed {
                class_id,
                nft_id,
                seller,
                price,
            } => Event::new("nft_listed")
                .add_attribute("class_id", class_id)
                .add_attribute("nft_id", nft_id)
                .add_attribute("seller", seller)
                .add_attribute("price", price),
        }
    }
} 