use anchor_lang::prelude::*;

use crate::errors::DexError;

pub const BPS_DENOMINATOR: u64 = 10_000;

/// Returns amount * numerator / denominator using checked arithmetic.
pub fn proportional_share(amount: u64, numerator: u64, denominator: u64) -> Result<u64> {
    require!(denominator > 0, DexError::InvalidPoolState);
    Ok((amount as u128)
        .checked_mul(numerator as u128)
        .ok_or(DexError::MathOverflow)?
        .checked_div(denominator as u128)
        .ok_or(DexError::MathOverflow)? as u64)
}

/// Calculates swap output for x*y=k pools with amount_in already fee-adjusted.
pub fn get_amount_out(amount_in: u64, reserve_in: u64, reserve_out: u64) -> Result<u64> {
    require!(
        amount_in > 0 && reserve_in > 0 && reserve_out > 0,
        DexError::InvalidAmount
    );

    let numerator = (amount_in as u128)
        .checked_mul(reserve_out as u128)
        .ok_or(DexError::MathOverflow)?;
    let denominator = (reserve_in as u128)
        .checked_add(amount_in as u128)
        .ok_or(DexError::MathOverflow)?;
    Ok(numerator.checked_div(denominator).ok_or(DexError::MathOverflow)? as u64)
}

/// Integer square root used for initial LP minting on first liquidity add.
pub fn integer_sqrt(n: u128) -> u128 {
    if n == 0 {
        return 0;
    }
    let mut x0 = n;
    let mut x1 = (x0 + n / x0) / 2;
    while x1 < x0 {
        x0 = x1;
        x1 = (x0 + n / x0) / 2;
    }
    x0
}
