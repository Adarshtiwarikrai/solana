use anchor_lang::prelude::*;
use anchor_lang::solana_program::{program::invoke, system_instruction};
use spl_token_2022::instruction as token2022_instruction;
use spl_token_metadata_interface::{
    instruction as token_metadata_instruction,
    state::{Authority, TokenMetadata},
};
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{token_metadata_initialize,Token2022,TokenMetadataInitialize,
    transfer_checked, Mint, TokenAccount, TokenInterface, TransferChecked},
    
};

declare_id!("BuPnkiVCYGdbpiFH3aE9H5BMTvD3qFGGziwvssBP8krE");

#[program]
pub mod my_project {
    use super::*;
    //seeds order matter
    //we can not pass multiple  payer at once s
    pub fn initialize_bank(ctx: Context<Mint_Account>,name:String,url:String,symbol:String,decimals:u8,supply:u64,plan:String,days:u64) -> Result<()> {
      let mint_space=165+1024;
      let rent=Rent::get();
      let lamports=rent.minimum_balance(mint_space as usize);
      
      
    }
    
  }

  