import { test, expect } from "vitest";
import { LiteSVM, FailedTransactionMetadata } from "litesvm";
import {
  PublicKey,
  Transaction,
  SystemProgram,
  Keypair,
  LAMPORTS_PER_SOL,
  TransactionInstruction,
} from "@solana/web3.js";
import { Buffer } from "buffer";


test("one transfer", () => {
  const svm = new LiteSVM();
  const contractPubKey = Keypair.generate();
  svm.addProgramFromFile(contractPubKey.publicKey, "./solana_contract_2.so");

  const payer = new Keypair();
  svm.airdrop(payer.publicKey, BigInt(100_000_000_000));
  const dataAccount = Keypair.generate();

  const ixs = [
    SystemProgram.createAccount({
      fromPubkey: payer.publicKey,
      newAccountPubkey: dataAccount.publicKey,
      lamports: Number(svm.minimumBalanceForRentExemption(BigInt(4))),
      space: 4,
      programId: contractPubKey.publicKey,
    }),
  ];
  const tx = new Transaction();
  tx.recentBlockhash = svm.latestBlockhash();

  tx.add(...ixs);
  tx.feePayer = payer.publicKey;
  tx.sign(payer, dataAccount);
  const res = svm.sendTransaction(tx);
  if (res instanceof FailedTransactionMetadata) throw new Error(`create account failed: ${res.err()}`);
  const balanceAfter = svm.getBalance(dataAccount.publicKey);
  expect(balanceAfter).toBe(svm.minimumBalanceForRentExemption(BigInt(4)));

  function doubleIt() {
    const ix2 = new TransactionInstruction({
      keys: [
        { pubkey: dataAccount.publicKey, isSigner: false, isWritable: true },
        // { pubkey: payer.publicKey, isSigner: true, isWritable: false },
      ],
      programId: contractPubKey.publicKey,
      data: Buffer.from(""),
    });

    const tx2 = new Transaction();
    // Use a fresh blockhash for each transaction to avoid duplicate/expired blockhash issues
    tx2.recentBlockhash = svm.latestBlockhash();
    tx2.feePayer = payer.publicKey;
    tx2.add(ix2);
    tx2.sign(payer);
    const r = svm.sendTransaction(tx2);
    if (r instanceof FailedTransactionMetadata) throw new Error(`double failed: ${r.err()}`);
    // expire blockhash to ensure subsequent calls get a new one
    svm.expireBlockhash();
  }

  doubleIt();
  doubleIt();
  doubleIt();
  doubleIt();

  const getData = svm.getAccount(dataAccount.publicKey);
  // Expect 8 after four doubles from initial 1: 1->2->4->8
  expect(getData?.data[0]).toBe(8);
  expect(getData?.data[1]).toBe(0);
  expect(getData?.data[2]).toBe(0);
  expect(getData?.data[3]).toBe(0);

});