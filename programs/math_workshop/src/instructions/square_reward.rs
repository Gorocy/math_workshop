use anchor_lang::prelude::*;
use anchor_lang::system_program;

use crate::state::VaultState;

#[derive(Accounts)]
pub struct SquareRewardAccountConstraints<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,
        seeds = [b"vault_state"],
        bump = vault_state.bump,
    )]
    pub vault_state: Account<'info, VaultState>,

    pub system_program: Program<'info, System>,
}

pub fn handler(context: Context<SquareRewardAccountConstraints>, amount: u64) -> Result<()> {
    system_program::transfer(
        CpiContext::new(
            context.accounts.system_program.to_account_info(),
            system_program::Transfer {
                from: context.accounts.user.to_account_info(),
                to: context.accounts.vault_state.to_account_info(),
            },
        ),
        amount,
    )?;

    // BUG: unchecked multiplication can overflow for large amounts
    let reward = amount * amount;

    **context.accounts.vault_state.to_account_info().try_borrow_mut_lamports()? -= reward;
    **context.accounts.user.to_account_info().try_borrow_mut_lamports()? += reward;

    Ok(())
}
