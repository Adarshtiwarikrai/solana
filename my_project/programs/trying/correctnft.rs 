use anchor_lang::prelude::*;
use anchor_lang::solana_program::{program::invoke, system_instruction};
use anchor_lang::solana_program::sysvar::rent::Rent;
use anchor_lang::solana_program::pubkey::Pubkey;

use spl_token_2022::instruction as token2022_instruction;
use spl_token_metadata_interface::{
    instruction as token_metadata_instruction,
    state::{Authority, TokenMetadata},
};

declare_id!("BuPnkiVCYGdbpiFH3aE9H5BMTvD3qFGGziwvssBP8krE");

#[program]
pub mod my_project {
    use super::*;

    /// Initialize a Token-2022 mint, initialize metadata pointer, create metadata and mint an initial token.
    /// NOTE: This function assumes CPI signatures similar to those used below. If your local crates differ,
    /// adjust the CPI call arg order / types accordingly.
    pub fn initialize_bank(
        ctx: Context<MintAccount>,
        name: String,
        uri: String,
        symbol: String,
        decimals: u8,
        initial_supply: u64,
    ) -> Result<()> {
        // 1) create the mint account (allocate space and fund with rent)
        let mint_space: u64 = 165 + 1024; // adjust if needed
        let rent = Rent::get()?;
        let lamports = rent.minimum_balance(mint_space as usize);

        // create_account CPI: payer = signer, new account = mint, owner = spl_token_2022 program
        invoke(
            &system_instruction::create_account(
                &ctx.accounts.signer.key(), // payer
                &ctx.accounts.mint.key(),   // new account
                lamports,
                mint_space,
                &spl_token_2022::id(),
            ),
            &[
                ctx.accounts.signer.to_account_info(),
                ctx.accounts.mint.to_account_info(),
                ctx.accounts.system_program.to_account_info(),
            ],
        )?;

        // 2) initialize metadata pointer on Token-2022 (optional, token-2022 helper)
        // Typical signature: initialize_metadata_pointer(program_id, mint, Option<update_authority_pubkey>, Option<meta_pointer_pubkey>)
        // We pass Some(update_authority) and Some(mint) as metadata storage pointer (on-chain metadata stored under mint).
        invoke(
            &token2022_instruction::initialize_metadata_pointer(
                &spl_token_2022::id(),
                &ctx.accounts.mint.key(),
                Some(ctx.accounts.update_authority.key()),
                Some(ctx.accounts.mint.key()),
            ),
            &[
                ctx.accounts.mint.to_account_info(),
                ctx.accounts.update_authority.to_account_info(),
                ctx.accounts.token_program.to_account_info(),
            ],
        )?;

        // 3) initialize the mint (initialize_mint2)
        // Typical signature: initialize_mint2(program_id, mint, mint_authority, Option<freeze_authority>, decimals)
        invoke(
            &token2022_instruction::initialize_mint2(
                &spl_token_2022::id(),
                &ctx.accounts.mint.key(),
                &ctx.accounts.mint_authority.key(),
                Some(ctx.accounts.freeze_authority.key()),
                decimals,
            ),
            &[
                ctx.accounts.mint.to_account_info(),
                ctx.accounts.mint_authority.to_account_info(),
                ctx.accounts.freeze_authority.to_account_info(),
                ctx.accounts.token_program.to_account_info(),
                ctx.accounts.rent.to_account_info(),
            ],
        )?;

        // 4) initialize on-chain metadata for this mint
        // Many metadata programs accept (program_id, mint, update_authority, mint_authority, name, symbol, uri, additional_metadata_vec)
        // Adapt if your token-metadata CPI has a different signature.
        let metadata_struct = TokenMetadata {
            name: name.clone(),
            symbol: symbol.clone(),
            uri: uri.clone(),
            update_authority: Authority::Address(ctx.accounts.update_authority.key()),
            metadata: vec![], // you can include key/value pairs here if the interface allows
        };

        // NOTE: token_metadata_instruction::initialize signature varies between implementations.
        // The call below matches the form you attempted earlier. If compile fails, check your crate's exact signature.
        invoke(
            &token_metadata_instruction::initialize(
                &spl_token_2022::id(),
                &ctx.accounts.mint.key(),
                &ctx.accounts.update_authority.key(),
                &ctx.accounts.mint.key(),         // metadata pointer account (if required)
                &ctx.accounts.mint_authority.key(), // mint authority (if required)
                name,
                symbol,
                uri,
                vec![], // additional metadata (if signature expects this)
            ),
            &[
                ctx.accounts.mint.to_account_info(),
                ctx.accounts.update_authority.to_account_info(),
                ctx.accounts.mint_authority.to_account_info(),
                ctx.accounts.signer.to_account_info(),       // payer for metadata rent (if needed)
                ctx.accounts.system_program.to_account_info(),
                ctx.accounts.token_program.to_account_info(),
            ],
        )?;

        // 5) Mint initial supply (or 1 token) into token_account_a associated token account
        // Typical signature: mint_to(program_id, mint, dest_token_account, mint_authority_pubkey, signer_seeds?, amount)
        invoke(
            &token2022_instruction::mint_to(
                &spl_token_2022::id(),
                &ctx.accounts.mint.key(),
                &ctx.accounts.token_account_a.key(),
                &ctx.accounts.mint_authority.key(),
                &[],
                initial_supply,
            ),
            &[
                ctx.accounts.mint.to_account_info(),
                ctx.accounts.token_account_a.to_account_info(),
                ctx.accounts.mint_authority.to_account_info(),
                ctx.accounts.token_program.to_account_info(),
            ],
        )?;

        Ok(())
    }
}

/// Accounts for initialize_bank
#[derive(Accounts)]
pub struct MintAccount<'info> {
    /// Mint account (created and owned by spl_token_2022)
    #[account(mut)]
    pub mint: UncheckedAccount<'info>,

    /// Payer who funds the account creation and transaction fees
    #[account(mut)]
    pub signer: Signer<'info>,

    /// Update authority for metadata (must be signer when CPI requires signature)
    pub update_authority: Signer<'info>,

    /// Mint authority (signer)
    pub mint_authority: Signer<'info>,

    /// Freeze authority (signer)
    pub freeze_authority: Signer<'info>,

    /// Destination token account (an associated token account for the recipient)
    /// Use InterfaceAccount<TokenAccount> or UncheckedAccount depending on your Anchor version.
    pub token_account_a: UncheckedAccount<'info>,

    /// Token program (Token-2022 program). We declare it as an UncheckedAccount,
    /// because Anchor does not (by default) include a `Program<'info, Token2022>` type.
    /// We'll pass its `to_account_info()` to CPIs.
    pub token_program: UncheckedAccount<'info>,

    /// System program
    pub system_program: Program<'in fo, System>,

    /// Rent sysvar
    pub rent: Sysvar<'info, Rent>,
}
