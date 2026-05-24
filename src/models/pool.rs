use crate::models::token::Token;

#[derive(Debug, Clone)]
pub struct Pool {
    pub token_in: Token,
    pub token_out: Token,
    pub reserve_in: f64,
    pub reserve_out: f64,
    pub fee: f64,
}

impl Pool {
    pub fn new(
        token_in: Token,
        token_out: Token,
        reserve_in: f64,
        reserve_out: f64,
        fee: f64,
    ) -> Self {
        Self {
            token_in,
            token_out,
            reserve_in,
            reserve_out,
            fee,
        }
    }

    pub fn quote(&self, amount_in: f64) -> Option<f64> {
        if amount_in <= 0.0 {
            return None;
        }

        let amount_in_after_fee = amount_in * (1.0 - self.fee);
        let numerator = amount_in_after_fee * self.reserve_out;
        let denominator = self.reserve_in + amount_in_after_fee;

        if denominator == 0.0 {
            return None;
        }

        Some(numerator / denominator)
    }
}
