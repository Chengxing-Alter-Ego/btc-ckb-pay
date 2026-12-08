import { readFileSync } from "node:fs";
import { networkClient, Esplora, networks } from "./dist/index.js";
const profile = JSON.parse(readFileSync(process.argv[2]));
const client = networkClient(profile);
const bitcoin = new Esplora(profile);
await networks(profile, client, bitcoin);
console.log(profile.network, {
  ckbTip: String((await client.getTipHeader()).number),
  bitcoinTip: await bitcoin.height(),
  configured: !!profile.deployment,
});
