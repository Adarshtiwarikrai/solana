
use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{transfer_checked,Mint, TokenAccount, TokenInterface,TransferChecked},
};

declare_id!("BuPnkiVCYGdbpiFH3aE9H5BMTvD3qFGGziwvssBP8krE");

#[program]
pub mod my_project {
    use super::*;

    pub fn initialize(ctx: Context<Time_offer>) -> Result<()> {
      let now = Clock::get()?.unix_timestamp;
      let six_hours_later = now + (6 * 3600);
       ctx.accounts.time.set_inner(Time{
         clock:six_hours_later
       })
        Ok(())
    }
    pub fn initialize_bank(ctx: Context<Bank_offer>) -> Result<()> {
      let account=TransferChecked{
        from:ctx.accounts.minter_account_a.to_account_info()
        to:ctx.accounts.vault.to_account_info(),
        mint:ctx.accounts.token_mint_a.to_account_info(),
        authority:ctx.accounts.signer.to_account_info()
      }
      let context=CpiContext::new(account,)
        Ok(())
    }
    
}

#[account]
pub struct Bank{
  pub token_mint:Pubkey,
  pub amount:u64,
  pub owner_add:Pubkey,
  pub bump:u8,
  pub starttime:i64,
}
#[account]
pub struct Time{
 pub clock:i64
}
#[derive(Accounts)]
pub struct Bank_offer{
  pub signer:Signer<'info>,
  pub token_mint_a:InterfaceAccount<'info,Mint>,
  #[account(
  init,
  payer=signer,
  space=8+32+8+32+1+8,
  seeds=[b"bank",signer.key().as_ref()],
  bump
  )]
  pub bank:Account<'info,Bank>,
  #[
    account(
      init_if_needed,
      associated_program::mint=mint,
      associated_program::authority=signer,
      associated_program::token_program=token_program
    )]

  pub vault:InterfaceAccount<'info,TokenAccount>,
  pub minter_account_a=InterfaceAccount<'info,TokenAccount>,
  pub system_program:Program<'info,System>,
  pub token_program:Program<'info,TokenInterface>
}
#[derive(Accounts)]
pub struct Time_offer{
  pub signer:Signer<'info>,
  #[account(
  init,
  payer=signer,
  space=8+8,
  seeds=[b"time",signer.key().as_ref()],
  bump
  )]
  pub time:Account<'info,Time>,
  pub system_program:Program<'info,System>
}