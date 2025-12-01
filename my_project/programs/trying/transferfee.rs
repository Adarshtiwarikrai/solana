use anchor_lang::prelude::*;
use anchor_spl::token_2022::{
    initialize_transfer_fee_config, InitializeTransferFeeConfig, 
    Mint, Token2022
};

#[derive(Accounts)]
pub struct InitTokenWithFee<'info> {
    #[account(
        init,
        payer = payer,
        mint::decimals = 9,
        mint::authority = mint_authority,
        extensions::transfer_fee_config = true, // enable extension
    )]
    pub mint: Account<'info, Mint>,

    #[account(mut)]
    pub payer: Signer<'info>,

    /// CHECK: mint authority PDA
    pub mint_authority: UncheckedAccount<'info>,

    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<InitTokenWithFee>) -> Result<()> {
    let mint = &ctx.accounts.mint;

    // Initialize transfer fee extension
    initialize_transfer_fee_config(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            InitializeTransferFeeConfig {
                mint: mint.to_account_info(),
                transfer_fee_config_authority: ctx.accounts.mint_authority.to_account_info(),
                withdraw_withheld_authority: ctx.accounts.mint_authority.to_account_info(),
            },
        ),
        100,   // 1% fee = 100 basis points
        10_000_000, // Max fee
    )?;

    Ok(())
}
