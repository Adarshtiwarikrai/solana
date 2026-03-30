use anchor_lang::prelude::*;
use anchor_spl::{
associated_token::AssociatedToken,
token_interface::{
Mint, TokenAccount, TokenInterface,
NonTransferableMintInitialize, non_transferable_mint_initialize,
DefaultAccountStateInitialize, default_account_state_initialize,
DefaultAccountStateUpdate, default_account_state_update,
Approve, Revoke,
},
};
use spl_token_2022::extension::ExtensionType;
use spl_token_2022::state::AccountState;
declare_id!("BuPnkiVCYGdbpiFH3aE9H5BMTvD3qFGGziwvssBP8krE");

#[program]
pub mod my_project {
    use super::*;
    
    pub fn initialize_bank(ctx:Context<NFTInitialize>,duration_days: u64) -> Result<()> {
        let clock = Clock::get()?;
        let start_time = clock.unix_timestamp;
        let expiry_time = start_time + (duration_days as i64 * 86400);
        let extensions = vec![
                    ExtensionType::NonTransferable,
                    ExtensionType::DefaultAccountState,
                    ExtensionType::MetadataPointer,
                            ];


        let mint_len = ExtensionType::get_account_len::<spl_token_2022::state::Mint>(&extensions);
        let rent = Rent::get()?;
         let seeds = &[
        b"NFTData",
        ctx.accounts.payer.key().as_ref(),
        ctx.accounts.mint.key().as_ref(),
        &[ctx.bumps.mint],
        ];
       




        let account_create=system_instruction::create_account(
            ctx.accounts.mint.key(),
            ctx.accounts.payer.key(),
            rent.minimum_balance(mint_len),
            mint_len,
            Token2022::id()
        )
        invoke_signed(
            account_create,
            [
                ctx.accounts.mint.to_account_info(),
                ctx.accounts.payer.to_account_info()
            ]
            [seeds]
        )
        
        let metadata=metadata_pointer_ix::initialize(
          Token2022::id(),
          ctx.accounts.mint.key(),
          Some(ctx.accounts.user_account.key()),
          Some(ctx.accounts.metadata.key())
        ).
         invoke_signed(
            &[ctx.accounts.mint.to_account_info(),
            ctx.accounts.user_account.to_account_info(),
            ctx.accounts.metadata.to_account_info()
            ]
            &[seeds]
        );
         spl_token_2022::instruction::initialize_mint2(
            Token2022::id()
            ctx.accounts.mint.key(),
            ctx.accounts.user_account.key(),
            None,
            0
        ).invoke_signed([ctx.accounts.token_program.to_account_info()],[seeds]);
             spl_token_2022::instruction::mint_to(
             Token2022::id(),
             ctx.accounts.mint.key(),
             ctx.accounts.user_account.key(),
             ctx.accounts.user_account.key(),
             [],
              1,
        ).invoke_signed(&[ctx.accounts.mint.to_account_info(),ctx.accounts.user_account.to_account_info()],&[seeds]);
        let nft_data=&mut ctx.accounts.nft_data;
        nft_data.owner=ctx.accounts.user_account.key();
         Ok(());
    }
    pub fn initialize_delagate(ctx:Context<NFTDelegate>,duration_days: u64)-> Result<()>{
         let clock = Clock::get()?;
        let start_time = clock.unix_timestamp;
        let expiry_time = start_time + (duration_days as i64 * 86400);
      require!(ctx.accounts.payer.key()==ctx.accounts.nft_data.owner,ErrorCode::Unauthorized)
       let account_approve=token_2022::Approve{
        source:ctx.accounts.user_account.to_account_info(),
        delegate:ctx.accounts.delegate_account.to_account_info(),
        source:ctx.accounts.user_account.to_account_info()
       }
       let cpi_approve=CpiContext::new(ctx.accounts.token_program.to_account_info(),account_approve);
       token_2022::approve(account_approve,1)
       let nft_data=&mut ctx.accounts.nft_data;
       nft_data.delegate_account=ctx.accounts.delegate_account.key();
       nft_data.start_time=start_time;
       nft_data.expiry_time=expiry_time;
    }
    pub fn revoke_delagate(ctx:Context<NFTRevoke>)-> Result<()>{
        let clock = Clock::get()?;
        let start_time = clock.unix_timestamp;
        require!(ctx.accounts.payer.key()==ctx.accounts.nft_data.owner,ErrorCode::Unauthorized)
        let nft_data=&mut ctx.accounts.nft_data;
        if nft_data.expiry_time<=start_time{
          let account_revoke=token_2022::Revoke{
            source:ctx.accounts.user_account.to_account_info(),
            source:ctx.accounts.user_account.to_account_info()
          }
          let cpi_revoke=CpiContext::new(ctx.accounts.token_program.to_account_info(),account_revoke);
          token_2022::revoke(
            cpi_revoke
          )
        }
    }
      
  }
  #[derive(Accounts)]
  pub struct NFTInitialize{
    #[account(mut)]
    pub payer:Signer<'info>,
    #[account(mut)]
    pub mint:InterfaceAccount<'info,Mint>,
    
    #[account(
      init_if_needed,
      associated_token::mint=mint,
      associated_token::payer=payer,
      associated_token::token_program=token_program
    )]
    pub user_account:InterfaceAccount<'info,TokenAccount>,
    #[account(
      init,
      seeds=[b"NFTData",signer.key(),mint.key()],
      payer=payer,
      space=8+32+8+8
    )]
    pub nft_data:Account<'info,NFTData>,
    pub metadata:AccountInfo<'info>,
    pub system_program:Program<'info,System>,
    pub token_program:Program<'info,Token2022>,
    pub associated_token:Program<'info,AssociatedToken>,
    pub rent:Sysvar<'info>
  }
  #[derive(Accounts)]
  pub struct NFTDelegate{
    #[account(mut)]
    pub payer:Signer<'info>,
    #[account(mut)]
    pub mint:InterfaceAccount<'info,Mint>,
    #[account(mut)]
    pub user_account:InterfaceAccount<'info,TokenAccount>,
    #[account(
      init_if_needed,
      associated_token::mint=mint,
      associated_token::payer=payer,
      associated_token::token_program=token_program
    )]
    pub delegate_account:InterfaceAccount<'info,TokenAccount>,
    #[account(mut)]
    pub nft_data:Account<'info,NFTData>,
    pub system_program:Program<'info,System>,
    pub token_program:Program<'info,Token2022>,
  }
  
  #[derive(Accounts)]
  pub struct NFTRevoke{
    #[account(mut)]
    pub payer:Signer<'info>,
    #[account(mut)]
    pub mint:InterfaceAccount<'info,Mint>,
    #[account(
      mut
    )]
    pub user_account:InterfaceAccount<'info,TokenAccount>,
    #[account(
      init_if_needed,
      associated_token::mint=mint,
      associated_token::payer=payer,
      associated_token::token_program=token_program
    )]
    pub delegate_account:InterfaceAccount<'info,TokenAccount>,
    #[account(
     mut
    )]
    pub nft_data:Account<'info,NFTData>,
    pub system_program:Program<'info,System>,
    pub token_program:Program<'info,Token2022>,
  }
  
  #[account]
  pub struct NFTData{
   pub owner:Pubkey,
   pub delegate:Pubkey
   pub start_time:u64,
   pub expiry_time:u64
  }

  #[error_code]
pub enum ErrorCode {
    #[msg("You are not authorized to perform this action")]
    Unauthorized,
    #[msg("Delegate  has expired")]
    DelegateExpired,
}
