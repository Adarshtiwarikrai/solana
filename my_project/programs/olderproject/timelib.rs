
use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{transfer_checked,Mint, TokenAccount, TokenInterface,TransferChecked},
};

declare_id!("BuPnkiVCYGdbpiFH3aE9H5BMTvD3qFGGziwvssBP8krE");

#[program]
pub mod my_project {
    use super::*;

    
    pub fn initialize_bank(ctx: Context<Bank_offer>,quantity:u64) -> Result<()> {
      let now = Clock::get()?.unix_timestamp;
      let six_hours_later = now + (6 * 3600);
      let account=TransferChecked{
        from:ctx.accounts.minter_account_a.to_account_info(),
        to:ctx.accounts.vault.to_account_info(),
        mint:ctx.accounts.token_mint_a.to_account_info(),
        authority:ctx.accounts.signer.to_account_info()
      }
      let context=CpiContext::new(ctx.accounts.token_program,account);
      transfer_checked(context,quantity,ctx.accounts.token_mint_a.decimals);
      ctx.accounts.bank.set_inner(Bank{
        token_mint:ctx.accounts.token_mint_a.key(),
        amount:quantity,
        owner_add:ctx.accounts.signer.key(),
        bump:ctx.accounts.bank.bump,
        endtime:six_hours_later
      })
        Ok(())
    }
    pub fn release_bank(ctx: Context<Release_offer>) -> Result<()> {
       let now = Clock::get()?.unix_timestamp;
       let seeds =[b"bank",ctx.accounts.signer.key().as_ref(),&[ctx.accounts.bank.bump]];
       let signer_seeds=&[&seeds];
       if now>=ctx.accounts.bank.endtime{
        let account=TransferChecked{
        from:ctx.accounts.vault.to_account_info(),
        to:ctx.accounts.minter_account_a.to_account_info(),
        mint:ctx.accounts.token_mint_a.to_account_info(),
        authority:ctx.accounts.bank.to_account_info()
      }
      let context=CpiContext::new_with_signer(ctx.accounts.token_program,account,signer_seeds);
      transfer_checked(context,ctx.accounts.bank.amount,ctx.accounts.token_mint_a.decimals);
     
       }

      Ok(())
    }
    
}

#[account]
pub struct Bank{
  pub token_mint:Pubkey,
  pub amount:u64,
  pub owner_add:Pubkey,
  pub bump:u8,
  pub endtime:i64,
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
  #[account(
      init_if_needed,
      associated_token::mint=token_mint_a,
      associated_token::authority=bank,
      associated_token::token_program=token_program
    )]

  pub vault:InterfaceAccount<'info,TokenAccount>,
  pub minter_account_a:InterfaceAccount<'info,TokenAccount>,
  pub system_program:Program<'info,System>,
  pub token_program:Program<'info,TokenInterface>
}

#[derive(Accounts)]
pub struct Release_offer{
  pub signer:Signer<'info>,
  pub token_mint_a:InterfaceAccount<'info,Mint>,
  #[account(
  mut
  )]
  pub bank:Account<'info,Bank>,
  #[account(
      mut,
      associated_token::mint=token_mint_a,
      associated_token::authority=bank,
      associated_token::token_program=token_program
    )]

  pub vault:InterfaceAccount<'info,TokenAccount>,
  pub minter_account_a:InterfaceAccount<'info,TokenAccount>,
  pub system_program:Program<'info,System>,
  pub token_program:Program<'info,TokenInterface>,
  pub associated_program:Program<'info,TokenInterface>
}

