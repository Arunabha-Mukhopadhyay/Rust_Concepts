use solana_program::{
  account_info::{next_account_info, AccountInfo},
  entrypoint,
  entrypoint::ProgramResult,
  program_error::ProgramError,
  pubkey::Pubkey,
  program::invoke_signed,
  system_instruction::create_account,
  system_program::ID as SYSTEM_PROGRAM_ID,
};

entrypoint!(process_instruction);

pub fn process_instruction(
  program_id: &Pubkey,
  accounts: &[AccountInfo],
  _instruction_data: &[u8],
) -> ProgramResult{
  let iter = &mut accounts.iter();
  let payer = next_account_info(iter)?;
  let pda_new_account = next_account_info(iter)?;
  let system_program = next_account_info(iter)?;

  if system_program.key != &SYSTEM_PROGRAM_ID {
    return Err(ProgramError::IncorrectProgramId);
  }

  let (pda,bump_seed) = Pubkey::find_program_address(&[b"client1", payer.key.as_ref()], program_id);

  if pda_new_account.key != &pda {
    return Err(ProgramError::InvalidArgument);
  }

  let ix = create_account(
    &payer.key,
    &pda,
    1000000000,
    4,
    &program_id,
  );


  let signer_seeds: &[&[&[u8]]] = &[&[
    b"client1",
    payer.key.as_ref(),
    &[bump_seed],
  ]];

  invoke_signed(
    &ix,
    accounts,
    signer_seeds,
  )?;

  Ok(())
}