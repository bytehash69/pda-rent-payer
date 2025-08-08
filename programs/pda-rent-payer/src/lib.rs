use anchor_lang::prelude::*;

pub mod instructions;
pub use instructions::*;

declare_id!("h578gSh77zZCrqbPTTN8eGB8zZFHQa3mARVS3JfHHAj");

#[program]
pub mod pda_rent_payer {
    use super::*;

    pub fn init_rent_vault(ctx: Context<InitRentPayer>, fund_lamports: u64) -> Result<()> {
        InitRentPayer::init_rent_vault(ctx, fund_lamports)?;
        Ok(())
    }

    pub fn create_new_account(ctx: Context<CreateNewAccount>) -> Result<()> {
        CreateNewAccount::create_new_account(ctx)?;
        Ok(())
    }
}
