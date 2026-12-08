# 无需私钥的代交工具

在仓库根目录运行。只使用可信的网络配置。仓库内三份配置均可只读查链，尚未登记 Pay 合约。

```sh
make e2e PROFILE=deployments/testnet.json
make e2e PROFILE=deployments/testnet4.json
make e2e PROFILE=deployments/mainnet.json
cargo run --locked --offline -p pay-deliver -- prepare build/network.json build/job.json
```

把选中的配置复制到本地 `build/` 下，按已核实的部署记录填写 `deployment`。需要支持索引与历史交易的 CKB RPC、Bitcoin Esplora 接口和对应实例的取证服务。两个创世区块哈希确定网络。钱包所在的网络要独立核对。单改端点无法换链。

每次部署分别登记 `version: 0`、订单代码 `order`、可选的 `htlc`、`omni`、`spore`、`xudt` 代码和 `spv`。后者含 `typeHash`、完整 CKB RPC 格式的 type `script` 和 `proofRpc`。代码记录含 `codeHash`、`hashType` 和 CKB RPC 格式的 `cellDep`，其中注明 outpoint 与 dep type。旧部署保留在 `previous`。已有订单按 code hash、hash type 和原 SPV 哈希查找，不替换为新实例。代交工具核对节点所在网络，配置发布方的身份须另行确认。

任务用 JSON 描述。`order` 是 CKB RPC 格式的 outpoint，含 `tx_hash` 和十六进制 `index`。`bitcoinTxid` 是不带前缀的显示用 txid，`payVout` 是从零起算的付款输出序号，`feeShannons` 是十进制字符串。限定付款人时提供 `authVin`，付款时指定收件人还须提供完整 RPC 格式的 `recipientLock`。SDK 可导出这些输入。无需私钥。

- `prepare` 核对存活订单、生成区块头和付款。需要时取前序交易，凭存活 Client 核验包含证明，打印无签名 CKB 交货交易，不广播。
- `submit` 完成相同检查后提交一次 CKB 交易。提交后仍须等确认。
- `watch` 每 30 秒重试，遇 Client 轮换会重取，直到确认付款晚到或查到订单消费记录。持续的服务或配置错误会写入标准错误。按 Ctrl+C 停止。任务只跟踪指定 txid，交易被替换时需更新。
- `receipt` 的输入文件只放订单 outpoint。在已确认的消费交易里查找对应输入。已收回不代表没付 BTC。索引不可用时返回错误。

提交和监看模式可以消费配置所指网络上的真实订单。请用测试币验证。手续费仅从订单允许的额度中扣取，另加补费输入需要钱包配合。错过取回窗口后，直付的 BTC 仍然不可撤销。
