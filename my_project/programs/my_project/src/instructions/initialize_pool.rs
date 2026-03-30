use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount};

use crate::contexts::InitializePool;
use crate::errors::DexError;
use crate::state::Pool;

/// Initializes pool state and stores PDA bumps and fee configuration.
pub fn initialize_pool(ctx: Context<InitializePool>, fee_bps: u16) -> Result<()> {
    require!(fee_bps <= 1_000, DexError::FeeTooHigh);

    let pool = &mut ctx.accounts.pool;
    pool.authority = ctx.accounts.authority.key();
    pool.token_a_mint = ctx.accounts.token_a_mint.key();
    pool.token_b_mint = ctx.accounts.token_b_mint.key();
    pool.vault_a = ctx.accounts.vault_a.key();
    pool.vault_b = ctx.accounts.vault_b.key();
    pool.lp_mint = ctx.accounts.lp_mint.key();
    pool.bump = ctx.bumps.pool;
    pool.authority_bump = ctx.bumps.pool_authority;
    pool.fee_bps = fee_bps;

    Ok(())
}
