use borsh::{BorshSerialize, BorshDeserialize, from_slice, to_vec};

use solana_program::{
  account_info::{next_account_info, AccountInfo},
  entrypoint,
  entrypoint::ProgramResult,
  program_error::ProgramError,
  pubkey::Pubkey,
  msg,
};

#[derive(BorshSerialize, BorshDeserialize)]
pub enum Instruction{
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
  accounts: &[AccountInfo],     // all the accounts are passed that are going to be. interacted in the program. this is a slice of AccountInfo structs. each AccountInfo struct contains the account's public key, lamports, data, owner, and executable flag.
  instruction_data: &[u8],
) -> ProgramResult{
  let tx = Instruction::try_from_slice(instruction_data)
    .map_err(|_| ProgramError::InvalidInstructionData)?;

  match tx{
    Instruction::Signup{name, age} =>{
      msg!("Name: {}, Age: {}", name, age);
      signup(program_id, accounts, name, age)
    }

    Instruction::OnWrap{symbol, amount} =>{
      msg!("Symbol: {}, Amount: {}", symbol, amount);
      on_wrap(program_id, accounts, symbol, amount)
    }

    Instruction::Transfer{symbol, amount} =>{
      msg!("Symbol: {}, Amount: {}", symbol, amount);
      transfer(program_id, accounts, symbol, amount)
    }
  }
}


fn signup(program_id: &Pubkey, accounts: &[AccountInfo], name: String, age: u32) -> ProgramResult{
  let account_info_iter = &mut accounts.iter();     // get the account info iterator from the accounts slice. this is used to iterate through the accounts and find the account we need to modify.
  let account_info = next_account_info(account_info_iter)?;     // get the first account info from the iterator. this is the account we will modify.
  let mut account_data = AccountData::try_from_slice(&account_info.data.borrow())?;
  // modify the account data and serialize it into the account info
  account_data.name = name;
  account_data.age = age;
  account_data.serialize(&mut *account_info.data.borrow_mut())?;     // serialize the account data into the account info
  Ok(())
}


fn on_wrap(program_id: &Pubkey, accounts: &[AccountInfo], symbol: String, amount: u32) -> ProgramResult{
  let account_info_iter = &mut accounts.iter();     
  let account_info = next_account_info(account_info_iter)?;     
  let mut account_data = AccountData::try_from_slice(&account_info.data.borrow())?;
  account_data.on_wrap = symbol;
  account_data.on_wrap_amount = amount;
  account_data.serialize(&mut *account_info.data.borrow_mut())?;     
  Ok(())
}

fn transfer(program_id: &Pubkey, accounts: &[AccountInfo], symbol: String, amount: u32) -> ProgramResult{
  let account_info_iter = &mut accounts.iter();
  let account_info = next_account_info(account_info_iter)?;
  let mut account_data = AccountData::try_from_slice(&account_info.data.borrow())?;
  account_data.transfer = symbol;
  account_data.transfer_amount = amount;
  account_data.serialize(&mut *account_info.data.borrow_mut())?;
  Ok(())
}


#[derive(BorshSerialize, BorshDeserialize)]
pub struct UserAccount{
  pub authority: Pubkey,
  pub name: String,
  pub age: u32,
}

#[derive(BorshSerialize, BorshDeserialize)]
pub struct BalanceAccount{
  pub owner: Pubkey,
  pub symbol: String,
  pub amount: u32,
}