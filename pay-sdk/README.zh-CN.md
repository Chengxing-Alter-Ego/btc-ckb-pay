# 通过 CCC 接入 Pay

[English](README.md)

按[仓库说明](../README.zh-CN.md)准备本地 TypeScript 包。钱包、网站或卖家可以直接分享订单 outpoint 和报价。SDK 使用 CCC signer 和 client，不包含钱包密钥、网页、撮合或后台进程。接入方自行选定可信的网络配置、报价与收件人。不可从订单链接导入部署信息。

## 直付流程

1. 读取[网络配置](../tools/deliver/README.zh-CN.md)，用 `networkClient(profile)` 创建钱包使用的 client。通过异步函数 `walletGenesis` 独立读取钱包当前的 Bitcoin 网络。地址前缀无法区分各条测试链，无法判断时停止。配置里未登记部署时只能诊断网络。
2. 构造 `Draft` 和 `Quote`。金额用 bigint，分别以聪和 shannon 计。卖家用压缩公钥对应的 Bitcoin OmniLock 和原生 SegWit 地址。收款请求的付款人哈希全零，收件和取回都用卖家 lock，双方核对备注。买卖订单指定买家 P2WPKH 哈希，核对具体 Spore、CKB 最低净收或 xUDT 类型与数量。模式 1 在付款时承诺买家指定的收件 lock。依次调用 `prepareOrder(session, draft, quote, source)` 和 `submit(signer.client, signed)`，记下第 0 号输出的 outpoint。
3. 钱包提供可用 UTXO 和完整前序交易。用持久存储保存收款指令。签名前展示金额、收件人、选币、手续费、找零、期限和三条取回条件。SPV 停更过久或到达兜底时间时，卖家可取回未交付的资产，买家已付 BTC 不退。

```ts
import * as pay from "@btc-ckb/pay"

const btc = new pay.Esplora(profile)
const session = { profile, signer, walletGenesis, btc }
const request = { ...session, point, quote, funds, fee, storage, confirmed: false }
const review = await pay.reviewPayment(request)
// 展示 review.checks 和 review.plan.instruction。第 10 项等待用户确认。
if (approved) {
  const record = await pay.pay({ ...request, confirmed: true })
  const job = pay.relayJob(review.plan, record.txid, feeShannons)
  // 用户同意后可交给独立的代交工具。
}
```

4. 重新打开时调用 `recover(profile, client, btc, point, storage, recipient)`，核对生成区块、已确认的 CKB 花费、包含交易池的付款历史和原输入去向。即使广播超时，本机已记下的交易 ID 也会阻止重复付款。查清替换和冲突后再处理记录。模式 1 导出时保留完整收件 lock。请求已收回时要另查 BTC。只查 CKB 回执用 `receipt(client, order)`。
5. 用已匹配的付款 ID 调用 `deliveryState`，再调用 `prepareDelivery(profile, client, btc, point, txid, feeShannons, recipient)`。健康检查核对取证服务、位置、深度和实例，无法担保将来能取到证明。CKB 执行 lock 时验证包含证明。Client 轮换后重新构造。取回用 `reclaimState` 和 `prepareReclaim` 查看等待、停更和兜底条件。用 `submit` 在 CKB 上预执行并广播，另查确认结果。
6. 页面关闭后停止执行，买家可以回来继续，也可以让独立的[代交工具](../tools/deliver/README.zh-CN.md)持任务重试。无需部署 Pay 服务器，仍要有能查历史的 CKB 节点、Bitcoin Esplora 和指定的证明服务。网页接入时需检查跨域访问和服务可用性。

包从本地源码构建，未发布。离线测试使用注入的客户端和临时生成的密钥。在仓库根目录运行 `node pay-sdk/scripts-network.mjs deployments/testnet.json` 可只读核对真实网络和高度。具名钱包签名、部署后的订单全流程和真实 Spore 转移还需联调。
