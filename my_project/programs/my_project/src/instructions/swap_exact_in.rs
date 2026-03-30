use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

use crate::contexts::SwapExactIn;
use crate::errors::DexError;
use crate::math::{get_amount_out, BPS_DENOMINATOR};

/// Swaps an exact input token amount for output token with fee and slippage checks.
pub fn swap_exact_in(
    ctx: Context<SwapExactIn>,
    amount_in: u64,
    min_amount_out: u64,
    a_to_b: bool,
) -> Result<()> {
    require!(amount_in > 0, DexError::InvalidAmount);
    let reserve_a = ctx.accounts.vault_a.amount;
    let reserve_b = ctx.accounts.vault_b.amount;
    require!(reserve_a > 0 && reserve_b > 0, DexError::InvalidPoolState);

    let (reserve_in, reserve_out) = if a_to_b {
        (reserve_a, reserve_b)
    } else {
        (reserve_b, reserve_a)
    };

    let fee_bps = ctx.accounts.pool.fee_bps as u64;
    let amount_in_after_fee = (amount_in as u128)
        .checked_mul((BPS_DENOMINATOR - fee_bps) as u128)
        .ok_or(DexError::MathOverflow)?
        .checked_div(BPS_DENOMINATOR as u128)
        .ok_or(DexError::MathOverflow)? as u64;
    require!(amount_in_after_fee > 0, DexError::InvalidAmount);

    let amount_out = get_amount_out(amount_in_after_fee, reserve_in, reserve_out)?;
    require!(amount_out >= min_amount_out, DexError::SlippageExceeded);

    let (user_in, vault_in, vault_out, user_out) = if a_to_b {
        (
            ctx.accounts.user_token_a.to_account_info(),
            ctx.accounts.vault_a.to_account_info(),
            ctx.accounts.vault_b.to_account_info(),
            ctx.accounts.user_token_b.to_account_info(),
        )
    } else {
        (
            ctx.accounts.user_token_b.to_account_info(),
            ctx.accounts.vault_b.to_account_info(),
            ctx.accounts.vault_a.to_account_info(),
            ctx.accounts.user_token_a.to_account_info(),
        )
    };

    token::transfer(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: user_in,
                to: vault_in,
                authority: ctx.accounts.user.to_account_info(),
            },
        ),
        amount_in,
    )?;

    let pool_key = ctx.accounts.pool.key();
    let authority_seeds: &[&[u8]] = &[
        b"authority",
        pool_key.as_ref(),
        &[ctx.accounts.pool.authority_bump],
    ];

    token::transfer(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: vault_out,
                to: user_out,
                authority: ctx.accounts.pool_authority.to_account_info(),
            },
            &[authority_seeds],
        ),
        amount_out,
    )?;

    Ok(())
}
