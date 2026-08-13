use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::{AccountInfo, next_account_info},
    entrypoint,
    entrypoint::ProgramResult,
    program_error::ProgramError,
    pubkey::Pubkey,
};

entrypoint!(process);

#[derive(BorshDeserialize, BorshSerialize, Debug)]
struct OnchainData {
    count: u32,
}

fn process(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    let mut iter = accounts.iter();
    let mut account_info = next_account_info(&mut iter)?;
    //let mut userAccount = next_account_info(&mut iter)?;

    // if (account_info.is_signer != true) {
    //     return Err(ProgramError::MissingRequiredSignature);
    // }

    let mut data = OnchainData::try_from_slice(&account_info.data.borrow())?;

    if data.count == 0 {
        data.count = 1;
    } else {
        data.count = data.count * 2;
    }

    data.serialize(&mut *account_info.data.borrow_mut())?;

    Ok(())
}
