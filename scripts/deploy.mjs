// Deploy Pixel Tavern Heroes to Stellar testnet and run a full demo flow:
// upload WASM -> create contract -> register hero -> daily quest -> leaderboard.
// Zero real-money cost: testnet XLM comes free from Friendbot.
import { readFileSync, writeFileSync } from "node:fs";
import {
  rpc, Keypair, TransactionBuilder, Networks, BASE_FEE, Operation,
  Address, nativeToScVal, scValToNative, xdr, hash,
} from "@stellar/stellar-sdk";

const RPC_URL = "https://soroban-testnet.stellar.org";
const server = new rpc.Server(RPC_URL);
const secret = readFileSync(
  new URL("../../.keys/secret.txt", import.meta.url), "utf8").trim();
const keypair = Keypair.fromSecret(secret);
const wasm = readFileSync(
  new URL("../target/wasm32v1-none/release/pixel_tavern.wasm", import.meta.url));

async function submit(op, label) {
  const account = await server.getAccount(keypair.publicKey());
  const tx = new TransactionBuilder(account, {
    fee: BASE_FEE, networkPassphrase: Networks.TESTNET,
  }).addOperation(op).setTimeout(60).build();
  const prepared = await server.prepareTransaction(tx);
  prepared.sign(keypair);
  const sent = await server.sendTransaction(prepared);
  if (sent.status === "ERROR") throw new Error(`${label}: ${JSON.stringify(sent)}`);
  let res = await server.getTransaction(sent.hash);
  while (res.status === "NOT_FOUND") {
    await new Promise(r => setTimeout(r, 2000));
    res = await server.getTransaction(sent.hash);
  }
  if (res.status !== "SUCCESS") throw new Error(`${label} failed: ${res.status}`);
  console.log(`${label}: tx ${sent.hash}`);
  return { hash: sent.hash, returnValue: res.returnValue };
}

// 1. Upload WASM
const EXISTING = process.env.CONTRACT_ID;
const upload = EXISTING ? {hash:"(existing)"} : await submit(
  Operation.invokeHostFunction({
    func: xdr.HostFunction.hostFunctionTypeUploadContractWasm(wasm),
    auth: [],
  }), "upload-wasm");
const wasmHash = EXISTING ? null : scValToNative(upload.returnValue);
if (!EXISTING) console.log("wasm hash:", Buffer.from(wasmHash).toString("hex"));

// 2. Create contract instance
const salt = hash(Buffer.from("pixel-tavern-heroes-v1"));
const create = EXISTING ? {hash:"(existing)"} : await submit(
  Operation.invokeHostFunction({
    func: xdr.HostFunction.hostFunctionTypeCreateContract(
      new xdr.CreateContractArgs({
        contractIdPreimage: xdr.ContractIdPreimage.contractIdPreimageFromAddress(
          new xdr.ContractIdPreimageFromAddress({
            address: new Address(keypair.publicKey()).toScAddress(),
            salt,
          })),
        executable: xdr.ContractExecutable.contractExecutableWasm(wasmHash),
      })),
    auth: [],
  }), "create-contract");
const contractId = EXISTING || Address.fromScAddress(
  scValToNative(create.returnValue) ? create.returnValue.address() : null).toString();
console.log("contract id:", contractId);

const { Contract } = await import("@stellar/stellar-sdk");
const contract = new Contract(contractId);

// 3. Register hero
const reg = process.env.SKIP_REGISTER ? {hash:"(existing)", returnValue:null} : await submit(contract.call("register",
  new Address(keypair.publicKey()).toScVal(),
  nativeToScVal("Ericqw", { type: "string" })), "register");
if (reg.returnValue) console.log("hero:", JSON.stringify(scValToNative(reg.returnValue), (k,v)=>typeof v==="bigint"?v.toString():v));

// 4. Daily quest
const quest = await submit(contract.call("daily_quest",
  new Address(keypair.publicKey()).toScVal()), "daily-quest");
const questResult = scValToNative(quest.returnValue);
console.log("quest:", JSON.stringify(questResult, (k,v)=>typeof v==="bigint"?v.toString():v));

// 5. Leaderboard (simulation read)
const account = await server.getAccount(keypair.publicKey());
const readTx = new TransactionBuilder(account, {
  fee: BASE_FEE, networkPassphrase: Networks.TESTNET,
}).addOperation(contract.call("leaderboard")).setTimeout(30).build();
const sim = await server.simulateTransaction(readTx);
const board = scValToNative(sim.result.retval);
console.log("leaderboard:", JSON.stringify(board, (k,v)=>typeof v==="bigint"?v.toString():v));

const out = {
  network: "testnet",
  contractId,
  deployer: keypair.publicKey(),
  uploadTx: upload.hash,
  createTx: create.hash,
  registerTx: reg.hash,
  questTx: quest.hash,
  questResult,
  leaderboard: board,
  explorer: `https://stellar.expert/explorer/testnet/contract/${contractId}`,
};
writeFileSync(new URL("../deployment.json", import.meta.url),
  JSON.stringify(out, (k,v)=>typeof v==="bigint"?v.toString():v, 2));
console.log("saved deployment.json");
