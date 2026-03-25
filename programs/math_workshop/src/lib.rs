pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("546mDLs7epLdiRVjffQyg2LF7rnr8ARmUvYQ5646As9X");

#[program]
pub mod math_workshop {
    use super::*;

    pub fn initialize_vault(
        context: Context<InitializeVaultAccountConstraints>,
        initial_deposit: u64,
    ) -> Result<()> {
        instructions::initialize_vault::handler(context, initial_deposit)
    }

    pub fn multiply_reward(
        context: Context<MultiplyRewardAccountConstraints>,
        amount: u64,
    ) -> Result<()> {
        instructions::multiply_reward::handler(context, amount)
    }

    pub fn square_reward(
        context: Context<SquareRewardAccountConstraints>,
        amount: u64,
    ) -> Result<()> {
        instructions::square_reward::handler(context, amount)
    }

    pub fn add_bonus(
        context: Context<AddBonusAccountConstraints>,
        amount: u64,
        bonus: u64,
    ) -> Result<()> {
        instructions::add_bonus::handler(context, amount, bonus)
    }
}
