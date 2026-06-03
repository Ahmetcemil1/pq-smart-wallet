const hre = require("hardhat");

async function main() {
  console.log("🚀 Deploying PQ-SmartWallet to Arbitrum Sepolia...\n");

  // Official ERC-4337 EntryPoint v0.6 (deployed by Infinitism on all EVM chains)
  const ENTRYPOINT_ADDRESS = process.env.ENTRYPOINT_ADDRESS || "0x5FF137D4b0FDCD49DcA30c7CF57E578a026d2789";

  // Step 1: Deploy QuantumWalletFactory
  console.log("📦 Step 1: Deploying QuantumWalletFactory...");
  const Factory = await hre.ethers.getContractFactory("QuantumWalletFactory");
  const factory = await Factory.deploy(ENTRYPOINT_ADDRESS);
  await factory.waitForDeployment();

  const factoryAddress = await factory.getAddress();
  console.log(`   ✅ QuantumWalletFactory deployed to: ${factoryAddress}`);

  // Step 2: Log deployment summary
  console.log("\n" + "=".repeat(60));
  console.log("🛡️  PQ-SmartWallet Deployment Summary (Arbitrum Sepolia)");
  console.log("=".repeat(60));
  console.log(`   Network:           Arbitrum Sepolia (Chain ID: 421614)`);
  console.log(`   EntryPoint:        ${ENTRYPOINT_ADDRESS}`);
  console.log(`   WalletFactory:     ${factoryAddress}`);
  console.log(`   Block Explorer:    https://sepolia.arbiscan.io/address/${factoryAddress}`);
  console.log("=".repeat(60));

  // Step 3: Verify on Arbiscan (optional, requires ARBISCAN_API_KEY)
  if (process.env.ARBISCAN_API_KEY) {
    console.log("\n🔍 Verifying contract on Arbiscan...");
    try {
      await hre.run("verify:verify", {
        address: factoryAddress,
        constructorArguments: [ENTRYPOINT_ADDRESS],
      });
      console.log("   ✅ Contract verified on Arbiscan!");
    } catch (err) {
      console.log("   ⚠️  Verification failed (may already be verified):", err.message);
    }
  } else {
    console.log("\n💡 Tip: Set ARBISCAN_API_KEY in .env to auto-verify on Arbiscan.");
  }
}

main()
  .then(() => process.exit(0))
  .catch((error) => {
    console.error("❌ Deployment failed:", error);
    process.exit(1);
  });
