use anchor_lang::prelude::*;

declare_id!("3zuqLSCAWcZLQMs5xPmx9fmNadGnuG1sUqk2GtT5LuRD");

#[program]
pub mod rust_counter {
    use super::*;


    //Logic of setting start to 0 will occur here
    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }


    //Fn to increment count
    pub fn increment(){

    }



    /**TODO
     * 
     * How do I make an Account that holds the increment? 
     * 
     * 
     * Research: Read through https://github.com/solana-foundation/developer-content/blob/main/content/courses/onchain-development/intro-to-anchor.md
     * for basic Anchor/Rust fundamentals
     * 
     * Use learnings to create Count #[Account] 
     */



    //Update or Return End Value
    //Value is stored within an Account? 


    //Reset Stored value to 0

}

#[derive(Accounts)]
pub struct Initialize {}
