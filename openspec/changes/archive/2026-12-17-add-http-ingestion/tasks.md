# Tasks

## 1. EVE 解析字段

- [x] 1.1 在 `crates/eveschema/src/eve.rs` 的 `Http` 结构中增加 `pub xff: Option<String>`，不新增顶层 `xff` 字段；用 `cargo check -p eveschema` 验证编译通过。

## 2. ClickHouse 表结构与行结构

- [x] 2.1 新增 `crates/eveschema/src/clickhouse/eve_http.rs`，定义 `EVE_HTTP_SCHEMA_CREATE_SQL`：包含设计中的公共列和 HTTP 列、为各列设置非 `Nullable` 默认值、不含 `icmp_type`/`icmp_code`，引擎为 `MergeTree`，按月分区，`ORDER BY (timestamp, src_ip, dst_ip)`，TTL 为 180 天，并使用 `CREATE TABLE IF NOT EXISTS`；在 `crates/eveschema/src/clickhouse.rs` 注册 `pub mod eve_http;`；用 `cargo check -p eveschema` 验证编译通过。
- [x] 2.2 在 `crates/eveschema/src/clickhouse/eve_http.rs` 中定义 `EveHttpSchema`、`EveHttpSchemaError` 和 `TryFrom<EveJsonSchema>`：使用 `Uuid::now_v7()`、`parse_eve_timestamp`、`TX_ID_MISSING`，按文档映射全部字段，缺失值写空字符串/0，`xff` 只取 `http.xff`，头部和正文原样保存；用 `cargo check -p eveschema` 验证编译通过。

## 3. 事件路由与批量写入

- [x] 3.1 在 `evelog/src/source/event.rs` 的 `process_eve` 中匹配 `event_type == "http"`，构造 `EveHttpSchema` 并提交 `Event::Http`，保持 alert 分支不变；用 `cargo check -p evelog` 验证编译通过。
- [x] 3.2 在 `evelog/src/database/clickhouse.rs` 中增加 `Event::Http(EveHttpSchema)`、`EventWriter::http`（表名 `eve_http_log`，复用 `cfg.batch_size`），在 `write`/`flush`/`end` 中处理 HTTP，并在 `create_tables` 中执行 `EVE_HTTP_SCHEMA_CREATE_SQL`；用 `cargo check -p evelog` 验证编译通过，且确认没有新增 `ALTER TABLE`。

## 4. 集成验证

- [x] 4.1 用真实 Valkey 数据跑通写入闭环：构造覆盖完整字段、缺失可选字段、`http.xff` 与顶层 `xff` 并存、Base64 正文的 `event_type=http` EVE JSON，以及一条非 `http` 事件；用独立 key（如 `eve_http_verify`）和临时配置（复制 `evelog/evelog.toml` 仅修改 `eve.redis.key`，不提交）将事件 `RPUSH` 入队；启动 `cargo run -p evelog -- -c <临时配置>`，等待超过 `flush_interval_ms` 后发送 SIGINT；通过 ClickHouse 查询 `eve_http_log` 校验行数、字段映射、缺省值、`xff` 只取 `http.xff`、正文和头部原样保存，用 `DESCRIBE TABLE` 确认无 `icmp_type`/`icmp_code`，并确认非 `http` 事件未写入；完成后清理临时配置、Valkey 验证 key 和带唯一标识的验证行。
- [x] 4.2 运行 `cargo test --workspace --all-targets` 与 `cargo clippy --workspace --all-targets`，确认全部通过；确认仓库未新增单元测试或测试辅助代码。
- [x] 4.3 运行 `git diff --stat` 与 `git status --short`，确认功能改动只涉及 `crates/eveschema/src/eve.rs`、`crates/eveschema/src/clickhouse.rs`、新增的 `crates/eveschema/src/clickhouse/eve_http.rs`、`evelog/src/source/event.rs` 和 `evelog/src/database/clickhouse.rs`，未改动 `console`、`web`，未新增测试代码，且没有迁移或 `ALTER TABLE` 逻辑。

## Workflow follow-up

- 实现并验证通过后，按需要归档该 change。
