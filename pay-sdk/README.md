# Pay with CCC

[简体中文](README.zh-CN.md)

This local TypeScript package works with CCC signers and clients. Follow the [root setup](../README.md#build-and-check-the-locks) first. The package includes no wallet keys, UI, matching service or background process. An existing wallet, site or seller can share a CKB outpoint and a quote directly. A caller must trust its own network profile, quote and recipient. Never take the deployment from an order link.

## Direct flow

1. Load a [profile](../tools/deliver/README.md). Create the wallet with the client returned by `networkClient(profile)`. Supply `walletGenesis` as an async function reading the connected wallet's current Bitcoin network independently. A testnet address prefix cannot distinguish the test chains. Profiles without a deployment only support network diagnostics.
2. Construct a `Draft` and a `Quote`. Amounts are bigint in satoshis and shannons. Use a Bitcoin OmniLock seller with a compressed key and its native SegWit address. A request uses a zero payer hash, the seller as both recipient and refund lock, and an agreed memo. A purchase binds the buyer's P2WPKH hash and the exact Spore, minimum net CKB or xUDT type and amount. Mode 1 commits to the buyer's chosen lock at payment time. Call `prepareOrder(session, draft, quote, source)` then `submit(signer.client, signed)`. The order is output zero. Keep the generated outpoint.
3. Review before signing. The wallet supplies UTXOs including the previous transaction hex. The wallet network reader must fail if the network cannot be identified. Use persistent storage for direct instructions. Show the amount, recipient, selected inputs, exact fee, change, cutoffs and reclaim risks. An irreversible BTC payment can outlive the proof window. A seller can reclaim during a prolonged SPV outage or at the absolute fallback. BTC is never returned by that reclaim.

```ts
import * as pay from "@btc-ckb/pay"

const btc = new pay.Esplora(profile)
const session = { profile, signer, walletGenesis, btc }
const request = { ...session, point, quote, funds, fee, storage, confirmed: false }
const review = await pay.reviewPayment(request)
// Display review.checks and review.plan.instruction. Only check-10 awaits consent.
if (approved) {
  const record = await pay.pay({ ...request, confirmed: true })
  const job = pay.relayJob(review.plan, record.txid, feeShannons)
  // Give the job to an optional delivery runner only with the user's consent.
}
```

4. Call `recover(profile, client, btc, point, storage, recipient)` after reopening. It checks the creating block, canonical CKB spend, output history including the mempool, and spends of saved inputs. A local pending txid blocks retries even on broadcast timeout. Investigate replaced or conflicting payments before clearing that record. Preserve the full chosen lock when exporting a mode 1 instruction. A reclaimed request gives no conclusion about BTC. Use `receipt(client, order)` for CKB-only lookup.
5. Check `deliveryState` with a matched txid, then build with `prepareDelivery(profile, client, btc, point, txid, feeShannons, recipient)`. The lock checks inclusion during CKB execution. The health probe checks the proof service, position, depth and instance. It cannot guarantee that a future proof will be available. Rebuild after a client rotation. Use `reclaimState` and `prepareReclaim` for wait, stall and fallback. Pass the result to `submit` to run CKB preflight and broadcast. A send result is not a confirmation.
6. A closed page runs no code. The buyer can return, or an independent [delivery tool](../tools/deliver/README.md) can keep trying with the job. No Pay server is required. A network endpoint still needs to expose CKB history, Bitcoin Esplora and the configured proof API to the calling application. Check browser CORS and availability.

The package is private and built from local sources. Offline tests use injected clients and generated keys. Run `node pay-sdk/scripts-network.mjs deployments/testnet.json` from the root to query real network identities and tips without signing. Real-wallet signing, deployed order lifecycles and live Spore transfers require separate verification.
