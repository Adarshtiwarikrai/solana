use anchor_lang::prelude::*;
declare_id!("BuPnkiVCYGdbpiFH3aE9H5BMTvD3qFGGziwvssBP8krE");

#[program]
pub mod my_project {
    use super::*;
    pub fn initialize_credit(
        ctx: Context<CreditInitialize>,
        duration_days: u64,
        amount: u64,
    ) -> Result<()> {
        let clock = Clock::get()?;
        let start_time = clock.unix_timestamp;
        let expiry_time = start_time + (duration_days as i64) * 24 * 60 * 60;
        let credit_account = &mut ctx.accounts.credit;
        credit_account.signer = ctx.accounts.payer.key();
        credit_account.amount = amount;
        credit_account.duration_days = duration_days;
        credit_account.start_time = start_time;
        credit_account.end_time = expiry_time;
        Ok(());
    }
    pub fn credit_user(ctx: Context<CreditUser>, value: u64) -> Result<()> {
       require!(ctx.accounts.credit.signer == ctx.accounts.payer.key(),ErrorCode::Unauthorized)
       require!(ctx.accounts.credit.amount >= value,ErrorCode::InsufficientCredit)
        let clock = Clock::get()?;
        let start_time = clock.unix_timestamp;
      require!(ctx.accounts.credit.end_time >start_time,ErrorCode::CreditExpired);
        let credit_account = &mut ctx.accounts.credit;
        credit_account.amount -= value;
        Ok(());
    }
    pub fn buy_credit(ctx: Context<BuyCredit>, duration_days: u64,
        amount: u64,) -> Result<()> {
       require!(ctx.accounts.credit.signer == ctx.accounts.payer.key(),ErrorCode::Unauthorized)
       
        let clock = Clock::get()?;
        let start_time = clock.unix_timestamp;
        let expiry_time = start_time + (duration_days as i64) * 24 * 60 * 60;
        let credit_account = &mut ctx.accounts.credit;
        credit_account.amount += amount;
        credit_account.duration_days = duration_days;
        credit_account.end_time = expiry_time;
        Ok(());
    }
}
#[derive(Accounts)]
pub struct CreditInitialize<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
    init,
    payer=payer,
    space=8+32+8+8+8+8,
    seeds=[b"credit",payer.key()],
    bump,
  )]
    pub credit: Account<'info, Credit>,
    pub system_program: Program<'info, System>,
}
#[derive(Accounts)]
pub struct CreditUser<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
   #[account(
  mut,
  seeds = [b"credit", credit.signer.as_ref()],
  bump
)]
    pub credit: Account<'info, Credit>,
    pub system_program: Program<'info, System>,
}
#[derive(Accounts)]
pub struct BuyCredit<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
  mut,
  seeds = [b"credit", credit.signer.as_ref()],
  bump
)]
    pub credit: Account<'info, Credit>,
    pub system_program: Program<'info, System>,
}
#[account]
pub struct Credit {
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
    #[msg("You Do not have sufficient credit")]
    InsufficientCredit,
    #[msg("Credit has expired")]
    CreditExpired,
    
}
