use anchor_lang::prelude::*;

declare_id!("3zuqLSCAWcZLQMs5xPmx9fmNadGnuG1sUqk2GtT5LuRD");

#[program]
pub mod rust_counter {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
