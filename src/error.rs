use thiserror::Error;

#[derive(Debug, Error)]
pub enum RouterError {
    #[error("Invalid pool data")]
    InvalidPool,

    #[error("Math overflow")]
    MathOverflow,

    #[error("Cycle search failed")]
    CycleSearchFailed,
}
