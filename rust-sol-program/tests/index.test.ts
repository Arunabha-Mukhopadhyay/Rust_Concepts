import * as borsh from "borsh";
import {
  Keypair,
  Connection,
  LAMPORTS_PER_SOL,
  PublicKey,
  SystemProgram,
  Transaction,
  TransactionInstruction,
} from "@solana/web3.js";

import { GreetingSize, schema , Counter} from './types';

const connection = new Connection("https://api.devnet.solana.com");

const adminAccount = Keypair.generate();
const dataAccount = Keypair.generate();

// add the program id here once you deployed on devnet,localnet or testnet, mainnet
const programId = new PublicKey("YOUR_PROGRAM_ID_HERE");

beforeAll(async () => {
  console.log("Funding admin account...");

  const airdropSignature = await connection.requestAirdrop(
    adminAccount.publicKey,
    LAMPORTS_PER_SOL
  );

  await connection.confirmTransaction(airdropSignature);

  console.log("Creating counter account...");

  const lamports =
    await connection.getMinimumBalanceForRentExemption(GreetingSize);

  const createCounterAccountInstruction =
    SystemProgram.createAccount({
      fromPubkey: adminAccount.publicKey,
      newAccountPubkey: dataAccount.publicKey,
      lamports,
      space: GreetingSize,
      programId,
    });

  const tx = new Transaction().add(createCounterAccountInstruction);

  const txHash = await connection.sendTransaction(tx, [
    adminAccount,
    dataAccount,
  ]);

  await connection.confirmTransaction(txHash);

  console.log("Counter account created:", dataAccount.publicKey.toBase58());
}, 60000);



test("initialize account",async () => {
    const accountInfo = await connection.getAccountInfo(
      dataAccount.publicKey
    );
    if (!accountInfo) {
      throw new Error("Counter account not found");
    }

    const counter = borsh.deserialize(schema,accountInfo.data) as Counter;
    console.log("Initial Counter:", counter);
    expect(counter.count).toBe(0);
  },
  60000
);



test("increment counter",async () => {
    const tx = new Transaction();

    tx.add(new TransactionInstruction({
        keys: [
          {
            pubkey: dataAccount.publicKey,
            isSigner: true,
            isWritable: true,
          },
        ],
        programId,
        data: Buffer.from(new Uint8Array([0, 1, 0, 0, 0])),
      })
    );

    const txHash = await connection.sendTransaction(tx, [adminAccount]);
    await connection.confirmTransaction(txHash);
    console.log("Increment transaction:", txHash);

    const accountInfo = await connection.getAccountInfo(dataAccount.publicKey);
    if (!accountInfo) {
      throw new Error("Counter account not found");
    }

    const counter = borsh.deserialize(schema, accountInfo.data) as Counter;
    console.log("Updated Counter:", counter);

    expect(counter.count).toBe(1);
  },
  60000
);