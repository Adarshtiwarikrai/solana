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
    pub fn initialize_bank(ctx: Context<Mint_Account>,name:String,url:String,symbol:String,decimals:u8,supply:u64,plan:String,days:u64) -> Result<()> {
      let mint_space=165+1024;
      let rent=Rent::get();
      let lamports=rent.minimum_balance(mint_space as usize);
      invoke(
        system_instruction::create_account(
          ctx.accounts.signer.key(),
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
      )?;
      let mint_key = ctx.accounts.mint.key();
      let seeds: &[&[u8]] = &[b"vault", mint_key.as_ref(), &[ctx.accounts.vault.bump]];
      invoke_signed(
        token2022_instruction::initialize_metadata_pointer(
          ctx.accounts.mint.key(),
          ctx.accounts.vault.key(),
          Some(ctx.accounts.mint.key()),
          &spl_token_2022::id(),
        ),
        [
        ctx.accounts.mint.to_account_info(),
        ctx.accounts.vault.to_account_info(),
        ctx.accounts.token_program.to_account_info()
        ],
        [seeds]
      )?;
      invoke_signed(
        token2022_instruction::initialize_mint2(
          ctx.accounts.mint.key(),
          ctx.accounts.vault.key(),
          Some(ctx.accounts.vault.key()),
          decimals,
          &spl_token_2022::id(),
        ),
        &[
        ctx.accounts.mint.to_account_info(),
        ctx.accounts.vault.to_account_info(),
        ctx.accounts.token_program.to_account_info()
        ],
        [seeds]
      )?;
      invoke_signed(
        token_metadata_instruction::initialize(
          ctx.accounts.mint.key(),
          ctx.accounts.vault.key(),
          Some(ctx.accounts.mint.key()),
          Some(ctx.accounts.vault.key()),
          name,
          symbol,
          uri:url,
          &spl_token_2022::id(),
        ),
        &[
          ctx.accounts.mint.to_account_info(),
          ctx.accounts.vault.to_account_info(),
          ctx.accounts.token_program.to_account_info()
        ],
        [seeds]
      )?;
      let clock = Clock::get()?;
      let expiry = clock.unix_timestamp + (days as i64 * 86400);
      invoke_signed(
        token_metadata_instruction::update_field(
          &spl_token_2022::id(),
          ctx.accounts.mint.key(),
          ctx.accounts.vault.key(),
          "additional_metadata".to_string(),
          serde_json::to_string(&json!({"plan": plan, "expiry": expiry}))?,
        ),
        [
          ctx.accounts.mint.to_account_info(),
          ctx.accounts.vault.to_account_info(),
          ctx.accounts.token_program.to_account_info(),
        ],
        [seeds]
      )?;
      invoke_signed(
        token2022_instruction::mint_to(
          &spl_token_2022::id(),
          ctx.accounts.mint.key(),
          ctx.accounts.token_accounts.key(),
          ctx.accounts.vault.key(),
          [],
          1
        ),
        &[
          ctx.accounts.mint.to_account_info(),
          ctx.accounts.vault.to_account_info(),
          ctx.accounts.token_accounts.to_account_info(),
          ctx.accounts.token_program.to_account_info()
        ],
        [seeds]
      )?;
      Ok(());
    }
    
  }
  #[account]
  pub struct Mint_data{
    pub bump:u8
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
    #[account(
      init,
      space=8+32,
      payer=signer,
      seeds=[b"vault",mint.key().as_ref()],
      bump
    )]
    pub vault:Account<'info,Mint_data>,
    #[account(
    init_if_needed,
    payer = signer,
    associated_token::mint = mint,
    associated_token::authority = signer
    )]
    pub token_accounts: Account<'info, TokenAccount>,
    pub token_program:Program<'info,Token2022>,
    pub system_program:Program<'info,System>
  }