# Tasks

## 1. EVE 解析字段

- [x] 1.1 在 `crates/eveschema/src/eve.rs` 中为 `EveJsonSchema` 增加 `payload: Option<String>`，为 `Alert` 增加 `matched: Option<Vec<AlertMatched>>`，并新增 `AlertMatched` 结构（`buffer`、`transforms` 可选，`offset`、`length`、`data` 必填）；用 `cargo check -p eveschema` 编译通过。

## 2. ClickHouse 表结构与行映射

- [x] 2.1 在 `crates/eveschema/src/clickhouse/eve_alert.rs` 的 `EVE_ALERT_SCHEMA_CREATE_SQL` 中 `xff` 列之后加入 `payload String DEFAULT ''` 与 `matched Array(Tuple(LowCardinality(String), Array(LowCardinality(String)), UInt64, UInt32, String)) DEFAULT []`（按 `buffer`/`transforms`/`offset`/`length`/`data` 顺序位置对应，不使用元组字段名）；检查建表 SQL 包含这两个定义且不包含命名 Tuple 与 `ALTER TABLE`。
- [x] 2.2 在 `EveAlertSchema` 中增加 `payload: String` 与 `matched: Vec<(String, Vec<String>, u64, u32, String)>`，并在 `TryFrom<EveJsonSchema>` 中按 `buffer`、`transforms`、`offset`、`length`、`data` 顺序转换为无名 Tuple 的对应位置，缺失值使用 `''`/`[]`。

## 3. 集成验证

- [x] 3.1 运行 `cargo test --workspace --all-targets` 与 `cargo clippy --workspace --all-targets`，确认全部通过。
- [x] 3.2 运行 `git diff --stat` 与 `git status --short`，确认功能改动只涉及 `crates/eveschema/src/eve.rs` 和 `crates/eveschema/src/clickhouse/eve_alert.rs`，未改动 `evelog`、`console`、`web`，且未新增迁移或 `ALTER` 逻辑。

## Workflow follow-up

- 实现并验证通过后，按需要归档该 change。
