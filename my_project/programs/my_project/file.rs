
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
     let context = TransferChecked{
        from:ctx.accounts.maker_token_account_a.to_account_info(),
        to:ctx.accounts.vault.to_account_info(),
        mint:ctx.accounts.token_mint_a.to_account_info(),
        authority:ctx.accounts.maker.to_account_info()
    };
    let cpi_context=CpiContext::new(ctx.accounts.token_program.to_account_info(),context);
    transfer_checked(cpi_context,amount,ctx.accounts.token_mint_a.decimals);
    ctx.accounts.offer.set_inner(Offer{
        maker:ctx.accounts.maker.key(),
        token_mint_a:ctx.accounts.token_mint_a.key(),
        token_mint_b:ctx.accounts.token_mint_b.key(),
        token_mint_quantity:amount,
        bump:ctx.accounts.offer.bump
    })

    // why we use ctx.bumps.offer in all we first pass offer then bumps 
        Ok(())
    }
    pub fn offertake(ctx: Context<Take_Offer>) -> Result<()> {
      let context = TransferChecked{
        from:ctx.accounts.taker_account_b.to_account_info(),
        to:ctx.accounts.maker_account_b.to_account_info(),
        mint:ctx.accounts.token_mint_b.to_account_info(),
        authority:ctx.accounts.taker.to_account_info()
    };
    let cpi_context=CpiContext::new(ctx.accounts.token_program.to_account_info(),context);
    transfer_checked(cpi_context,ctx.accounts.offer.token_mint_quantity,ctx.accounts.token_mint_a.decimals);
    let seeds=&[b"vault",ctx.accounts.maker.key().as_ref(),[ctx.accounts.offer.bump]];
    let signer_seeds = &[&seeds[..]];
    let accounts=TransferChecked{
        from:ctx.accounts.vault.to_account_info(),
        to:ctx.accounts.taker_account_a.to_account_info(),
        mint:ctx.accounts.token_mint_a.to_account_info(),
        authority:ctx.accounts.maker.to_account_info()
    }
    // why we use new with signer 
    let cpi_context_again=CpiContext::new_with_signer(ctx.accounts.token_program.to_account_info(),accounts,signer_seeds);
    transfer_checked(cpi_context_again,ctx.accounts.token_mint_quantity,ctx.accounts.token_mint_a.decimals);
    // why we use close account with this 
    // even we use why to send coin to taker 
    let accounts_again=CloseAccount{
        account:ctx.accounts.vault,
        destination:ctx.accounts.taker,
        authority:ctx.accounts.offer
    }
    CpiContext::new_with_signer(ctx.accounts.token_program.to_account_info(),accounts_again,signer_seeds);
        Ok(())
    }
}

#[account]
pub struct Offer {
   pub maker:Pubkey,
   pub token_mint_a:Pubkey,
   pub token_mint_b:Pubkey,
   pub token_mint_quantity:u64,
   pub bump:u8
}

#[derive(Accounts)]
pub struct Make_Offer{
  #[account(mint::token_program=token_program)]
  pub token_mint_a:InterfaceAccount<'info,Mint>,
  #[account(mint::token_program=token_program)]
  pub token_mint_b:InterfaceAccount<'info,Mint>,
  #[account(
    mut,
    associated_token::mint=token_mint_a,
    associated_token::authority=maker,
    associated_token::token_program=token_program
  )]
  pub maker_token_account_a:InterfaceAccount<'info,TokenAccount>,
  #[account(
    
    init,
    payer=maker,
    space = 8 + 32 + 32 + 32 + 8 + 1,
    seeds=[b"vault",maker.key().as_ref()],
    bump
  )]
  pub offer:Account<'info,Offer>,
  #[account(
    init,
    payer=maker,
    associated_token::mint=token_mint_a,
    associated_token::authority=maker,
    associated_token::token_program=token_program
  )]
  pub vault:InterfaceAccount<'info,TokenAccount>,
  #[account(mut)]
  pub maker:Signer<'info>,
  pub system_program:Program<'info,System>,
  pub associated_program:Program<'info,AssociatedToken>,
  pub token_program:Program<'info,TokenInterface>
}


#[derive(Accounts)]
pub struct Take_Offer{
  #[account(mint::token_program=token_program)]
  pub token_mint_a:InterfaceAccount<'info,Mint>,
  #[account(mint::token_program=token_program)]
  pub token_mint_b:InterfaceAccount<'info,Mint>,
  
  #[account(
    init_if_needed,
    payer=taker,
    associated_token::mint=token_mint_a,
    associated_token::authority=authority,
    associated_token::token_program=token_program
  )]
  pub maker_account_b:InterfaceAccount<'info,TokenAccount>,
    #[account(
    init_if_needed,
    payer=maker,
    associated_token::mint=token_mint_a,
    associated_token::authority=authority,
    associated_token::token_program=token_program
  )]
  pub taker_account_a:InterfaceAccount<'info,TokenAccount>,
   #[account(
    mut,
    associated_token::mint=token_mint_a,
    associated_token::authority=authority,
    associated_token::token_program=token_program
  )]
  pub taker_account_b:InterfaceAccount<'info,TokenAccount>,
  #[account(
    mut,
    associated_token::mint=token_mint_a,
    associated_token::authority=authority,
    associated_token::token_program=token_program
  )]
  pub vault:InterfaceAccount<'info,TokenAccount>,
  #[account(
    mut,
    close = maker,
    has_one=maker,
    has_one=token_mint_a,
    has_one=token_mint_b
  )]
  pub offer:Account<'info,Offer>,
  #[account(mut)]
  pub maker:SystemAccount<'info>,
  #[account(mut)]
  pub taker:Signer<'info>,
  pub system_program:Program<'info,System>,
  pub associated_program:Program<'info,AssociatedToken>,
  pub token_program:Program<'info,TokenInterface>
}

