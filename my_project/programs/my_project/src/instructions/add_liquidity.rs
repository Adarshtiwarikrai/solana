// Import Anchor prelude (Result, Context, require!, etc.).
use anchor_lang::prelude::*;
// Import SPL token CPI helpers for transfer/mint operations.
use anchor_spl::token::{self, Mint, MintTo, Token, TokenAccount, Transfer};

// Bring in the account validation struct for this instruction.
use crate::contexts::AddLiquidity;
// Bring in custom program errors.
use crate::errors::DexError;
// Bring in AMM math helpers.
use crate::math::{integer_sqrt, proportional_share};

/// Adds liquidity into the pool and mints LP tokens representing the user's share.
pub fn add_liquidity(
    // Accounts context containing user, pool, vaults, LP mint and token program.
    ctx: Context<AddLiquidity>,
    // Desired amount of token A to deposit.
    amount_a_desired: u64,
    // Desired amount of token B to deposit.
    amount_b_desired: u64,
    // Minimum acceptable LP tokens to mint (slippage protection).
    min_lp_out: u64,
) -> Result<()> {
    // Require non-zero desired amounts for both tokens.
    require!(amount_a_desired > 0 && amount_b_desired > 0, DexError::InvalidAmount);

    // Read current pool reserves from vault token accounts.
    let reserve_a = ctx.accounts.vault_a.amount;
    let reserve_b = ctx.accounts.vault_b.amount;
    // Read total LP supply to determine proportional minting.
    let lp_supply = ctx.accounts.lp_mint.supply;

    // Decide how much to actually deposit and how many LP to mint.
    let (amount_a, amount_b, lp_out) = if lp_supply == 0 {
        // First liquidity: mint LP proportional to sqrt(A * B).
        let initial_lp = integer_sqrt(
            (amount_a_desired as u128)
                .checked_mul(amount_b_desired as u128)
                .ok_or(DexError::MathOverflow)?,
        ) as u64;
        // Ensure initial LP is positive.
        require!(initial_lp > 0, DexError::InvalidAmount);
        // Take all provided amounts; mint computed initial LP.
        (amount_a_desired, amount_b_desired, initial_lp)
    } else {
        // Subsequent liquidity: keep pool price ratio by minting proportionally.
        require!(reserve_a > 0 && reserve_b > 0, DexError::InvalidPoolState);

        // Compute potential LP from each side independently.
        let lp_from_a = proportional_share(amount_a_desired, lp_supply, reserve_a)?;
        let lp_from_b = proportional_share(amount_b_desired, lp_supply, reserve_b)?;
        // Actual LP minted is the min of the two sides.
        let lp_to_mint = lp_from_a.min(lp_from_b);
        require!(lp_to_mint > 0, DexError::InvalidAmount);

        // Scale down token amounts to match the LP actually minted.
        let needed_a = proportional_share(lp_to_mint, reserve_a, lp_supply)?;
        let needed_b = proportional_share(lp_to_mint, reserve_b, lp_supply)?;
        (needed_a, needed_b, lp_to_mint)
    };

    // Enforce minimum LP out for slippage/price movement protection.
    require!(lp_out >= min_lp_out, DexError::SlippageExceeded);

    // Transfer the exact token A amount from user into the pool's vault A.
    token::transfer(
        // Build CPI context for SPL transfer.
        CpiContext::new(
            // SPL token program account.
            ctx.accounts.token_program.to_account_info(),
            // Transfer accounts for token A deposit.
            Transfer {
                from: ctx.accounts.user_token_a.to_account_info(),
                to: ctx.accounts.vault_a.to_account_info(),
                authority: ctx.accounts.user.to_account_info(),
            },
        ),
        // Amount of token A to deposit.
        amount_a,
    )?;

    // Transfer the exact token B amount from user into the pool's vault B.
    token::transfer(
        // Build CPI context for SPL transfer.
        CpiContext::new(
            // SPL token program account.
            ctx.accounts.token_program.to_account_info(),
            // Transfer accounts for token B deposit.
            Transfer {
                from: ctx.accounts.user_token_b.to_account_info(),
                to: ctx.accounts.vault_b.to_account_info(),
                authority: ctx.accounts.user.to_account_info(),
            },
        ),
        // Amount of token B to deposit.
        amount_b,
    )?;

    // Derive PDA signer seeds for the pool authority (LP mint authority).
    let pool_key = ctx.accounts.pool.key();
    let authority_seeds: &[&[u8]] = &[
        b"authority",
        pool_key.as_ref(),
        &[ctx.accounts.pool.authority_bump],
    ];

    // Mint LP tokens to the user equal to the computed LP out.
    token::mint_to(
        // Build signed CPI context for mint_to with PDA authority.
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            // Mint accounts (LP mint, user LP token account, mint authority PDA).
            MintTo {
                mint: ctx.accounts.lp_mint.to_account_info(),
                to: ctx.accounts.user_lp_token.to_account_info(),
                authority: ctx.accounts.pool_authority.to_account_info(),
            },
            // PDA signer seeds.
            &[authority_seeds],
        ),
        // Number of LP tokens to mint for the user.
        lp_out,
    )?;

    // Instruction completed successfully.
    Ok(())
}
