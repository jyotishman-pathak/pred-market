use anchor_lang::prelude::*;

declare_id!("5SUf4iN2wsts8e596ZrUUJw6oaqGjf7p1WbXvorqK8L9");

#[program]
pub mod pred_market {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
