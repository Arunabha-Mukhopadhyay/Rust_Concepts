use anchor_lang::prelude::*;
use anchor_lang::system_program;

declare_id!("31bqziK7MAWckMkNpPDMKmGToHghhXaPMRna3FjVjBVF");

#[program]
pub mod cpi_pda_anchor {
    use super::*;

    pub fn create_pda_account(ctx: Context<CreatePdaAccount>, amount: u64) -> Result<()> {
        let seeds: &[&[u8]] = &[
            b"user",
            ctx.accounts.user_account.key().as_ref(),
            &[ctx.bumps.pda_account],
        ];

        let transfer_accounts = system_program::Transfer {
            from: ctx.accounts.pda_account.to_account_info(),
            to: ctx.accounts.user_account.to_account_info(),
        };
        let cpi_context = CpiContext::new_with_signer(
            ctx.accounts.system_program.to_account_info(),
            transfer_accounts,
            &[seeds],
        );

        system_program::transfer(cpi_context, amount)?;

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
    pub pda_account: Account<'info, StakeAccount>,

    pub system_program: Program<'info, System>,
}

#[account]
pub struct StakeAccount {}
