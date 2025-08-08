use anchor_lang::{
    prelude::*,
    system_program::{transfer, Transfer},
};

#[derive(Accounts)]
pub struct InitRentPayer<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(
        mut,
        seeds = [
            b"rent_vault"
        ],
        bump
    )]
    pub rent_vault: SystemAccount<'info>,

    pub system_program: Program<'info, System>,
}

impl<'info> InitRentPayer<'info> {
    pub fn init_rent_vault(ctx: Context<InitRentPayer>, fund_lamports: u64) -> Result<()> {
        let cpi_ctx = CpiContext::new(
            ctx.accounts.system_program.to_account_info(),
            Transfer {
                from: ctx.accounts.payer.to_account_info(),
                to: ctx.accounts.rent_vault.to_account_info(),
            },
        );

        transfer(cpi_ctx, fund_lamports)?;
        Ok(())
    }
}
