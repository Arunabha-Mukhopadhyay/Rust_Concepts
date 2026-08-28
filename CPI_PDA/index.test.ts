import {
  expect,
  test,
  describe,
  beforeAll,
} from "bun:test";

import { LiteSVM, FeatureSet } from "litesvm";

import {
  Keypair,
  PublicKey,
  SystemProgram,
  Transaction,
  TransactionInstruction,
} from "@solana/web3.js";

describe("create pda from payer", () => {
  let litesvm: LiteSVM;
  let pda: PublicKey;
  let programId: PublicKey;
  let payer: Keypair;
  let bump: number;

  beforeAll(() => {
    // FeatureSet.allEnabled() enables sBPF v2 — required for Playground-compiled .so files
    const featureSet = FeatureSet.allEnabled();
    litesvm = new LiteSVM().withFeatureSet(featureSet);
    programId = PublicKey.unique();
    payer = Keypair.generate();
    const programAddress = programId.toBase58();
    litesvm.addProgramFromFile(programAddress, "./CPI_PDA.so");

    litesvm.airdrop(payer.publicKey.toBase58(), BigInt(3_000_000_000));
    [pda, bump] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("user"),   // must match b"user" in lib.rs
        payer.publicKey.toBuffer(),
      ],
      programId
    );

    const ix = new TransactionInstruction({
      keys: [
        {
          pubkey: payer.publicKey,
          isSigner: true,
          isWritable: true,
        },

        {
          pubkey: pda,
          isSigner: false,
          isWritable: true,
        },

        {
          pubkey: SystemProgram.programId,
          isSigner: false,
          isWritable: false,
        },
      ],

      programId,
      data: Buffer.from(""),
    });

    const tx = new Transaction().add(ix);
    tx.feePayer = payer.publicKey;
    tx.recentBlockhash = litesvm.latestBlockhash();
    tx.sign(payer);
    const res = litesvm.sendTransaction(tx);
    console.log(res.toString());
  });

  test("should create pda", () => {
    const balance = litesvm.getBalance(pda);
    console.log(balance);
    expect(Number(balance)).toBeGreaterThan(0);
    expect(Number(balance)).toBe(1_000_000_000);
  });

});
