import * as borsh from "borsh";
import { Keypair, Connection, LAMPORTS_PER_SOL, PublicKey, SystemProgram, Transaction } from "@solana/web3.js";
import { GreetingSize, schema, CounterAccount } from './types.js';

let adminAccount = Keypair.generate();
let dataAccount = Keypair.generate();

test('initialize account', async() => {
  //expect(sum(1, 2)).toBe(3);
  const connection = new Connection('https://api.devnet.solana.com');
  //connection.getAccountInfo(adminAccount.publicKey);    // return null as the account is empty
  const txn = await connection.requestAirdrop(adminAccount.publicKey, 1 * LAMPORTS_PER_SOL);
  await connection.confirmTransaction(txn);

  const data = await connection.getAccountInfo(dataAccount.publicKey);
  console.log(data);


  // creating new counter account:

  const programId = new PublicKey('your program id here');
  const lamports = await connection.getMinimumBalanceForRentExemption(GreetingSize);

  const createCounterxnAccount = SystemProgram.createAccount({
    fromPubkey: adminAccount.publicKey,
    lamports,
    newAccountPubkey: dataAccount.publicKey,
    programId: programId,
    space: GreetingSize,
  });

  const tx = new Transaction();
  tx.add(createCounterxnAccount);
  const txnHash = await connection.sendTransaction(tx, [adminAccount, dataAccount]);
  await connection.confirmTransaction(txnHash);


  // read the account data and ensure its empty:
  const counterAccount = await connection.getAccountInfo(dataAccount.publicKey);
  if(!counterAccount){
    throw new Error('Counter account not found');
  }
  const counter = borsh.deserialize(schema, counterAccount.data) as CounterAccount;
  console.log(counter);
  expect(counter.count).toBe(0);

},   
  60000,//  1 minute timeout
);



// function sum(a: number, b: number): number {
//   return a + b;
// }