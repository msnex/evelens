# Design

## Context

动机与范围见 [proposal.md](./proposal.md)。当前链路为：Suricata EVE JSON 经 `EveJsonSchema` 反序列化，再由 `EveAlertSchema::try_from` 展平为 ClickHouse 行结构，最后由 `evelog` 批量写入 `eve_alert_log`。表结构由 `EVE_ALERT_SCHEMA_CREATE_SQL` 常量定义，启动时执行一次 `CREATE TABLE IF NOT EXISTS`。

约束：

- 字段定义以 `docs/schemas/eve_alert.md` 为准：`payload` 是可选 Base64 字符串，`alert.matched` 是可选对象数组。
- 项目使用 ClickHouse 26.8、`clickhouse` crate 0.15.3 与 serde。
- 本次不考虑向前兼容和已有数据迁移。
- 不改动 API、前端、查询和导出。

## Goals / Non-Goals

**Goals:**

- 解析 EVE 告警中的 `payload` 与 `alert.matched`，并构造对应的 ClickHouse 行数据。
- 新建的 `eve_alert_log` 表包含与文档一致的两个列，类型和默认值明确。
- 将改动限制在 `crates/eveschema` 内，保持现有写入链路不变。

**Non-Goals:**

- 不提供 `ALTER TABLE`，不为已有表新增列或回填数据。
- 不新增或调整排序键、跳数索引、TTL。
- 不对 `payload` 做 Base64 解码，也不做内容校验或截断。
- 不新增 ClickHouse 读取逻辑、API、前端或导出功能。

## Decisions

### 1. `matched` 使用 `Array(Tuple(...))`

```sql
matched Array(Tuple(
    LowCardinality(String),
    Array(LowCardinality(String)),
    UInt64,
    UInt32,
    String
)) DEFAULT []
```

理由：

- 一个匹配片段对应一个元组，字段天然成组，不需要像并行数组或 `Nested` 那样在 Rust 侧维护多个等长 `Vec`。
- `matched` 对应文档中的单个 DB 字段，同时保留内部字段的结构化类型；相比用 `String` 存 JSON，后续可以直接用 SQL 访问匹配片段字段。
- 已知固定结构，使用类型化列符合 ClickHouse 最佳实践 `schema-types-native-types`；缺失值用默认值而非 `Nullable`，符合 `schema-types-avoid-nullable`。
- Tuple 元素不使用字段名，按 `buffer`、`transforms`、`offset`、`length`、`data` 的顺序位置对应。原因：ClickHouse 26.8 的 `DESCRIBE` 会把命名 Tuple 类型格式化为多行，而 `clickhouse` 0.15.3 使用的 `clickhouse-types` 0.1.4 只能解析单行、无名字段的 Tuple，遇到 `Tuple(buffer LowCardinality(String), ...)` 会报 `Unknown data type`，导致写入前的元数据查询失败。

备选方案：

- `Nested(...)`：ClickHouse 会拆成子列，语义可行，但 Rust 中需要多组数组并保证长度一致。
- 平行数组列（`matched_buffer` 等）：查询直观，但会把一个字段拆成多个列，且与文档的 `matched` 字段不对应。
- `String` 存 JSON：实现最简单，但对 ClickHouse 不透明，后续查询需要解析 JSON。
- 命名字段 Tuple 并关闭客户端插入校验：可保留字段名，但需要在 `evelog` 关闭整个 Client 的插入校验，影响所有表的写入保护，因此不采用。

### 2. 低基数字符串使用 `LowCardinality(String)`

`matched.buffer` 与 `matched.transforms` 的元素类型使用 `LowCardinality(String)`；`data` 与顶层 `payload` 保持普通 `String`。ClickHouse 26.8 支持在 `Array`/`Tuple` 内使用 `LowCardinality`，`clickhouse` crate 的 RowBinary 写入会将该包装视为其内部字符串类型，因此 Rust 侧字段仍为 `String` / `Vec<String>`。

### 3. 解析结构与行结构的字段映射

EVE 解析结构保持文档约定：只有 schema 标记为可选（yes）的字段才使用 `Option`。

```rust
pub struct EveJsonSchema {
    // ...
    pub payload: Option<String>,
}

pub struct Alert {
    // ...
    pub matched: Option<Vec<AlertMatched>>,
}

pub struct AlertMatched {
    pub buffer: Option<String>,
    pub transforms: Option<Vec<String>>,
    pub offset: u64,
    pub length: u32,
    pub data: String,
}
```

ClickHouse 行结构中：

```rust
pub payload: String,
pub matched: Vec<(String, Vec<String>, u64, u32, String)>,
```

元组按 DDL 顺序对应 `buffer`、`transforms`、`offset`、`length`、`data`。DDL 中的 Tuple 字段没有名字，后续 SQL 按位置访问。这里必须使用 Rust 元组而不是命名字段结构体：`clickhouse` crate 依赖 serde 序列化，带命名字段的结构体会被序列化为 map，而 ClickHouse `Tuple` 期望位置对应的 tuple/seq。

转换规则：

- `payload` 缺失或为 null → `""`；存在则原样字符串写入。
- `alert.matched` 缺失 → 空数组。
- `matched.buffer` 缺失 → `""`；`matched.transforms` 缺失 → `[]`。
- `offset`、`length`、`data` 按 schema 为必填；缺失或类型错误时沿用现有的 serde 解析失败行为，不额外兜底。

### 4. 表结构只改 `CREATE TABLE`

在 `EVE_ALERT_SCHEMA_CREATE_SQL` 的 `xff` 列之后加入 `payload String DEFAULT ''` 与上述 `matched` 列。沿用 `CREATE TABLE IF NOT EXISTS`，不新增 `ALTER TABLE`，也不修改 `evelog` 的建表和写入流程。

### 5. 仅修改 `eveschema`

`evelog` 只依赖 `EveAlertSchema` 和建表常量，字段变更后无需修改；`console` 和 `web` 不读取新列，也不做变更。

## Risks / Trade-offs

- 已有表缺少新列导致写入失败 → 已明确接受：不提供迁移，需要新列的环境按新 DDL 重建表。
- ClickHouse 元组按位置映射，Rust 元组顺序与 DDL 顺序可能漂移 → 转换代码和 DDL 必须按 `buffer`、`transforms`、`offset`、`length`、`data` 的顺序保持一致；DDL 保持无名字段 Tuple，避免再次触发 `DESCRIBE` 类型解析失败。
- `LowCardinality` 在嵌套结构中的存储收益取决于数据分布 → 这是明确要求且类型受支持，不影响正确性。
- `payload` 体积较大，可能增加存储和写入量 → 现有表按月分区、180 天 TTL 和列压缩继续生效，本次不调整。

## Migration Plan

无数据迁移。部署时只影响之后新建的表；已有 `eve_alert_log` 表保持不变。需要新列时手动重建表；如果已有表的 `matched` 是用命名字段 Tuple 创建的，也需要按新 DDL 重建。回滚时恢复旧的解析结构和建表语句即可；新列中的数据按无迁移约定不单独处理。
