// Import Anchor prelude (Result, Context, require!, etc.).
use anchor_lang::prelude::*;
// Import SPL token CPI helpers for burn/transfer operations.
use anchor_spl::token::{self, Burn, Mint, Token, TokenAccount, Transfer};

// Bring in the account validation struct for this instruction.
use crate::contexts::RemoveLiquidity;
// Bring in custom program errors.
use crate::errors::DexError;
// Bring in helper for proportional share math.
use crate::math::proportional_share;

/// Removes liquidity by burning LP tokens and paying back proportional reserves.
pub fn remove_liquidity(
    // Accounts context containing user, pool, vaults, LP mint, and token program.
    ctx: Context<RemoveLiquidity>,
    // LP amount user wants to burn.
    lp_amount: u64,
    // Minimum acceptable token A out (slippage protection).
    min_a_out: u64,
    // Minimum acceptable token B out (slippage protection).
    min_b_out: u64,
) -> Result<()> {
    // Reject zero LP burn.
    require!(lp_amount > 0, DexError::InvalidAmount);
    // Read total LP supply to compute ownership share.
    let lp_supply = ctx.accounts.lp_mint.supply;
    // LP supply must be positive in a valid initialized pool.
    require!(lp_supply > 0, DexError::InvalidPoolState);
    // Current token A reserves in pool vault.
    let reserve_a = ctx.accounts.vault_a.amount;
    // Current token B reserves in pool vault.
    let reserve_b = ctx.accounts.vault_b.amount;
    // User gets token A proportional to LP share.
    let amount_a_out = proportional_share(lp_amount, reserve_a, lp_supply)?;
    // User gets token B proportional to LP share.
    let amount_b_out = proportional_share(lp_amount, reserve_b, lp_supply)?;
    // Enforce minimum expected token A amount.
    require!(amount_a_out >= min_a_out, DexError::SlippageExceeded);
    // Enforce minimum expected token B amount.
    require!(amount_b_out >= min_b_out, DexError::SlippageExceeded);
    // Burn LP tokens from user to reduce their pool share.
    token::burn(
        // Build CPI context for SPL burn.
        CpiContext::new(
            // SPL token program account.
            ctx.accounts.token_program.to_account_info(),
            // Burn accounts: LP mint, user LP token account, user signer.
            Burn {
                mint: ctx.accounts.lp_mint.to_account_info(),
                from: ctx.accounts.user_lp_token.to_account_info(),
                authority: ctx.accounts.user.to_account_info(),
            },
        ),
        // Exact LP amount to burn.
        lp_amount,
    )?;

    // Cache pool pubkey for PDA seed construction.
    let pool_key = ctx.accounts.pool.key();
    // PDA seeds used by pool_authority to sign vault transfers.
    let authority_seeds: &[&[u8]] = &[
        b"authority",
        pool_key.as_ref(),
        &[ctx.accounts.pool.authority_bump],
    ];

    // Transfer token A from vault to user, signed by pool PDA authority.
    token::transfer(
        // Build signed CPI context using PDA seeds.
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            // Transfer accounts for token A payout.
            Transfer {
                from: ctx.accounts.vault_a.to_account_info(),
                to: ctx.accounts.user_token_a.to_account_info(),
                authority: ctx.accounts.pool_authority.to_account_info(),
            },
            // PDA signer seeds.
            &[authority_seeds],
        ),
        // Amount of token A to send.
        amount_a_out,
    )?;

    // Transfer token B from vault to user, signed by pool PDA authority.
    token::transfer(
        // Build signed CPI context using PDA seeds.
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            // Transfer accounts for token B payout.
            Transfer {
                from: ctx.accounts.vault_b.to_account_info(),
                to: ctx.accounts.user_token_b.to_account_info(),
                authority: ctx.accounts.pool_authority.to_account_info(),
            },
            // PDA signer seeds.
            &[authority_seeds],
        ),
        // Amount of token B to send.
        amount_b_out,
    )?;

    // Instruction completed successfully.
    Ok(())
}
