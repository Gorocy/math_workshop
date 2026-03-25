use anchor_lang::prelude::*;
use anchor_lang::system_program;

use crate::state::VaultState;

#[derive(Accounts)]
pub struct InitializeVaultAccountConstraints<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        init,
        payer = authority,
        space = VaultState::DISCRIMINATOR.len() + VaultState::INIT_SPACE,
        seeds = [b"vault_state"],
        bump,
    )]
    pub vault_state: Account<'info, VaultState>,

    pub system_program: Program<'info, System>,
}

pub fn handler(context: Context<InitializeVaultAccountConstraints>, initial_deposit: u64) -> Result<()> {
    context.accounts.vault_state.authority = context.accounts.authority.key();
    context.accounts.vault_state.bump = context.bumps.vault_state;

    system_program::transfer(
        CpiContext::new(
            context.accounts.system_program.to_account_info(),
            system_program::Transfer {
                from: context.accounts.authority.to_account_info(),
                to: context.accounts.vault_state.to_account_info(),
            },
        ),
        initial_deposit,
    )?;

    Ok(())
}
