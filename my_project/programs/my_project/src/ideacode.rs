use anchor_lang::prelude::*;
use anchor_lang::solana_program::sysvar::clock::Clock;
use anchor_lang::system_program;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_2022::{
        initialize_mint2, MintTo, Token2022,
    },
    token_interface::{
        non_transferable_mint_initialize, NonTransferableMintInitialize,
        default_account_state_initialize, DefaultAccountStateInitialize,
        AccountState, TokenInterface,
    },
};

declare_id!("BuPnkiVCYGdbpiFH3aE9H5BMTvD3qFGGziwvssBP8krE");

#[program]
pub mod subscription_nft {
    use super::*;
    pub fn initialize_subscription(
        ctx: Context<InitializeSubscription>,
        name: String,
        symbol: String,
        url: String,
        plan: String,
        duration_days: u64,
    ) -> Result<()> {
       
        let clock = Clock::get()?;
        let start_time = clock.unix_timestamp;
        let expiry_time = start_time + (duration_days as i64) * 24 * 60 * 60;

   
        let cpi_accounts = NonTransferableMintInitialize {
            mint: ctx.accounts.mint.key(),
            authority: ctx.accounts.subscription_pda.key(),
        };
        let cpi_ctx = CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts);
        non_transferable_mint_initialize(cpi_ctx)?;

       
        let cpi_accounts = DefaultAccountStateInitialize {
            token_program_id: ctx.accounts.token_program.key(),
            mint: ctx.accounts.mint.key(),
        };
        let cpi_ctx = CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts);
        default_account_state_initialize(cpi_ctx, AccountState::Frozen)?;

        let seeds = &[b"subscription", ctx.accounts.signer.key.as_ref()];
        let bump = *ctx.bumps.get("subscription_pda").unwrap();
        let signer_seeds = &[&[seeds, &[bump]] as &[_]];


        let metadata=metadata_pointer_ix::initialize(
            Token2022::id(),
            ctx.accounts.mint.key(),
            Some(ctx.accounts.subscription_pda.key()),
            Some(ctx.accounts.metadata.key())
        ).invoke_signed( 
        [ctx.accounts.min.to_account_info(),
        ctx.accounts.subscription_pda.to_account_info(),
        ctx.accounts.metadata.to_account_info()],
        &[seeds]
        )
        let cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            initialize_mint2::InitializeMint2 {
                mint: ctx.accounts.mint.to_account_info(),
            },
            signer_seeds,
        );
        initialize_mint2(cpi_ctx, ctx.accounts.subscription_pda.key(), None,0)?;

      
        let cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            MintTo {
                mint: ctx.accounts.mint.to_account_info(),
                destination : ctx.accounts.user_token_account.to_account_info(),
                authority: ctx.accounts.subscription_pda.to_account_info(),
            },
            signer_seeds,
        );
        anchor_spl::token_2022::mint_to(cpi_ctx, 1)?;

      
        let subscription = &mut ctx.accounts.subscription_pda;
        subscription.owner = ctx.accounts.signer.key();
        subscription.plan = plan;
        subscription.start_time = start_time;
        subscription.expiry_time = expiry_time;
        Ok(())
    }

    pub fn renew_subscription(ctx: Context<RenewSubscription>, duration_days: u64) -> Result<()> {
        let clock = Clock::get()?;
        let subscription = &mut ctx.accounts.subscription_pda;

        require!(ctx.accounts.signer.key() == subscription.owner, ErrorCode::Unauthorized);

        let new_expiry = clock.unix_timestamp + (duration_days as i64) * 24 * 60 * 60;
        subscription.start_time = clock.unix_timestamp;
        subscription.expiry_time = new_expiry;

        
        anchor_spl::token_interface::default_account_state_update(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                anchor_spl::token_interface::DefaultAccountStateUpdate {
                    token_program_id: ctx.accounts.token_program.to_account_info(),
                    token_account: ctx.accounts.user_token_account.to_account_info(),
                },
            ),
            AccountState::Initialized,
        )?;

        Ok(())
    }
    pub fn expiry_subscription(ctx: Context<ExpireSubscription>) -> Result<()> {
        let clock = Clock::get()?;
        let start_time = clock.unix_timestamp;
        let subscription = &mut ctx.accounts.subscription_pda;

        require!(ctx.accounts.signer.key() == subscription.owner, ErrorCode::Unauthorized);

        if start_time>subscription.expiry_time{
         anchor_spl::token_interface::default_account_state_update(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                anchor_spl::token_interface::DefaultAccountStateUpdate {
                    token_program_id: ctx.accounts.token_program.key(),
                    token_account: ctx.accounts.user_token_account.key(),
                },
            ),
            AccountState::Frozen,
        )?;
          return err!(ErrorCode::SubscriptionExpired);
        }
        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitializeSubscription<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(mut)]
    pub mint: InterfaceAccount<'info,Mint>,

    #[account(
        init,
        payer = signer,
        seeds = [b"subscription", signer.key().as_ref()],
        bump,
        space = 8 + 32 + 64 + 8 + 8 // owner + plan + start + expiry
    )]
    pub subscription_pda: Account<'info, SubscriptionData>,

    #[account(
        init_if_needed,
        associated_token_program::mint=mint,
        associated_token_program::authority=signer,
        associated_token_program::token_program=token_program
    )]
    pub user_token_account: InterfaceAccount<'info,Account>,

    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct RenewSubscription<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(mut, seeds = [b"subscription", signer.key().as_ref()], bump)]
    pub subscription_pda: Account<'info, SubscriptionData>,

    #[account(mut)]
    pub user_token_account: AccountInfo<'info>,

    pub token_program: Program<'info, Token2022>,
}

#[derive(Accounts)]
pub struct ExpireSubscription<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(mut, seeds = [b"subscription", signer.key().as_ref()], bump)]
    pub subscription_pda: Account<'info, SubscriptionData>,

    #[account(mut)]
    pub user_token_account: AccountInfo<'info>,

    pub token_program: Program<'info, Token2022>,
}

#[account]
pub struct SubscriptionData {
    pub owner: Pubkey,
    pub plan: String,
    pub start_time: i64,
    pub expiry_time: i64,
}

#[error_code]
pub enum ErrorCode {
    #[msg("You are not authorized to perform this action")]
    Unauthorized,
    #[msg("Subscription has expired")]
    SubscriptionExpired,
}
