use anchor_lang::prelude::*;

#[account]
pub struct Pool {
    pub authority: Pubkey,
    pub token_a_mint: Pubkey,
    pub token_b_mint: Pubkey,
    pub vault_a: Pubkey,
    pub vault_b: Pubkey,
    pub lp_mint: Pubkey,
    pub bump: u8,
    pub authority_bump: u8,
    pub fee_bps: u16,
}

impl Pool {
    pub const LEN: usize = 8 + (32 * 6) + 1 + 1 + 2;
}
