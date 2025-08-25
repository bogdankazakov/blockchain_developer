use serde::Serialize;
use std::fmt;

use super::blockchain::Blockchain;
use alloy::primitives::Address as alloy_address;
use crypto::{digest::Digest, sha3::Sha3};

#[derive(Clone, Debug, Serialize, Default)]
pub struct Address {
    address: String,
    blockchain: Blockchain,
}
impl Address {
    pub fn new(address: String, blockchain: String) -> Self {
        let mut a = String::from("");
        let addr = alloy_address::parse_checksummed(checksum(address.as_str()), None);
        if let Ok(x) = addr {
            a = x.to_string()
        }

        Address {
            address: a,
            blockchain: blockchain.into(),
        }
    }
    pub fn address(&self) -> String {
        self.address.clone()
    }

    pub fn blockchain(&self) -> Blockchain {
        self.blockchain.clone()
    }
}

impl fmt::Display for Address {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
        write!(fmt, "{}_{}", self.address, self.blockchain.to_string())?;
        Ok(())
    }
}

pub fn checksum(address: &str) -> String {
    let address = address.trim_start_matches("0x").to_lowercase();

    let address_hash = {
        let mut hasher = Sha3::keccak256();
        hasher.input(address.as_bytes());
        hasher.result_str()
    };

    address
        .char_indices()
        .fold(String::from("0x"), |mut acc, (index, address_char)| {
            // this cannot fail since it's Keccak256 hashed
            let n = u16::from_str_radix(&address_hash[index..index + 1], 16).unwrap();

            if n > 7 {
                // make char uppercase if ith character is 9..f
                acc.push_str(&address_char.to_uppercase().to_string())
            } else {
                // already lowercased
                acc.push(address_char)
            }

            acc
        })
}
