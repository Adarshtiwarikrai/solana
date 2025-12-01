use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{transfer_checked, Mint, TokenAccount, TokenInterface, TransferChecked},
};

declare_id!("BuPnkiVCYGdbpiFH3aE9H5BMTvD3qFGGziwvssBP8krE");

#[program]
pub mod my_project {
    use super::*;
    //seeds order matter
    //we can not pass multiple  payer at once 
    pub fn initialize_bank(ctx: Context<Bank_send>, quantity: u64) -> Result<()> {
      let account=TransferChecked{
        from:ctx.accounts.minter_account_a.to_account_info(),
        to:ctx.accounts.vault.to_account_info(),
        mint:ctx.accounts.token_mint_a.to_account_info(),
        authority:ctx.accounts.signer.to_account_info()
      }
      let context=CpiContext::new(ctx.accounts.token_program,account);
      transfer_checked(context,quantity,ctx.accounts.token_mint_a.decimals());
      ctx.accounts.bank.set_inner(Bank{
        owner_a:ctx.accounts.signer.key(),
        a_choice:false,
        owner_b:ctx.accounts.owner.key(),
        b_choice:false,
        quantity:quantity,
        bump:ctx.accounts.bank.bump
      });
        Ok(())
    }
    pub fn release_bank(ctx: Context<Bank_release>) -> Result<()> {
      if ctx.accounts.bank.a_choice==true && ctx.accounts.bank.b_choice==true && ctx.accounts.bank.owner_b==ctx.accounts.owner.key(){
        let seeds=[b"bank",ctx.accounts.bank.owner_a.as_ref(),ctx.accounts.bank.owner_b.as_ref(),&[ctx.accounts.bank.bump]];
        let signer_seeds=&[&seeds];
        let account=TransferChecked{
          from:ctx.accounts.vault.to_account_info(),
          to:ctx.accounts.minter_account_b.to_account_info(),
          mint:ctx.accounts.token_mint_a.to_account_info(),
          authority:ctx.accounts.bank.to_account_info()
        };
        let context=CpiContext::new_with_signer(ctx.accounts.token_program,account,signer_seeds);
        transfer_checked(context,ctx.accounts.bank.quantity,ctx.accounts.token_mint_a.decimals());
        Ok(())
      }
       Ok(())
    }
    pub fn change_value(ctx:Context<Bank_change>)->Result<()>{
    let  account=&mut ctx.accounts.bank;
    if(account.owner_a==ctx.accounts.signer.key())
    account.a_choice=true;
    if(account.owner_b==ctx.accounts.signer.key())
    account.b_choice=true;

    Ok(())
    }
  }
#[account]
pub struct Bank{
  pub  owner_a:Pubkey,
  pub  a_choice:bool,
  pub  owner_b:Pubkey,
  pub  b_choice:bool,
  pub  quantity:u64,
  pub  bump:u8
}

#[derive(Accounts)]
pub struct Bank_send{
  pub token_mint_a:InterfaceAccount<'info,Mint>,
  pub minter_account_a:InterfaceAccount<'info,TokenAccount>,
  #[account(
    init,
    payer=signer,
    space=8+32+1+32+1+8+1,
    seeds=[b"bank",signer.key().as_ref(),owner.key().as_ref()],
    bump
  )]
  pub bank:Account<'info,Bank>,
  #[account(
    init,
    associated_token::mint=token_mint_a,
    associated_token::authority=bank,
    associated_token::token_program=token_program
  )]
  pub vault:InterfaceAccount<'info,TokenAccount>,
  pub signer:Signer<'info>,
  pub owner:Signer<'info>,
  pub system_program:Program<'info,System>,
  pub token_program:Program<'info,TokenInterface>,
  pub associated_program:Program<'info,AssociatedToken>
}


#[derive(Accounts)]
pub struct Bank_release{
  pub token_mint_a:InterfaceAccount<'info,Mint>,
  pub minter_account_a:InterfaceAccount<'info,TokenAccount>,
  #[account(
    mut
  )]
  pub bank:Account<'info,Bank>,
  #[account(
    mut
  )]
  pub vault:InterfaceAccount<'info,TokenAccount>,
  #[account(
    init_if_needed,
    associated_token::mint=token_mint_a,
    associated_token::authority=owner,
    associated_token::token_program=token_program
  )]
  pub minter_account_b:InterfaceAccount<'info,TokenAccount>,
  pub signer:Signer<'info>,
  pub owner:Signer<'info>,
  pub system_program:Program<'info,System>,
  pub token_program:Program<'info,TokenInterface>,
  pub associated_program:Program<'info,AssociatedToken>
}









#[derive(Accounts)]
pub struct Bank_change{
  #[account(
    mut
  )]
  pub bank:Account<'info,Bank>,
  pub signer:Signer<'info>,
  pub system_program:Program<'info,System>,

}