use anchor_lang::prelude::*;

use anchor_spl :: {
    associated_token::AssociatedToken,
    token_interface::{transfer_checked, Mint, TokenAccount, TokenInterface, TransferChecked}
};


use crate::state::Crux;

#[derive(Accounts)]
#[instruction(seed: u64)]
pub struct Make <'info> {
    #[account(mut)]
    pub maker: Signer<'info>,

    #[account(
        mint::token_program = token_program // checking if both mint is of same token program
    )]
    pub mint_a: InterfaceAccount<'info, Mint>,

    #[account(
        mint::token_program = token_program
    )]
    pub mint_b: InterfaceAccount<'info, Mint>,

    #[account(
        mut,
        associated_token::mint = mint_a,
        associated_token::authority = maker,
        associated_token::token_program = token_program,
    )]
    pub maker_ata_a: InterfaceAccount<'info, TokenAccount>,

    #[account(
        init,
        payer = maker,
        seeds = [b"crux", maker.key().as_ref(), seed.to_le_bytes().as_ref()],
        bump,
        space = 8 + Crux::INIT_SPACE
    )]
    pub crux: Account<'info, Crux>,

    #[account(
        init,
        payer = maker,
        associated_token::mint = mint_a,
        associated_token::authority = crux,
        associated_token::token_program = token_program
    )]
    pub vault: InterfaceAccount<'info, TokenAccount>,

    pub associated_token_program: Program<'info, AssociatedToken>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>
}

impl<'info> Make<'info> {
    pub fn init_crux(&mut self, seed: u64, receive_amt: u64, bumps: &MakeBumps) -> Result<()> {
        self.crux.set_inner(Crux { 
            seed,
            maker: self.maker.key(),
            mint_a: self.mint_a.key(),
            mint_b: self.mint_b.key(),
            receive_amount: receive_amt,
            bump: bumps.crux,
        });
        Ok(())
    }

    pub fn deposit(&mut self, deposit_amt: u64) -> Result<()> {
        let cpi_program = self.token_program.to_account_info();
        let transfer_account = TransferChecked {
            from: self.maker_ata_a.to_account_info(),
            mint: self.mint_a.to_account_info(),
            to: self.vault.to_account_info(),
            authority: self.maker.to_account_info()
        };
        let cpi_ctx = CpiContext::new(cpi_program,transfer_account);
        transfer_checked(cpi_ctx,deposit_amt,self.mint_a.decimals)
    }
}
