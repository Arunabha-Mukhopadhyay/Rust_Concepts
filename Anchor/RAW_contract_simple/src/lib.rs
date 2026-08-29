use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint,
    entrypoint::ProgramResult,
    program_error::ProgramError,
    pubkey::Pubkey,
};

use borsh::{BorshDeserialize, BorshSerialize};


#[derive(BorshDeserialize, BorshSerialize)]
struct calculator_data{
    count:u32;
}

enum Instruction{
    Increment: {amount: u32},
    Decrement: {amount: u32},
    Double,
    Half,
    Reset,
}

entrypoint!(process_instruction);
   
pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    let mut iter = accounts.iter()?;
    let data_account = next_account_info(&mut iter)?;

    if !data_account.is_signer {
        return Err(ProgramError::MissingRequiredSignature);
    }


    let instruction = Instruction::try_from_slice(instruction_data)?;
    let mut counter_state = calculator_data::try_from_slice(&data_account.data.borrow())?;

    match instruction {
        Instruction::Init => {
            counter_state.count = 1;
        },
        Instruction::Increment => {
            counter_state.count += 1;
        },
        Instruction::Decrement => {
            counter_state.count -= 1;
        },
        Instruction::Double => {
            counter_state.count  = counter_state.count.saturating_mul(2);   // saturating_mul is used to avoid overflow
        },
        Instruction::Half => {
            counter_state.count /= 2;
        },
        Instruction::Reset => {
            counter_state.count = 1;
        }
    }

    counter_state.serialize(&mut *data_account.data.borrow_mut())?;

    Ok(())
}