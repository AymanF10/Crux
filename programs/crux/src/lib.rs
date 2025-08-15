use anchor_lang::prelude::*;


pub mod instructions;
pub mod state;
pub mod event;

pub use instructions::*;
pub use state::*;
pub use event::*;

declare_id!("9VgioYxp1dHXtWyN8Z2YguofgwYAyvkJCuqTv4891okb");

#[program]
pub mod crux {
    use super::*;

    pub fn make(ctx: Context<Make>, seed: u64, deposit_amount: u64, receive_amount: u64) -> Result <()> {
        ctx.accounts.deposit(deposit_amount)?;
        ctx.accounts.init_escrow(seed, receive_amount, &ctx.bumps)?;

        emit!(MakeEvent {
            maker: ctx.accounts.maker.key(),
            mint_a: ctx.accounts.mint_a.key(),
            mint_b: ctx.accounts.mint_b.key(),
            deposit_amount,
            receive_amount,
        });
        Ok(())
    }

    pub fn refund(ctx: Context<Refund>) -> Result <()> {
        ctx.accounts.refund_and_close_vault()?;
        emit!(RefundEvent {
            maker: ctx.accounts.maker.key(),
            mint_a: ctx.accounts.mint_a.key(),
        });
        Ok(())
    }

    pub fn take(ctx: Context<Take>) -> Result<()> {
        ctx.accounts.transfer_to_maker()?;
        ctx.accounts.withdraw_and_close_vault()?;

        emit!(TakeEvent {
            maker: ctx.accounts.maker.key(),
            taker: ctx.accounts.taker.key(),
            mint_a: ctx.accounts.mint_a.key(),
            mint_b: ctx.accounts.mint_b.key(),
            receive_amount: ctx.accounts.escrow.receive_amount,
        });
        Ok(())
    }
}
   
