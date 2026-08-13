import { test, expect, assert } from "vitest";
import { LiteSVM } from "litesvm";
import {
  PublicKey,
  Transaction,
  SystemProgram,
  Keypair,
  LAMPORTS_PER_SOL,
  TransactionInstruction,
} from "@solana/web3.js";
import { Buffer } from "buffer";

test("cpi works as expected", async()=>{
  let svm = new LiteSVM();
  const doubleContract = PublicKey.unique();
  const cpiContract = PublicKey.unique();


  svm.addProgramFromFile(cpiContract,"./cpi.so")
  svm.addProgramFromFile(doubleContract,"./double.so")

  let userAccount = new Keypair();
  let dataAcc = new Keypair();

  svm.airdrop(userAccount.publicKey, BigInt(100_000_000_000));

  createdataAccount_onchain(svm, dataAcc, userAccount, doubleContract);


  function doubleIt(){
    let instruction = new TransactionInstruction({
      keys: [
        { pubkey: dataAcc.publicKey, isSigner: true, isWritable: true },
        { pubkey: doubleContract, isSigner: false, isWritable: false },
      ],
      programId: cpiContract,
      data: Buffer.from(""),
    })

    let transaction = new Transaction();
    const blockhash = svm.latestBlockhash();
    transaction.recentBlockhash = blockhash;
    transaction.feePayer = userAccount.publicKey;
    transaction.add(instruction);
    transaction.sign(userAccount, dataAcc);

    svm.sendTransaction(transaction);
    svm.expireBlockhash();
  }

  doubleIt();
  doubleIt();
  doubleIt();
  doubleIt();

  const dataAccountData = svm.getAccount(dataAcc.publicKey);
  expect(dataAccountData?.data[0]).toBe(8);
  expect(dataAccountData?.data[1]).toBe(0);
  expect(dataAccountData?.data[2]).toBe(0);
  expect(dataAccountData?.data[3]).toBe(0);
})

function createdataAccount_onchain(svm: LiteSVM, dataAccount: Keypair, payer: Keypair, contractPubKey: PublicKey) {
  const blockhash = svm.latestBlockhash();
  const ixs = [
    SystemProgram.createAccount({
      fromPubkey: payer.publicKey,
      newAccountPubkey: dataAccount.publicKey,
      lamports: Number(svm.minimumBalanceForRentExemption(BigInt(4))),
      space: 4,
      programId: contractPubKey,
    }),
  ];
  const tx = new Transaction();
  tx.recentBlockhash = blockhash;

  tx.add(...ixs);
  tx.feePayer = payer.publicKey;
  tx.sign(payer, dataAccount);
  svm.sendTransaction(tx);
  
}