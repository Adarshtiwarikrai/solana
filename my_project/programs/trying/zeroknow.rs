use anchor_lang::prelude::*;
use anchor_spl::token_2022::{
    self,
    spl_token_2022::extension::confidential_transfer::*,
    Token2022, Mint, Account,
    InitializeMint, InitializeConfidentialTransferMint,
    InitializeConfidentialTransferAccount, ConfidentialTransferTransfer
};

declare_id!("ConfidTkn1111111111111111111111111111111111");

#[program]
pub mod confidential_token_example {
    use super::*;

    pub fn create_confidential_mint(
        ctx: Context<CreateConfidentialMint>,
        decimals: u8
    ) -> Result<()> {
        // Step 1: Initialize Mint
        token_2022::initialize_mint(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                InitializeMint {
                    mint: ctx.accounts.mint.to_account_info(),
                    rent: ctx.accounts.rent.to_account_info(),
                },
            ),
            decimals,
            &ctx.accounts.mint_authority.key(),
            Some(&ctx.accounts.freeze_authority.key()),
        )?;

        // Step 2: Initialize Confidential Transfer extension
        token_2022::initialize_confidential_transfer_mint(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                InitializeConfidentialTransferMint {
                    mint: ctx.accounts.mint.to_account_info(),
                    authority: ctx.accounts.mint_authority.to_account_info(),
                },
            ),
            0, // maximum pending balance count
        )?;

        Ok(())
    }

    pub fn create_confidential_account(
        ctx: Context<CreateConfidentialAccount>
    ) -> Result<()> {
        // Initialize confidential token account
        token_2022::initialize_confidential_transfer_account(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                InitializeConfidentialTransferAccount {
                    token_account: ctx.accounts.token_account.to_account_info(),
                    mint: ctx.accounts.mint.to_account_info(),
                    authority: ctx.accounts.owner.to_account_info(),
                    payer: ctx.accounts.payer.to_account_info(),
                    system_program: ctx.accounts.system_program.to_account_info(),
                    rent: ctx.accounts.rent.to_account_info(),
                },
            )
        )?;

        Ok(())
    }

    pub fn confidential_transfer(
        ctx: Context<ConfidentialTransferCtx>,
        amount: u64
    ) -> Result<()> {
        token_2022::confidential_transfer(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                ConfidentialTransferTransfer {
                    source: ctx.accounts.from.to_account_info(),
                    destination: ctx.accounts.to.to_account_info(),
                    authority: ctx.accounts.authority.to_account_info(),
                    mint: ctx.accounts.mint.to_account_info(),
                },
            ),
            amount,
        )?;

        Ok(())
    }
}

// ---------------- Accounts ----------------

#[derive(Accounts)]
pub struct CreateConfidentialMint<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(mut)]
    pub mint: Account<'info, Mint>,
    /// CHECK:
    pub mint_authority: UncheckedAccount<'info>,
    /// CHECK:
    pub freeze_authority: UncheckedAccount<'info>,
    pub token_program: Program<'info, Token2022>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct CreateConfidentialAccount<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(mut)]
    pub token_account: Account<'info, Account>,
    #[account(mut)]
    pub mint: Account<'info, Mint>,
    /// CHECK:
    pub owner: UncheckedAccount<'info>,
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct ConfidentialTransferCtx<'info> {
    #[account(mut)]
    pub from: Account<'info, Account>,
    #[account(mut)]
    pub to: Account<'info, Account>,
    /// CHECK:
    pub authority: UncheckedAccount<'info>,
    #[account(mut)]
    pub mint: Account<'info, Mint>,
    pub token_program: Program<'info, Token2022>,
}
