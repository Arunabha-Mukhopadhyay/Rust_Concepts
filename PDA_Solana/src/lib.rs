use borsh::{BorshSerialize, BorshDeserialize, from_slice, to_vec};

use solana_program::{
  accountIndo::{AccountInfo, next_account_info},
  entrypoint,
  entrypoint::ProgramResult,
  msg,
  pubkey::Pubkey,
}

#[derive(BorshSerialize, BorshDeserialize)]
pub enum Intruction{
  Signup {
    name: String,
    age: u32,
  },
  OnWrap{
    symbol: String,
    amount: u32,
  },
  Transfer{
    symbol: String,
    amount: u32,
  }
}


// pub struct OnChainData{
//   pub name: String,
//   pub age: u32,
// }

entrypoint!(process_instruction);
pub fn process_instruction(
  program_id: &Pubkey,
  accounts: &[AccountInfo],
  instruction_data: &[u8],
) -> ProgramResult{
  let tx = Intruction::try_from_slice(instruction_data)?;
    .map_err(|_| ProgramError::InvalidInstructionData)?;

  match tx{
    Intruction::Signup{name, age} =>{
      msg!("Name: {}, Age: {}", name, age);
      signup(program_id, accounts, name, age)
    }

    Intruction::OnWrap{symbol, amount} =>{
      msg!("Symbol: {}, Amount: {}", symbol, amount);
      on_wrap(program_id, accounts, symbol, amount)
    }

    Intruction::Transfer{symbol, amount} =>{
      msg!("Symbol: {}, Amount: {}", symbol, amount);
      transfer(program_id, accounts, symbol, amount)
    }
  }
}


fn signup(program_id: &Pubkey, accounts: &[AccountInfo], name: String, age: u32) -> ProgramResult{
  Ok(())
}


fn on_wrap(program_id: &Pubkey, accounts: &[AccountInfo], symbol: String, amount: u32) -> ProgramResult{
  Ok(())
}

fn transfer(program_id: &Pubkey, accounts: &[AccountInfo], symbol: String, amount: u32) -> ProgramResult{
  Ok(())
}
