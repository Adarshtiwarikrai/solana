use anchor_lang::prelude::*;
use anchor_lang::solana_program::{program::invoke, system_instruction};
use anchor_lang::system_program::{Transfer,transfer,create_account,CreateAccount}

use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{
    token_metadata_initialize,Token2022,TokenMetadataInitialize,
    non_transferable_mint_initialize, NonTransferableMintInitialize,transfer_checked, 
    Mint, TokenAccount, TokenInterface, TransferChecked, 
    default_account_state_initialize, default_account_state_update,DefaultAccountStateInitialize, 
    DefaultAccountStateUpdate,non_transferable_mint_initialize, NonTransferableMintInitialize,
    memo_transfer_disable, memo_transfer_initialize, MemoTransfer,initialize_account3,InitializeAccount3
    transfer_fee_initialize,TransferFeeInitialize,
     transfer_checked_with_fee, TransferCheckedWithFee,
     withdraw_withheld_tokens_from_mint,WithdrawWithheldTokensFromMint
  },

    token_2022::{
      initialize_mint2,
      spl_token_2022::{
      extension::ExtensionType,pod::PodMint,state::AccountState,InitializeMint2
      }
    }
};

declare_id!("BuPnkiVCYGdbpiFH3aE9H5BMTvD3qFGGziwvssBP8krE");

#[program]
pub mod my_project {
    use super::*;
    //seeds order matter
    //we can not pass multiple  payer at once s
    pub fn initialize_bank(ctx: Context<Mint_Account>,name:String,url:String,symbol:String,decimals:u8,supply:u64,plan:String,days:u64) -> Result<()> {
      let mint_space=ExtensionType::try_calculate_account_len::<PodMint>(&[ExtensionType::DefaultAccountState])?;
      let rent=Rent::get();
      let lamports=rent.minimum_balance(mint_space as usize);
      let accounts=CreateAccount{
        from:ctx.accounts.payer.to_account_info()
        to:ctx.accounts.mint_account.to_account_info()
      }
      let cpi_account=CpiContext::new(ctx.accounts.system_program.to_account_info(),accounts);
      create_account(cpi_account,lamports,mint_space,ctx.accounts.token_program.key());


      

      

    let accounts_memo=InitializeAccount3{
      account:ctx.accounts.token_account.to_account_info()
      mint:ctx.accounts.mint_account.to_account_info(),
      authority:ctx.accounts.signer.to_account_info()
    }

    let cpi_memo=CpiContext::new(ctx.accounts.token_program.to_account_info(),accounts_memo);
    initialize_account3(cpi_memo)

    let accounts_memo_transfer=MemoTransfer{
      token_program_id:ctx.accounts.token_program.key()
      account:ctx.accounts.token_account.to_account_info()
      owner:ctx.accounts.signer.to_account_info()
    }
    let cpi_memo_transfer=CpiContext::new(ctx.accounts.token_program.to_account_info(),accounts_memo_transfer)
    memo_transfer_initialize(cpi_memo_transfer)

















      let accounts2=DefaultAccountStateInitialize{
        token_program_id:ctx.accounts.token_program.to_account_info()
        mint:ctx.accounts.mint_account.to_account_info()
      }
      let cpi_account_2=CpiContext::new(ctx.accounts.token_program.to_account_info(),accounts2)
      default_account_state_initialize(cpi_account_2,AccountState::Frozen)


                      













    let accounts_transfer_fee=TransferFeeInitialize{
      token_program_id:ctx.accounts.token_program.key()
      mint:ctx.accounts.mint_account.to_account_info()
    }
    let cpi_transfer_fee=CpiContext::new(ctx.accounts.token_program.to_account_info(),accounts_transfer_fee);
    transfer_fee_initialize(cpi_transfer_fee,Some(ctx.accounts.payer.key()),Some(ctx.accounts.payer.key()),1,2);






    let accounts_transfer_fee_checked=TransferCheckedWithFee{
      token_program_id:ctx.accounts.token_program.key()
      source:ctx.accounts.sender_account.to_account_info()
      mint:ctx.accounts.mint.to_account_info()
      destination:ctx.accounts.payer.to_account_info()
      authority:ctx.accounts.payer.to_account_info()
    }
    let cpi_transfer_fee_checked=CpiContext::new(ctx.accounts.token_program.to_account_info(),accounts_transfer)
    transfer_checked_with_fee(cpi_transfer_fee_checked,100,decimals,1)


    






    let accounts_withdraw=WithdrawWithheldTokensFromMint{
      token_program_id:ctx.accounts.token_program.key()
      mint:ctx.accounts.mint_account.to_account_info()
      destination:ctx.accounts.token_account.to_account_info()
      authority:ctx.accounts.signer.to_account_info()
    }
    let cpi_withdraw=CpiContext::new(ctx.accounts.token_program.to_account_info(),accounts_withdraw)
    withdraw_withheld_tokens_from_mint(cpi_withdraw)







      let accounts_notransfer=NonTransferableMintInitialize{
        token_program_id:ctx.accounts.token_program.key()
        mint:ctx.accounts.mint_account.to_account_info()
      }
      let cpi_notransfer=CpiContext::new(ctx.accounts.token_program.to_account_info(),accounts_notransfer);
      non_transferable_mint_initialize(cpi_notransfer)

      



















      let accounts3=InitializeMint2{
        mint:ctx.accounts.mint_account.to_account_info()
      }
      let cpi_account_3=CpiContext::new(ctx.accounts.token_program.to_account_info(),accounts3);
      initialize_mint2(cpi_account_3,ctx.accounts.vault.key(),Some(ctx.accounts.vault.key()));
       




















      let accounts4=DefaultAccountStateUpdate{
        token_program_id:ctx.accounts.token_program.key(),
        mint:ctx.accounts.mint_account.to_account_info()
        freeze_authority:ctx.accounts.signer.to_account_info()
      }
      let cpi_context_4=CpiContext::new(ctx.accounts.token_program.to_account_info(),accounts4);
      default_account_state_update(cpi_context_4,AccountState::Initialized)

    }
    
  }

  












  use anchor_lang::prelude::*;
use anchor_lang::solana_program::{program::invoke, system_instruction};
use anchor_lang::system_program::{Transfer,transfer,create_account,CreateAccount}

use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{
    token_metadata_initialize,Token2022,TokenMetadataInitialize,
    non_transferable_mint_initialize, NonTransferableMintInitialize,transfer_checked, 
    Mint, TokenAccount, TokenInterface, TransferChecked, 
    default_account_state_initialize, default_account_state_update,DefaultAccountStateInitialize, 
    DefaultAccountStateUpdate,non_transferable_mint_initialize, NonTransferableMintInitialize,
    memo_transfer_disable, memo_transfer_initialize, MemoTransfer,initialize_account3,InitializeAccount3
    transfer_fee_initialize,TransferFeeInitialize,
     transfer_checked_with_fee, TransferCheckedWithFee,
     withdraw_withheld_tokens_from_mint,WithdrawWithheldTokensFromMint
  },

    token_2022::{
      initialize_mint2,
      spl_token_2022::{
      extension::ExtensionType,pod::PodMint,state::AccountState,InitializeMint2
      }
    }
};

declare_id!("BuPnkiVCYGdbpiFH3aE9H5BMTvD3qFGGziwvssBP8krE");

#[program]
pub mod my_project {
    use super::*;
    //seeds order matter
    //we can not pass multiple  payer at once s
    pub fn initialize_bank(ctx: Context<Mint_Account>,name:String,url:String,symbol:String,decimals:u8,supply:u64,plan:String,days:u64) -> Result<()> {
      let mint_space=ExtensionType::try_calculate_account_len::<PodMint>(&[ExtensionType::DefaultAccountState])?;
      let rent=Rent::get();
      let lamports=rent.minimum_balance(mint_space as usize);
      let accounts=CreateAccount{
        from:ctx.accounts.payer.to_account_info()
        to:ctx.accounts.mint_account.to_account_info()
      }
      let cpi=CpiContext::new(ctx.accounts.token_program.to_account_info(),accounts)
      create_account(cpi,lamports,space)




      let accounts_assign=system_program::Assign{
        account_to_assign:ctx.accounts.mint.to_account_info()
      }
      let cpi_assign=CpiContext::new(ctx.accounts.token_program.to_account_info(),accounts_assign)
      system_program::assign(cpi_assign,ctx.accounts.token_program.key())

      let init_metadata_pointer=match
      spl_token_2022::extension::metadata_pointer::instruction::initialize(
        &Token2022::id(),
        ctx.accounts.mint.key(),
        Some(ctx.accounts.nft_a.key()),
        Some(ctx.accounts.nft.key())
      )
      {
        Ok(v)=>v
         Err(_) => {
            return err!(ProgramErrorCode::CantInitializeMetadataPointer);
        }
      }
      invoke(init_metadata_pointer,[ctx.accounts.mint.to_account_info(),ctx.accounts.nft_a.to_account_info()])
      let initialize_mint=InitializeMint2{
        mint:ctx.accounts.mint.to_account_info()
      }
      let cpi_initialize=CpiContext::new(ctx.accounts.token_program.to_account_info(),initialize_mint)
      initialize_mint2(cpi_initialize,0,ctx.accounts.nft_a.to_account_info(),None)
      let seeds = b"nft_authority";
    let bump = ctx.bumps.nft_authority;
    let signer: &[&[&[u8]]] = &[&[seeds, &[bump]]];

      let init_token_metadata=spl_token_metadata_interface::instruction::initialize(
        spl_token_2022::id()
        ctx.accounts.mint.to_account_info(),
        ctx.accounts.nft_a.to_account_info(),
        Some(ctx.accounts.mint.to_account_info()),
        Some(ctx.accounts.nft_a.to_account_info()),
        "Beaver".to_string(),
        "BVA".to_string(),
        "https://arweave.net/MHK3Iopy0GgvDoM7LkkiAdg7pQqExuuWvedApCnzfj0".to_string()
      )
      invoke_signed(
        init_token_metadata,
        [ctx.accounts.mint.to_account_info(),ctx.accounts.nft_a.to_account_info()]
        signer
      )
      let field=spl_token_metadata_interface::instruction::update_field(
          spl_token_2022::id(),
          ctx.accounts.mint.key(),
          ctx.accounts.nft_a.key(),
          spl_token_metadata_interface::state::Field::Key("level".to_string()),
          "1".to_string()
      )

      let cpi_field=CpiContext::new(field,[ctx.accounts.mint.to_account_info(),ctx.accounts.nft_a.to_account_info()],signer)
      let associated=associated_token::Create{
           payer:ctx.accounts.signer.to_account_info(),
           associated_token:ctx.accounts.associated_token.to_account_info(),
           authority:ctx.accounts.signer.to_account_info(),
           mint:ctx.accounts.mint.to_account_info(),
           token_program:ctx.accounts.token_program.to_account_info(),
           system_program:ctx.accounts.system_program.to_account_info()
      } 
      let cpi_associated=CpiContext::new(associated,ctx.accounts.token_program.to_account_info())
      associated::create(cpi_associated)
      let mint_account=token_2022::MintTo{
        mint:ctx.accounts.mint.to_account_info()
        to:ctx.accounts.token_account.to_account_info()
        authority:ctx.accounts.nft_a.to_account_info()
      }
      let cpi_mint=CpiContext::new_with_signer(mint_account,ctx.accounts.token_program.to_account_info(),signers)
      token_2022::mint_to(cpi_mint,ctx.1)
    }
    
  }

  












  