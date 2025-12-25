use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{transfer_checked,Mint, TokenAccount, TokenInterface,TransferChecked},
};
anchor_lang::solana_program::system_instruction;
declare_id!("BuPnkiVCYGdbpiFH3aE9H5BMTvD3qFGGziwvssBP8krE");

#[program]
pub mod my_project {
    use super::*;
    pub fn initialize_orderbook(
        ctx: Context<OrderBookInitialize>,
        duration_days: u64,
        amount: u64,
    ) -> Result<()> {
        let orderbook_account = &mut ctx.accounts.orderbook;
        orderbook_account.bid = Vec::new();
        orderbook_account.ask = Vec::new();
        Ok(())
    }
     pub fn add_transaction(
        ctx: Context<AddTransaction>,
        duration_days: u64,
        amount_a: u64,
        amount_b: u64,
    ) -> Result<()> {
        let orderbook_account = &mut ctx.accounts.orderbook;
        let transcation= TranscationRecord{
            from:ctx.accounts.payer.key(),
            token_a_amount:amount_a,
            token_b_amount:amount_b,
            timestamp:Clock::get()?.unix_timestamp,
            slipage:0,
            is_buy:true,
        };
        orderbook_account.bid.push(transcation);
        let account_transfer=TransferChecked{
            from:ctx.accounts.token_a_account.to_account_info(),
            to:ctx.accounts.token_a.to_account_info(),
            authority:ctx.accounts.payer.to_account_info(),
            token_program:ctx.accounts.token_program.to_account_info(),
        };
        let cpi_program=ctx.accounts.token_program.to_account_info();
        let cpi_ctx=CpiContext::new(ctx.accounts.token_program.to_account_info(),account_transfer);
        transfer_checked(cpi_ctx,amount_a,ctx.accounts.token_a.decimals)?;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct OrderBookInitialize<'info>{
    #[account(mut)]
    pub payer: Signer<'info>,
    pub token_a:InterfaceAccount<'info,Mint>,
    pub token_b:InterfaceAccount<'info,Mint>,
    #[account(
        init,
        payer = payer,
        space = 8 + std::mem::size_of::<OrderBook>(),
        seeds = [b"orderbook",token_a.key(),token_b.key()],
        bump,
    )]
    pub orderbook: Account<'info, OrderBook>,
    pub token_program: Program<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}
#[derive(Accounts)]
pub struct AddTransaction<'info>{
    #[account(mut)]
    pub payer: Signer<'info>,
    pub token_a:InterfaceAccount<'info,Mint>,
    pub token_b:InterfaceAccount<'info,Mint>,
    #[account(
        mut,
        seeds = [b"orderbook",token_a.key(),token_b.key()],
        bump,
    )]
    pub orderbook: Account<'info, OrderBook>,
    #[account(
        init,
        payer=payer,
        space=8+32+32+32+1,
        seeds=[b"vault",payer.key(),token_a.key(),token_b.key()],
        bump,
    )]
    pub vault: Account<'info, vault>,
    #[account(
        init,
        payer=payer,
        associated_token::mint=token_a,
        associated_token::authority=vault,
    )]
    pub token_a_account: InterfaceAccount<'info,TokenAccount>,
    pub token_program: Program<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
    pub associated_program: Program<'info, AssociatedToken>,
}
#[account]
pub struct OrderBook{
    pub bid:TranscationRecord[],
    pub ask:TranscationRecord[],
}
#[account]
pub struct Vault {
    pub owner:Pubkey,
    pub token_a:Pubkey,
    pub token_b:Pubkey,
    pub bump:u8,
}
#[account]
pub struct TranscationRecord{
    pub from:Pubkey,
    pub token_a_amount:u64,
    pub token_b_amount:u64,
    pub timestamp:i64,
    pub slipage:u64,
    pub is_buy:bool
}


