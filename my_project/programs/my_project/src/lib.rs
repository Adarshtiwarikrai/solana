use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount};

pub mod state;
pub mod errors;
pub mod math;
pub mod contexts;
pub mod instructions;

use contexts::*;
use instructions::{add_liquidity::add_liquidity, initialize_pool::initialize_pool, remove_liquidity::remove_liquidity, swap_exact_in::swap_exact_in};

declare_id!("BuPnkiVCYGdbpiFH3aE9H5BMTvD3qFGGziwvssBP8krE");

#[program]
pub mod my_project {
    use super::*;

    /// Creates a new AMM pool and stores its config/state in the Pool account.
    pub fn initialize_pool(ctx: Context<InitializePool>, fee_bps: u16) -> Result<()> {
        initialize_pool(ctx, fee_bps)
    }

    /// Deposits token A and token B into the pool and mints LP tokens to the user.
    pub fn add_liquidity(
        ctx: Context<AddLiquidity>,
        amount_a_desired: u64,
        amount_b_desired: u64,
        min_lp_out: u64,
    ) -> Result<()> {
        add_liquidity(ctx, amount_a_desired, amount_b_desired, min_lp_out)
    }

    /// Burns user LP tokens and returns proportional token A and token B from the pool.
    pub fn remove_liquidity(
        ctx: Context<RemoveLiquidity>,
        lp_amount: u64,
        min_a_out: u64,
        min_b_out: u64,
    ) -> Result<()> {
        remove_liquidity(ctx, lp_amount, min_a_out, min_b_out)
    }

    /// Swaps an exact input amount of one token for the other using constant-product pricing.
    pub fn swap_exact_in(
        ctx: Context<SwapExactIn>,
        amount_in: u64,
        min_amount_out: u64,
        a_to_b: bool,
    ) -> Result<()> {
        swap_exact_in(ctx, amount_in, min_amount_out, a_to_b)
    }
}

