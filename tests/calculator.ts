import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Calculator } from "../target/types/calculator";
import { PublicKey, SystemProgram } from "@solana/web3.js";
import { assert } from "chai";

describe("calculator", () => {
  anchor.setProvider(anchor.AnchorProvider.env());
  const provider = anchor.getProvider();
  const program = anchor.workspace.Calculator as Program<Calculator>;
  const wallet = provider.wallet;

  const [calculatorPDA] = PublicKey.findProgramAddressSync(
    [Buffer.from("calculator")],
    program.programId
  );

  it("Is initialized!", async () => {
    try {
      const txSig = await program.methods.initialize(10).rpc();

      const accountData = await program.account.dataShape.fetch(calculatorPDA);
      console.log(`Transaction Signature: ${txSig}`);
      console.log(`Count: ${accountData.num}`);
    } catch (error) {
      console.log(error);
    }
  });

  it("Adds!", async () => {
    const tx = await program.methods
      .add(5)
      .accounts({
        account: calculatorPDA,
      })
      .rpc();
    console.log("Your transaction signature", tx);
    const account = await program.account.dataShape.fetch(calculatorPDA);
    assert(account.num === 15, `Expected num to be 15, got ${account.num}`);
  });

  it("Subtracts!", async () => {
    const tx = await program.methods
      .subtract(3)
      .accounts({
        account: calculatorPDA,
      })
      .rpc();
    console.log("Your transaction signature", tx);
    const account = await program.account.dataShape.fetch(calculatorPDA);
    assert(account.num === 12, `Expected num to be 12, got ${account.num}`);
  });

  it("Multiplies!", async () => {
    const tx = await program.methods
      .multiply(2)
      .accounts({
        account: calculatorPDA,
      })
      .rpc();
    console.log("Your transaction signature", tx);
    const account = await program.account.dataShape.fetch(calculatorPDA);
    assert(account.num === 24, `Expected num to be 24, got ${account.num}`);
  });

  it("Divides!", async () => {
    const tx = await program.methods
      .divide(4)
      .accounts({
        account: calculatorPDA,
      })
      .rpc();
    console.log("Your transaction signature", tx);
    const account = await program.account.dataShape.fetch(calculatorPDA);
    assert(account.num === 6, `Expected num to be 6, got ${account.num}`);
  });

  it("Doubles!", async () => {
    const tx = await program.methods
      .double()
      .accounts({
        account: calculatorPDA,
      })
      .rpc();
    console.log("Your transaction signature", tx);
    const account = await program.account.dataShape.fetch(calculatorPDA);
    assert(account.num === 12, `Expected num to be 12, got ${account.num}`);
  });

  it("Halves!", async () => {
    const tx = await program.methods
      .half()
      .accounts({
        account: calculatorPDA,
      })
      .rpc();
    console.log("Your transaction signature", tx);
    const account = await program.account.dataShape.fetch(calculatorPDA);
    assert(account.num === 6, `Expected num to be 6, got ${account.num}`);
    console.log(account.num);
  });

  it("Fails on division by zero!", async () => {
    try {
      await program.methods
        .divide(0)
        .accounts({
          account: calculatorPDA,
        })
        .rpc();
      assert.fail("Expected division by zero to fail");
    } catch (error) {
      assert(
        error.message.includes("DivisionByZero"),
        "Expected DivisionByZero error"
      );
    }
  });
});
