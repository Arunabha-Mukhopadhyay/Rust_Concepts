use anchor_lang::prelude::*;
use anchor_lang::system_program;

declare_id!("31bqziK7MAWckMkNpPDMKmGToHghhXaPMRna3FjVjBVF");

#[program]
pub mod cpi_pda_anchor {
    use super::*;

    pub fn create_pda_account(ctx: Context<CreatePdaAccount>) -> Result<()> {
        msg!("PDA account created successfully");
        Ok(())
    }

}

#[derive(Accounts)]
pub struct CreatePdaAccount<'info> {
    #[account(mut)]
    pub user_account: Signer<'info>,

    #[account(
        init,
        seeds = [b"user", user_account.key().as_ref()],
        bump,
        payer = user_account,
        space = 8
    )]
    pub pda_account: AccountInfo<'info, StakeAccount>,

    pub system_program: Program<'info, System>,
}
