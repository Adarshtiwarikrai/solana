use anchor_lang::prelude::*;

#[error_code]
pub enum DexError {
    #[msg("Math overflow")]
    MathOverflow,
    #[msg("Slippage limit exceeded")]
    SlippageExceeded,
    #[msg("Invalid amount")]
    InvalidAmount,
    #[msg("Invalid pool state")]
    InvalidPoolState,
    #[msg("Fee is too high")]
    FeeTooHigh,
}
