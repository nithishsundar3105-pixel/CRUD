use anchor_lang::prelude::*;

declare_id!("4JgVp82pHia2QfbdKnnw8Pyocr1UEwDwD7FQWmwiRQAR");

#[program]
pub mod crud {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>,  title: String, description: String)-> Result<()> {
        let entry_account = &mut ctx.accounts.entry_account;
        entry_account.owner = ctx.accounts.owner.key();
        entry_account.title = title;
        entry_account.description = description;
        Ok(())
        
    }

    pub fn update(ctx: Context<Update>, title: String, description: String) -> Result<()> {
        let entry_account = &mut ctx.accounts.entry_account;
        entry_account.title = title;
        entry_account.description = description;
        Ok(())
    
    }

    pub fn delete(_ctx: Context<Delete>) -> Result<()> {
        Ok(())
    }

}

#[derive(Accounts)]
pub struct Initialize<'info> {
      #[account(init, payer = owner, space = 8 + 32 + (8 + 64) + (4 + 256) )]
      pub entry_account: Account<'info, Entries>,
      #[account(mut)]
      pub owner : Signer<'info>,
      pub system_program : Program<'info, System>,
}
 

#[derive(Accounts)]
pub struct Update<'info> {
      #[account(mut, has_one = owner)]
      pub entry_account: Account<'info, Entries>,
      pub owner : Signer<'info>, 


}

#[derive(Accounts)]

pub struct Delete<'info> {
    #[account(mut, close = owner, has_one = owner)]
    pub entry_account: Account<'info, Entries>,
    #[account(mut)]
    pub owner : Signer<'info>,
}



#[account]
pub struct Entries {
    pub owner : Pubkey,
    pub title : String,
    pub description : String,
}
