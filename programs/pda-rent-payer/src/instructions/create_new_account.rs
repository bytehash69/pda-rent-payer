use anchor_lang::{
    prelude::*,
    system_program::{create_account, CreateAccount},
};

#[derive(Accounts)]
pub struct CreateNewAccount<'info> {
    #[account(mut)]
    pub new_account: Signer<'info>,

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

impl<'info> CreateNewAccount<'info> {
    pub fn create_new_account(ctx: Context<CreateNewAccount>) -> Result<()> {
        let signer_seeds: &[&[&[u8]]] = &[&[b"rent_vault", &[ctx.bumps.rent_vault]]];
        let lamports = (Rent::get()?).minimum_balance(0);

        create_account(
            CpiContext::new(
                ctx.accounts.system_program.to_account_info(),
                CreateAccount {
                    from: ctx.accounts.rent_vault.to_account_info(),
                    to: ctx.accounts.new_account.to_account_info(),
                },
            )
            .with_signer(signer_seeds),
            lamports,
            0,
            &ctx.accounts.system_program.key(),
        )?;
        Ok(())
    }
}
