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
    pub token_program: Program<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}
#[account]
pub struct OrderBook{
    pub bid:TranscationRecord[],
    pub ask:TranscationRecord[],
}
#[account]
pub struct 
#[account]
pub struct TranscationRecord{
    pub from:Pubkey,
    pub token_a_amount:u64,
    pub token_b_amount:u64,
    pub timestamp:i64,
    pub slipage:u64,
    pub is_buy:bool
}


