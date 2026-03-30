use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{transfer_checked,Mint, TokenAccount, TokenInterface,TransferChecked},
};
anchor_lang::solana_program::system_instruction;
declare_id!("BuPnkiVCYGdbpiFH3aE9H5BMTvD3qFGGziwvssBP8krE");

#[program]
pub mod my_project {
    use super::*;
    pub fn initialize_vesting(
        ctx: Context<VestingInitialize>,
        duration_days: u64,
        amount: u64,
    ) -> Result<()> {
        let clock = Clock::get()?;
        let start_time = clock.unix_timestamp;
        let expiry_time = start_time + (duration_days as i64) * 24 * 60 * 60;
        let vesting_account = &mut ctx.accounts.vesting;
        vesting_account.signer = ctx.accounts.payer.key();
        vesting_account.amount = amount;
        vesting_account.duration_days = duration_days;
        vesting_account.start_time = start_time;
        vesting_account.end_time = expiry_time;
       let context_transfer=system_instruction::transfer(
        ctx.accounts.payer.key(),
        ctx.accounts.vesting.key(),
        amount,
       )
       invoke(
        &context_transfer,
        &[
            ctx.accounts.payer.to_account_info(),
            ctx.accounts.vesting.to_account_info(),
        ],
       )?
        Ok(());
    }
    pub fn vesting_credit(ctx:Context<VestingCredit>,rate:u64)->Result<()>{
       require!(ctx.accounts.vesting.signer == ctx.accounts.payer.key(),ErrorCode::Unauthorized);
       let clock = Clock::get()?;
       let current_time= clock.unix_timestamp;
       let vesting_account = &mut ctx.accounts.vesting;
       let diff_time=(current_time - vesting_account.start_time)/(24*60*60);
       require!(diff_time >= vesting_account.duration_days/4,ErrorCode::VestingNotStarted);
       let quantity= vesting_account.amount*rate;
       require!(ctx.accounts.vesting.amount >= quantity,ErrorCode::Unauthorized)
        let  seeds=[b"vesting",ctx.accounts.payer.key().as_ref(),[ctx.accounts.vesting.bump]];
        let signer_seeds= &[&seeds[..]];
        vesting_account.amount -= quantity;
        let context_transfer=system_instruction::transfer(
        ctx.accounts.vesting.key(),
        ctx.accounts.payer.key(),
        quantity,
        )
        invoke_signed(
        &context_transfer,
        &[
            ctx.accounts.vesting.to_account_info(),
            ctx.accounts.payer.to_account_info(),
        ],
        signer_seeds,
        )?
        Ok(());
}

}

#[derive(Accounts)]
pub struct VestingInitialize<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
    init,
    payer=payer,
    space=8+32+8+8+8+8,
    seeds=[b"vesting",payer.key()],
    bump,
  )]
    pub vesting: Account<'info, Vesting>,
    pub token_mint_a: InterfaceAccount<'info,Mint>,
    pub token_program: Program<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}
#[derive(Accounts)]
pub struct VestingCredit<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
    mut,
    seeds=[b"vesting",payer.key()],
    bump
  )]
    pub vesting: Account<'info, Vesting>,
    pub token_mint_a: InterfaceAccount<'info,Mint>,
    pub token_program: Program<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

#[account]
pub struct Vesting {
  pub signer: Pubkey,
  pub amount: u64,
  pub duration_days: u64,
  pub start_time: i64,
  pub end_time: i64,
}


#[error_code]
pub enum ErrorCode {
    #[msg("You are not authorized to perform this action")]
    Unauthorized,
    #[msg("Vesting time does not start yet")]
    VestingNotStarted,
    #[msg("Credit has expired")]
    CreditExpired,
    
}
