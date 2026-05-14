use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::{AccountInfo, next_account_info},
    entrypoint,
    entrypoint::ProgramResult,
    msg,
    pubkey::Pubkey,
};

#[derive(BorshSerialize, BorshDeserialize)]

enum InstructionType {
    Increment(u32),
    Decrement(u32),
}

#[derive(BorshSerialize, BorshDeserialize)]
struct Counter {
    count: u32,
}

entrypoint!(counter_contract);
pub fn counter_contract(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    let acc = next_account_info(&mut accounts.iter())?;

    let instruction = InstructionType::try_from_slice(instruction_data)?;
    let mut counter_data = Counter::try_from_slice(&acc.data.borrow())?;

    match instruction {
        InstructionType::Increment(n) => {
            counter_data.count += n;
        }
        InstructionType::Decrement(n) => {
            counter_data.count -= n;
        }
    }
    counter_data.serialize (&mut *acc.data.borrow_mut())?;

    // match acc{
    //     Ok(acc)=>{
    //         msg!("The account info is {:?}", acc);
    //     }
    //     Err(e)=>{
    //         Err(e);
    //     }
    // }
    Ok(())
}
