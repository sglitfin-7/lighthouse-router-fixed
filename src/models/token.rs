#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Token {
    pub address: String,
    pub decimals: u8,
}

impl Token {
    pub fn new(address: impl Into<String>, decimals: u8) -> Self {
        Self {
            address: address.into(),
            decimals,
        }
    }
}
