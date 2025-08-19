use anchor_lang::prelude::*;

declare_id!("s8Ey1q88pvKmSUjU4Z1dRUmJp1HS9jHaZvGnLPhVecx");

#[program]
pub mod calculator {
    use super::*;
    pub fn initialize(ctx: Context<Initialize>, init_value: u32) -> Result<()> {
        let account = &mut ctx.accounts.account;
        account.num = init_value;
        account.bump = ctx.bumps.account;
        msg!(
            "Initialized calculator at program ID: {}. Initial value: {}",
            ctx.program_id,
            init_value
        );
        msg!("Bump: {}", account.bump);
        Ok(())
    }
    pub fn add(ctx: Context<Add>, val: u32) -> Result<()> {
        let account = &mut ctx.accounts.account;
        account.num = account
            .num
            .checked_add(val)
            .ok_or(CalculatorError::Overflow)?;
        msg!(
            "Added {} to {}. Result: {}",
            val,
            account.num - val,
            account.num
        );
        Ok(())
    }
    pub fn subtract(ctx: Context<Subtract>, val: u32) -> Result<()> {
        let account = &mut ctx.accounts.account;
        account.num = account
            .num
            .checked_sub(val)
            .ok_or(CalculatorError::Underflow)?;
        msg!(
            "Subtracted {} from {}. Result: {}",
            val,
            account.num + val,
            account.num
        );
        Ok(())
    }
    pub fn multiply(ctx: Context<Multiply>, val: u32) -> Result<()> {
        let account = &mut ctx.accounts.account;
        account.num = account
            .num
            .checked_mul(val)
            .ok_or(CalculatorError::Overflow)?;
        msg!(
            "Multiplied {} by {}. Result: {}",
            account.num / val,
            val,
            account.num
        );
        Ok(())
    }
    pub fn divide(ctx: Context<Divide>, val: u32) -> Result<()> {
        let account = &mut ctx.accounts.account;
        if val == 0 {
            return Err(CalculatorError::DivisionByZero.into());
        }
        account.num = account
            .num
            .checked_div(val)
            .ok_or(CalculatorError::DivisionError)?;
        msg!(
            "Divided {} by {}. Result: {}",
            account.num * val,
            val,
            account.num
        );
        Ok(())
    }
    pub fn double(ctx: Context<Double>) -> Result<()> {
        let account = &mut ctx.accounts.account;
        account.num = account
            .num
            .checked_mul(2)
            .ok_or(CalculatorError::Overflow)?;
        msg!("Doubled {}. Result: {}", account.num / 2, account.num);
        Ok(())
    }

    pub fn half(ctx: Context<Half>) -> Result<()> {
        let account = &mut ctx.accounts.account;
        account.num = account
            .num
            .checked_div(2)
            .ok_or(CalculatorError::DivisionError)?;
        msg!("Halved {}. Result: {}", account.num * 2, account.num);
        Ok(())
    }
}

#[account]
#[derive(InitSpace)]
pub struct DataShape {
    pub num: u32,
    pub bump: u8,
}

#[error_code]
pub enum CalculatorError {
    #[msg("Arithmetic overflow occurred.")]
    Overflow,
    #[msg("Arithmetic underflow occurred.")]
    Underflow,
    #[msg("Division by zero is not allowed.")]
    DivisionByZero,
    #[msg("Division operation failed.")]
    DivisionError,
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        seeds=[b"calculator"],
        bump,
        payer=signer,
        space = 8 + DataShape::INIT_SPACE,
    )]
    pub account: Account<'info, DataShape>,
    pub system_program: Program<'info, System>,
    #[account(mut)]
    pub signer: Signer<'info>,
}
#[derive(Accounts)]
pub struct Add<'info> {
    #[account(
        mut,
        seeds=[b"calculator"],
        bump=account.bump,
    )]
    pub account: Account<'info, DataShape>,
}

#[derive(Accounts)]
pub struct Subtract<'info> {
    #[account(
        mut,
        seeds=[b"calculator"],
        bump=account.bump,
    )]
    pub account: Account<'info, DataShape>,
}

#[derive(Accounts)]
pub struct Multiply<'info> {
    #[account(
        mut,
        seeds=[b"calculator"],
        bump=account.bump,
    )]
    pub account: Account<'info, DataShape>,
}

#[derive(Accounts)]
pub struct Divide<'info> {
    #[account(
        mut,
        seeds=[b"calculator"],
        bump=account.bump,
    )]
    pub account: Account<'info, DataShape>,
}

#[derive(Accounts)]
pub struct Double<'info> {
    #[account(
        mut,
        seeds=[b"calculator"],
        bump=account.bump,
    )]
    pub account: Account<'info, DataShape>,
}

#[derive(Accounts)]
pub struct Half<'info> {
    #[account(
        mut,
        seeds=[b"calculator"],
        bump=account.bump,
    )]
    pub account: Account<'info, DataShape>,
}
