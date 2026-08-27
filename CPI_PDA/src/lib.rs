use solana_program::{
    account_info::{AccountInfo, next_account_info},
    entrypoint::{self, ProgramResult},
    msg,
    program::{invoke, invoke_signed},
    program_error::ProgramError,
    pubkey::Pubkey,
    system_instruction::create_account,
};

entrypoint!(process_instruction);

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    let mut iter = accounts.iter();
    let mut pda_account = next_account_info(&mut iter)?;
    let mut user_account = next_account_info(&mut iter)?;
    let mut system_program = next_account_info(&mut iter)?;


    // Invoke function is used to invoke the CPI program without the need of the pda account as the signer. The pda account is not needed as the CPI program will create the account and assign the ownership to the program_id. The user_account is used to pay for the account creation and the system_program is used to create the account.

    // invoke(
    //     &create_account(
    //         user_account.key,
    //         pda_account.key,
    //         1_000_000_000, // lamports
    //         4, // space
    //         program_id,
    //     )
    // , &[
    //     user_account.clone(),
    //     system_program.clone()
    // ])?;

    // Invoke_signed function is used to invoke the CPI program with the pda account as the signer. The pda account is needed as the CPI program will create the account and assign the ownership to the program_id. The user_account is used to pay for the account creation and the system_program is used to create the account.

    let seeds: &[&[u8]; 2] = &[b"user", user_account.key.as_ref()];
    let (_pda_pubkey, bump) = Pubkey::find_program_address(seeds, program_id);


    let tix= create_account(
        user_account.key,
        pda_account.key,
        1_000_000_000, // lamports
        8, // space
        program_id,
    );

    invoke_signed(
        &tix,
        accounts,
        &[&[seeds, &[bump]]],
    )?;

    Ok(())
}
