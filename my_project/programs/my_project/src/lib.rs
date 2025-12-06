use anchor_lang::prelude::*;
use anchor_lang::solana_program::{program::invoke, system_instruction};
use spl_token_2022::instruction as token2022_instruction;
use spl_token_metadata_interface::{
    instruction as token_metadata_instruction,
    state::{Authority, TokenMetadata},
};
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{transfer_checked, Mint, TokenAccount, TokenInterface, TransferChecked},
};

declare_id!("BuPnkiVCYGdbpiFH3aE9H5BMTvD3qFGGziwvssBP8krE");

#[program]
pub mod my_project {
    use super::*;
    //seeds order matter
    //we can not pass multiple  payer at once s
    pub fn initialize_bank(ctx: Context<Mint_Account>, name:String,url:String,Symbol:String,decimals:u8,supply:u64) -> Result<()> {
      let mint_space=165+1024;
      let rent=Rent::get();
      let lamports=rent.minimum_balance(mint_space as usize);
     invoke(
       system_instruction::create_account(
        ctx.accounts.signer.key();
        ctx.accounts.mint.key(),
        lamports,
        mint_space,
        &spl_token_2022::id(),
       ),
       &[
        ctx.accounts.signer.to_account_info(),
        ctx.accounts.mint.to_account_info(),
        ctx.accounts.system_program.to_account_info(),
       ]
     );
     invoke(
      token2022_instruction::initialize_metadata_pointer(
        //token_program id 
         &spl_token_2022::id(),
         //for which we create metadata account
         ctx.accounts.mint.key(),
         //update authority 
         ctx.accounts.update_authority.key(),
         //where we gonna store metadata for onchain it is same on mint  account
         (ctx.accounts.mint.key())  
      ),
      &[
        ctx.accounts.mint.to_account_info(),
        ctx.accounts.update_authority.to_account_info(),
        ctx.accounts.token_program.to_account_info()
      ]);
      invoke(
        token2022_instruction::initialize_mint2(
          // why we need this 
          &spl_token_2022::id(),
          ctx.accounts.mint.key(),
          ctx.accounts.mint_authority.key(),
          Some(ctx.accounts.freeze_authority.key()),
          supply,
          decimals
        ),
        &[ctx.accounts.mint.to_account_info(),
        ctx.accounts.mint_authority.to_account_info(),
        ctx.accounts.freeze_authority.to_account_info(),
        ctx.accounts.token_program.to_account_info(),
        //what does this do 
        ctx.accounts.rent.to_account_info()
        ]);
      let metadata=TokenMetadata{
       name,
       symbol,
       uri:url,
       //we cannot write like this 
       //update_authority:ctx.accounts.update_authority.key(),
       update_authority:Authority::Address(ctx.accounts.update_authority.key()),
       additional_metadata: vec![],
      }
      invoke(
         token_metadata_instruction::initialize(
          &spl_token_2022::id(),
          ctx.accounts.mint.key(),
          ctx.accounts.update_authority.key(),
          metadata
      ),
      &[
        ctx.accounts.mint.to_account_info(),
        ctx.accounts.update_authority.to_account_info(),
        ctx.accounts.token_program.to_account_info()
      ])
      invoke(
        token2022_instruction::mint_to(
           &spl_token_2022::id(),
          ctx.accounts.mint.key(),
          ctx.accounts.mint_authority.key(),
          ctx.accounts.token_account_a.key(),
          &[],
          1
        ),
        [
          ctx.accounts.mint.to_account_info(),
          ctx.accounts.token_account_a.to_account_info(),
          ctx.accounts.mint_authority.to_account_info(),
          ctx.accounts.token_program.to_account_info()
        ]
      )
    }
    
  }

#[derive(Accounts)]
pub struct Mint_Account{
  #[account(
    mut
  )]
  pub mint:UncheckedAccount<'info>,
  #[account(
    mut
  )]
  pub signer:Signer<'info>,
  pub update_authority:Signer<'info>,
  pub mint_authority:Signer<'info>,
  pub freeze_authority:Signer<'info>,
  pub token_account_a:InterfaceAccount<'info,TokenAccount>,
  pub token_program:Program<'info,TokenInterface>
  pub system_program:Program<'info,System>,
  pub associated_program:Program<'info,AssociatedToken>
}