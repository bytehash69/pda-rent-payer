import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { PdaRentPayer } from "../target/types/pda_rent_payer";
import { Keypair, LAMPORTS_PER_SOL } from "@solana/web3.js";
import { assert } from "chai";

describe("pda-rent-payer", () => {
  // Configure the client to use the local cluster.
  const provider = anchor.AnchorProvider.env()
  anchor.setProvider(provider);

  const wallet = provider.wallet as anchor.Wallet;
  const connection = provider.connection;

  const program = anchor.workspace.pdaRentPayer as Program<PdaRentPayer>;
  const [rentVaultPDA] = anchor.web3.PublicKey.findProgramAddressSync([Buffer.from('rent_vault')], program.programId);

  it("PDA account intialized", async () => {
    // Add your test here.
    const fundAmount = new anchor.BN(LAMPORTS_PER_SOL);

    const tx = await program.methods.initRentVault(fundAmount).accounts({payer: wallet.publicKey}).rpc();

    const accountInfo = await program.provider.connection.getAccountInfo(rentVaultPDA);

    assert(fundAmount.toNumber() == accountInfo.lamports);
    // console.log("Your transaction signature", tx);
  });

  it("PDA account creates a new account as a payer", async() => {
    const newAccount = new Keypair();

    const tx = await program.methods.createNewAccount().accounts({newAccount: newAccount.publicKey}).signers([newAccount]).rpc();

    const lamports = await connection.getMinimumBalanceForRentExemption(0);

    const newAccountInfo = await connection.getAccountInfo(newAccount.publicKey);
    assert(newAccountInfo.lamports == lamports);
    // console.log("Your transaction signature", tx)
  })

});
