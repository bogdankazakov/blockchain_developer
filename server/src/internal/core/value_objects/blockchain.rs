use std::str::FromStr;
use::std::fmt;
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema, Default, Debug, PartialEq, Clone)]
pub enum Blockchain {
    ETHEREUM,
    #[default]
    HYPERLIQUID,
    UNKNOWN,
}

impl Blockchain{
    pub fn chain_id(&self) -> String{
        String::from("999")
    }
}
impl FromStr for Blockchain {
    type Err = ();
    fn from_str(input: &str) -> Result<Blockchain, Self::Err> {
        match input {
            "ETHEREUM" => Ok(Blockchain::ETHEREUM),
            "HYPERLIQUID" => Ok(Blockchain::HYPERLIQUID),
            _ => Err(()),
        }
    }
}
impl From<String> for Blockchain {
    fn from(input: String) -> Self {
        match input.as_str() {
            "ETHEREUM" => Blockchain::ETHEREUM,
            "HYPERLIQUID" => Blockchain::HYPERLIQUID,
            _ => Blockchain::UNKNOWN,
        }
    }
}

impl fmt::Display for Blockchain {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}
