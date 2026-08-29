use anchor_lang::prelude::*;

declare_id!("4n19pBptuZwSnbcUscDQRihPWuW6XE4bqTSAgdaY1X93");

#[program]
pub mod calculator_basic {
    use super::*;

    pub fn init(ctx: Context<Initialize>, init_num:u32) -> Result<()> {
        ctx.accounts.account.num = init_num;

        Ok(())
    }

    pub fn double(ctx: Context<double>) -> Result<()> {
        ctx.accounts.account.num = ctx.accounts.account.num * 2;
        Ok(())
    }

    pub fn add(ctx: Context<add>, amount:u32) -> Result<()> {
        ctx.accounts.account.num = ctx.accounts.account.num + amount;
        Ok(())
    }

    pub fn subtract( ctx: Context<subtract>, amount:u32) -> Result<()> {
        ctx.accounts.account.num = ctx.accounts.account.num - amount;
        Ok(())
    }

    pub fn half(ctx: Context<half>) -> Result<()> {
        ctx.accounts.account.num = ctx.accounts.account.num / 2;
        Ok(())
    }


   
}

#[account]
struct DataType{
    pub num: u32;
}

#[derive(Accounts)]
pub struct Initialize<'info>{
    #[account(init, payer=signer, space=8+4)]
    pub account: Account<'info, DataType>,
    pub system_program: Program<'info, System>,
    #[account(mut)]
    signer:Signer<'info>,
}

#[derive(Accounts)]
pub struct double<'info>{
    #[account(init, payer=signer, space=8+4)]
    pub account: Account<'info, DataType>,
    #[account(mut)]
    signer:Signer<'info>,
}

#[derive(Accounts)]
pub struct add<'info>{
    #[account(init, payer=signer, space=8+4)]
    pub account: Account<'info, DataType>,
    #[account(mut)]
    signer:Signer<'info>,
}

#[derive(Accounts)]
pub struct subtract<'info>{
    #[account(init, payer=signer, space=8+4)]
    pub account: Account<'info, DataType>,
    #[account(mut)]
    signer:Signer<'info>,
}

#[derive(Accounts)]
pub struct half<'info>{
    #[account(init, payer=signer, space=8+4)]
    pub account: Account<'info, DataType>,
    #[account(mut)]
    signer:Signer<'info>,
}
