use anchor_lang::prelude::*;
use anchor_spl::token_2022::{
    self,
    InitializeMint,
    InitializePermanentDelegate,
};

declare_id!("YourProgram1111111111111111111111111111111111");

#[program]
pub mod permanent_delegate_demo {
    use super::*;

    pub fn create_mint_with_permanent_delegate(ctx: Context<CreateMint>) -> Result<()> {
        let mint = &ctx.accounts.mint;
        let payer = &ctx.accounts.payer;

        //-----------------------------------------
        // 1️⃣ Initialize Mint (Token-2022)
        //-----------------------------------------
        token_2022::initialize_mint(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                InitializeMint {
                    mint: mint.to_account_info(),
                    rent: ctx.accounts.system_program.to_account_info(),
                },
            ),
            9,                      // decimals
            &payer.key(),          // mint authority
            None,                  // no freeze authority
        )?;

        //-----------------------------------------
        // 2️⃣ Initialize Permanent Delegate Extension
        //-----------------------------------------
        token_2022::initialize_permanent_delegate(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                InitializePermanentDelegate {
                    mint: mint.to_account_info(),
                    payer: payer.to_account_info(),
                },
            ),
            Some(ctx.accounts.delegate.key()), // the PDA is permanent delegate
        )?;

        Ok(())
    }
}

#[derive(Accounts)]
pub struct CreateMint<'info> {
    /// Payer creates + funds mint account
    #[account(mut)]
    pub payer: Signer<'info>,

    /// The Token-2022 mint account (must have extra space)
    #[account(
        init,
        payer = payer,
        space = 82 + 100,          // Mint + PermanentDelegate extension
        seeds = [b"mint", payer.key().as_ref()],
        bump
    )]
    pub mint: AccountInfo<'info>,

    /// PDA → permanent delegate authority
    #[account(
        seeds = [b"delegate", mint.key().as_ref()],
        bump
    )]
    pub delegate: AccountInfo<'info>,

    /// Token-2022 program
    pub token_program: Program<'info, token_2022::Token2022>,

    /// System program
    pub system_program: Program<'info, System>,
}
