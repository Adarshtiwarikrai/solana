
use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{transfer_checked,Mint, TokenAccount, TokenInterface,TransferChecked},
    
};

use anchor_spl::token_2022::{
    self,
    InitializeMint2,
    InitializePermanentDelegate,
    initialize_transfer_fee_config, InitializeTransferFeeConfig, 
    InitializeMetadataPointer, initialize_metadata_pointer,
    InitializeMetadata, initialize_metadata,
    
};
declare_id!("BuPnkiVCYGdbpiFH3aE9H5BMTvD3qFGGziwvssBP8krE");

////////normal transfer of token from one place to another 
let accounts=TransferChecked{
    //token account of owner 
    from:ctx.accounts.owner_account_a,
    //token account of taker 
    to:ctx.accounts.taker_account_a,
    mint:ctx.accounts.token_mint_a,
    //authority means the owner of token account 
    authority:ctx.accounts.signer
}
let cpi_context=CpiContext::new(accounts,ctx.accounts.token_program);
transfer_checked(cpi_context,amount,ctx.accounts.token_mint_a.decimals())

////////delegates

//simple new token created 
let mint =InitializeMint2{
    mint:ctx.accounts.mint.to_account_info()
}

let cpi_context_2=CpiContext::new(mint,ctx.accounts.token_program);
initialize_mint2(cpi_context_2,18,ctx.accounts.signer,ctx.accounts.signer)

//2 add this for delegating 

let account3=InitializePermanentDelegate{
    mint:ctx.accounts.mint,
    payer:ctx.accounts.signer
}
let cpi_context_3=CpiContext::new(ctx.accounts.token_program,account3);
initialize_permanent_delegate(cpi_context_3,ctx.accounts.delegate);

////////////transfer fee
let account4=InitializeTransferFeeConfig{
  mint:ctx.accounts.token_mint_a.to_account_info();
  transfer_fee_config_authority:ctx.accounts.signer.to_account_info(),
  withdraw_withheld_authority:ctx.accounts.signer.to_account_info()
}
let cpi_context_4=CpiContext::new(ctx.accounts.token_program.to_account_info(),account4);
initialize_transfer_fee_config(cpi_context_4,100,1000)

//////////////metadata

let mint_2 =InitializeMint2{
    mint:ctx.accounts.mint.to_account_info()
}

let cpi_context_5=CpiContext::new(mint_2,ctx.accounts.token_program);
initialize_mint2(cpi_context_2,18,ctx.accounts.signer,ctx.accounts.signer)

let metadatapointer=InitializeMetadataPointer{
    mint:ctx.accounts.mint.clone(),
    meta_data_authority:ctx.accounts.signer.to_account_info();
}
let cpi_context_6=CpiContext::new(ctx.accounts.token_program,metadatapointer);
initialize_metadata_pointer(cpi_context_6,ctx.accounts.signer.key());

let metadata=InitializeMetadata{
    metadata:ctx.accounts.mint.clone(),
    mint:ctx.accounts.mint.clone(),
    metadata_authority:ctx.accounts.signer(),
    update_authority:ctx.accounts.signer(),
}
let cpi_context_7=CpiContext::new(ctx.accounts.token_program.to_account_info(),metadata);
initialize_metadata(cpi_context_7,"mytoken","MT","https://monday");