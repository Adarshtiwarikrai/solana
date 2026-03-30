import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { MyProject } from "../target/types/my_project";

describe("my_project", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.myProject as Program<MyProject>;

  it("loads program", async () => {
    // Placeholder test so the suite compiles while AMM account setup tests are added.
    console.log("Program ID:", program.programId.toBase58());
  });
});
