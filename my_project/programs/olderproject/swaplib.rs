
use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{transfer_checked,Mint, TokenAccount, TokenInterface,TransferChecked},
};

declare_id!("BuPnkiVCYGdbpiFH3aE9H5BMTvD3qFGGziwvssBP8krE");

#[program]
pub mod my_project {
    use super::*;

    pub fn initialize(ctx: Context<Make_Offer>,amount:u64) -> Result<()> {
    let account=TransferChecked{
      from:ctx.accounts.minter_account_a.to_account_info(),
      to:ctx.accounts.vault.to_account_info(),
      mint:ctx.accounts.token_mint_a.to_account_info(),
      authority:ctx.accounts.owner.to_account_info(),
    } 
    let context =CpiContext::new(ctx.account.token_program.to_account_info(),account);
    // why we need token mint a in decimals 
    transfer_checked(context,amount,ctx.token_mint_a.decimals);
    ctx.accounts.offer.set_inner(Offer{
       token_mint_b:ctx.accounts.token_mint_b.key(),
       quantity:amount,
       minter_account_a:ctx.accounts.signer.key(),
       bump:ctx.accounts.offer.bump
    })
        Ok(())
    }
    pub fn offertake(ctx: Context<Take_Offer>) -> Result<()> {
    let account=TransferChecked{
      from:ctx.accounts.taker_account_b.to_account_info(),
      to:ctx.accounts.minter_account_b.to_account_info(),
      mint:ctx.accounts.token_mint_b.to_account_info(),
      authority:ctx.accounts.owner.to_account_info(),
    } 
    let context=CpiContext::new(ctx.accounts.token_program,account),
    transfer_checked(context,ctx.accounts.offer.quantity,ctx.accounts.token_mint_b.decimals);
    seeds=[b"vault",owner.key().as_ref(),[ctx.accounts.offer.bump]];
    signer_seeds= &[&seeds[..]];
    let account_again=TransferChecked{
      from:ctx.accounts.vault.to_account_info(),
      to:ctx.accounts.minter_account_a.to_account_info(),
      mint:ctx.accounts.token_mint_a.to_account_info(),
      authority:ctx.accounts.minter.to_account_info(),
    } 
    let context_again=CpiContext::new_with_signer(ctx.accounts.token_program,account,signer_seeds);
    transfer_checked(context_again,ctx.accounts.offer.quantity,ctx.accounts.token_mint_a.decimals);
    let close_again=CloseAccount{
      account:ctx.accounts.vault,
      destination:ctx.accounts.taker,
      authority:ctx.accounts.maker
    }
    let cpi_context_again=CpiContext::new_with_signer(ctx.accounts.token_program,close_again,signer_seeds);
    close_account(cpi_context_again);
        Ok(())
    }
}

#[account]
pub struct Offer{
  pub token_mint_b:Pubkey,
  pub quantity:u64,
  pub minter_account_a:Pubkey,
  pub bump:u8
}
#[derive(Accounts)]
pub struct Make_Offer{
  #[account(mint::token_program=token_program)]
  pub token_mint_a:InterfaceAccount<'info,Mint>,
  #[account(mint::token_program=token_program)]
  pub token_mint_b:InterfaceAccount<'info,Mint>,
  pub minter_account_a:InterfaceAccount<'info,TokenAccount>
  #[account(
    init, 
    payer=owner
    space = 8 + 32 + 32 + 32 + 8 + 1,
    seeds=[b"vault",owner.key().as_ref()],
    bump,
  )]
  pub offer:Account<'info>,
  #[account(
    init 
    associated_program::mint=mint,
    associated_program::authority=owner,
    associated_program::token_program=token_program
  )]
  pub vault:InterfaceAccount<'info,TokenAccount>,
  #[account(mut)]
  pub owner:Signer<'info>,
  pub system_program:Program<'info,System>,
  pub token_program:Program<'info,TokenInterface>
}


#[derive(Accounts)]
pub struct Make_Offer{
  #[account(mint::token_program=token_program)]
  pub token_mint_a:InterfaceAccount<'info,Mint>,
  #[account(mint::token_program=token_program)]
  pub token_mint_b:InterfaceAccount<'info,Mint>,
  #[account(
    init, 
    payer=owner
    space = 8 + 32 + 32 + 32 + 8 + 1,
    seeds=[b"vault",owner.key().as_ref()],
    bump,
  )]
  pub offer:Account<'info>,
  #[account(
    init 
    associated_program::mint=mint,
    associated_program::authority=owner,
    associated_program::token_program=token_program
  )]
  pub vault:InterfaceAccount<'info,TokenAccount>,
  #[account(
    init_if_needed
    associated_program::mint=mint,
    associated_program::authority=owner,
    associated_program::token_program=token_program
  )]
  pub minter_account_b:InterfaceAccount<'info,TokenAccount>,
  #[account(
    init_if_needed 
    associated_program::mint=mint,
    associated_program::authority=owner,
    associated_program::token_program=token_program
  )]
  pub taker_account_a:InterfaceAccount<'info,TokenAccount>,
  pub taker_account_b:InterfaceAccount<'info,TokenAccount>,
  #[account(mut)]
  pub taker:Signer<'info>,
  #[account(mut)]
  pub minter:Account<'info>,
  pub system_program:Program<'info,System>,
  pub token_program:Program<'info,TokenInterface>,
  pub associated_program:Program<'info,AssociatedToken>
}

