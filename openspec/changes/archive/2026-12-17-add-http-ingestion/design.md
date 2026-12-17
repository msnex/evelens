# Design

## Context

动机与范围见 [proposal.md](./proposal.md)，行为要求见 [specs/http-ingestion/spec.md](./specs/http-ingestion/spec.md)。当前 `evelog` 的链路是：EVE JSON 经 `EveJsonSchema` 反序列化，alert 事件由 `EveAlertSchema::try_from` 展平为行结构，再经 `EventWriter` 的 `BatchWriter` 批量写入 `eve_alert_log`。`EventWriter` 中已经为 HTTP 预留了注释形式的分支，但事件路由、表结构和行结构都尚未实现。

约束：

- 字段定义以 `docs/schemas/eve_http.md` 和其中的 Eve Header 引用为准。
- `eve_http_log` 不包含 `icmp_type`、`icmp_code`；`xff` 只从 `http.xff` 读取，不取顶层 `xff`。
- 沿用现有 `evelog` 的批量写入、建表执行方式和错误处理。
- 不提供已有表迁移、查询 API、前端、导出，也不按事务合并或去重。

## Goals / Non-Goals

**Goals:**

- 为 HTTP 事件新增独立的解析行结构、建表 SQL 和模块，并接入现有事件路由与批量写入。
- 新建的 `eve_http_log` 表与文档字段一致，明确列类型、默认值、分区、排序键和 TTL。
- HTTP 字段映射、缺省值和原始数据保存行为通过真实 Valkey 数据验证。

**Non-Goals:**

- 不修改 `eve_alert_log` 的解析、表结构或写入行为。
- 不新增 `ALTER TABLE`、回填、数据修复或去重逻辑。
- 不为 `eve_http_log` 新增跳数索引，不调整既有索引策略。
- 不实现 HTTP 查询接口、前端页面或导出。
- 不在仓库中新增单元测试或测试辅助代码。

## Decisions

### 1. 新增独立的 `eve_http` 模块和行结构

在 `crates/eveschema/src/clickhouse/eve_http.rs` 中新增：

- `EVE_HTTP_SCHEMA_CREATE_SQL` 常量；
- `EveHttpSchema` 行结构（`clickhouse::Row`）；
- `EveHttpSchemaError` 与 `TryFrom<EveJsonSchema>` 转换实现。

并在 `crates/eveschema/src/clickhouse.rs` 注册 `pub mod eve_http;`。

理由：`eve_alert_log` 与 `eve_http_log` 的字段集合不同，独立模块和行类型可以沿用 alert 的代码组织方式，避免把 HTTP 特有条件塞进 alert 转换。备选方案是复用 `EveAlertSchema` 或增加一个通用行结构，但前者会带入 alert 专属字段，后者会改动现有 alert 的写入路径，均不采用。

### 2. 表结构按文档列定义，沿用 alert 表的存储约定

建表常量使用 `CREATE TABLE IF NOT EXISTS eve_http_log (...)`，列顺序为：

```text
id UUID,
timestamp DateTime64(6, 'UTC'),
flow_id UInt64,
in_iface LowCardinality(String),
host LowCardinality(String),
src_mac String,
dst_mac String,
vlan Array(UInt16),
src_ip String,
src_port UInt16,
dst_ip String,
dst_port UInt16,
proto LowCardinality(String),
pkt_src LowCardinality(String),
tx_id UInt64,
method LowCardinality(String),
url String,
protocol LowCardinality(String),
status UInt16,
xff String,
req_hdr String,
resp_hdr String,
req_body String,
resp_body String,
resp_line String
```

每列设置非 `Nullable` 的 `DEFAULT`：字符串为 `''`，数值为 `0`，`vlan` 为 `[]`，`tx_id` 为 `18446744073709551615`。表使用 `MergeTree`，执行 `PARTITION BY toStartOfMonth(timestamp)`，`ORDER BY (timestamp, src_ip, dst_ip)`，并设置 `TTL toDateTime(timestamp) + INTERVAL 180 DAY DELETE`。

理由：字段名和类型直接对应 `docs/schemas/eve_http.md` 的 DBField 与 Type；按月分区、时间优先排序键和 180 天 TTL 与 `eve_alert_log` 保持一致，避免引入新的运维约定。备选方案是按 `(timestamp, flow_id, tx_id)` 排序，更利于按事务查询，但当前没有查询需求，先按时间与两端 IP 的常见过滤方式选择。后续有明确查询模式时再单独调整排序键或增加跳数索引。

### 3. 行结构与解析字段

在 `crates/eveschema/src/eve.rs` 的 `Http` 结构中增加 `pub xff: Option<String>`，仅此一处；不修改顶层 `EveJsonSchema` 的 `xff` 相关结构（当前没有顶层 xff 字段，也不新增）。`Http` 其余字段保持现有的可选定义。

`EveHttpSchema` 的行字段与表列一一对应，Rust 字段类型为：`id: Uuid`、`timestamp: OffsetDateTime`、字符串列为 `String`、端口和 `status` 为 `u16`、`icmp` 相关字段不出现、`vlan: Vec<u16>`、`flow_id`/`tx_id` 为 `u64`。转换时：

- `id` 使用 `Uuid::now_v7()`；
- `timestamp` 使用现有的 `parse_eve_timestamp`，解析失败沿用 `InvalidTimestamp` 错误语义；
- `tx_id` 缺失使用 `TX_ID_MISSING`（`u64::MAX`）；
- `flow_id` 缺失写 0，`vlan` 缺失写空数组；
- 请求方法、URL、协议、状态、请求/响应头、请求/响应正文、响应行按文档映射到对应列，缺失写空字符串或 0；
- `http` 对象缺失时，HTTP 列全部使用默认值，仍构造一行；
- `xff` 只取 `http.xff`，缺失写空字符串，顶层 `xff` 不读取。

理由：复用 `parse_eve_timestamp` 和 `TX_ID_MISSING` 能保持与告警一致的时间解析和缺失标识；`Option` 只在 schema 标记为可选时使用，缺失值在转换时落为非 `Nullable` 默认值，符合 `eve_alert_log` 的既有做法。

### 4. 原始字符串保存

`req_hdr`、`resp_hdr`、`req_body`、`resp_body` 按 EVE JSON 中的字符串原样写入，不执行 Base64 解码、截断或校验。文档中的 Base64 只是编码说明，alert 入库同样保留原始字符串。

备选方案是在入库前解码正文，但会改变原始数据、增加解码失败分支，并让新旧表语义不一致，因此不采用。

### 5. 事件路由和批量写入

在 `evelog/src/source/event.rs` 的 `process_eve` 中匹配 `event_type == "http"`，构造 `EveHttpSchema` 并提交 `Event::Http`。在 `evelog/src/database/clickhouse.rs` 中：

- `Event` 枚举增加 `Http(EveHttpSchema)`；
- `EventWriter` 增加 `http: BatchWriter<EveHttpSchema>`，表名为 `eve_http_log`，复用 `cfg.batch_size`；
- `write`、`flush`、`end` 同时处理 `http`；
- `create_tables` 执行 `EVE_HTTP_SCHEMA_CREATE_SQL`。

理由：直接复用现有 `BatchWriter` 的批量提交、定时 flush 和失败重置逻辑，不新增线程或队列。每条 HTTP 事件独立写入，不在 `evelog` 内按 `flow_id`/`tx_id` 聚合并更新行；MergeTree 是追加式存储，事务合并需要额外状态和去重策略，超出本次范围。

### 6. 不迁移已有表

建表继续使用 `CREATE TABLE IF NOT EXISTS`，不执行 `ALTER TABLE`。新建表时才应用完整结构；已存在的 `eve_http_log` 表不会被采集流程修改。

### 7. 不写代码内测试，使用 Valkey 实际数据验证

不在仓库中新增 Rust 单元测试或测试辅助代码。实现完成后使用本地运行的 Valkey 和 ClickHouse 做一次真实写入闭环：

- 构造覆盖完整字段、缺失可选字段、`http.xff` 与顶层 `xff` 并存、Base64 正文的 `event_type=http` EVE JSON，并附带一条非 `http` 事件用于确认不会写入 HTTP 表；
- 使用独立的 Valkey key（例如 `eve_http_verify`）和临时配置验证：复制 `evelog/evelog.toml` 并只修改 `eve.redis.key`，临时配置不提交，避免消费 `suricata` 队列中已有的 118 条告警；
- 通过 `valkey-cli` 将事件 `RPUSH` 到验证 key，启动 `evelog -c <临时配置>`，等待超过 `clickhouse.flush_interval_ms` 后发送 SIGINT 触发 flush；
- 查询 `eve_http_log` 校验行数、字段映射、缺省值、`xff` 只取 `http.xff`、正文和头部原样保存，并用 `DESCRIBE TABLE` 确认不存在 `icmp_type`/`icmp_code`；
- 完成后清理临时配置、Valkey 验证 key 以及带唯一标识的验证行。

理由：该流程同时覆盖 EVE 反序列化、ClickHouse 行结构序列化、建表兼容性、批量提交与 flush，且不向仓库引入测试代码。

## Risks / Trade-offs

- 请求/响应头和正文体积可能较大，增加存储与写入量 → 保留按月分区和 180 天 TTL，并将它们作为大字段普通 `String` 存储；如后续容量成为问题，再单独评估截断或压缩策略。
- 同一事务可能产生多条 HTTP 事件，表中会有多行 → 通过 `flow_id`/`tx_id` 关联；本次明确不做合并或去重，查询方需自行处理。
- 排序键 `(timestamp, src_ip, dst_ip)` 对按 `flow_id` 精确查询帮助有限 → 当前没有查询接口，后续按查询模式调整排序键或补充跳数索引。
- 真实 Suricata HTTP 事件可能把 `xff` 放在顶层，本方案只读 `http.xff`，此时 `xff` 列为空 → 这是明确约定，不再回退到顶层字段。
- 已存在且结构与新 DDL 不一致的 `eve_http_log` 表会导致写入失败 → 按不迁移约定，需要手动重建该表。
 - 不新增代码内测试，字段映射回归依赖真实 Valkey 验证 → 每次实现变更按 tasks 4.1 重跑闭环并记录查询结果。

## Migration Plan

无数据迁移。部署新版本后，`evelog` 启动时执行 `CREATE TABLE IF NOT EXISTS eve_http_log`，只影响新建的表。若要回滚，恢复旧版本代码即可，已创建的 `eve_http_log` 表不会影响 alert 链路；需要清理时手动删除该表。
