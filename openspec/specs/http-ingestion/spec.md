# http-ingestion Specification

## Purpose

将 Suricata EVE 的 HTTP 事件解析并写入 ClickHouse 表 `eve_http_log`，为后续 HTTP 会话查询与展示保留请求和响应原始数据。

## Requirements

### Requirement: 写入 HTTP 会话事件

系统 SHALL 对每个 `event_type` 为 `http` 的 EVE 事件向 `eve_http_log` 写入一行，同一事务的多条事件各自保存；非 `http` 事件不写入该表。

#### Scenario: 写入单条 HTTP 事件

- **WHEN** 收到 `event_type` 为 `http` 的 EVE 事件
- **THEN** `eve_http_log` 新增一行对应记录

#### Scenario: 同一事务的多条事件

- **WHEN** 收到多条 `flow_id` 和 `tx_id` 相同的 `http` 事件
- **THEN** 每条事件各自写入一行，不合并、不更新、不去重

#### Scenario: 非 HTTP 事件

- **WHEN** 收到 `event_type` 为 `alert` 或其他非 `http` 的事件
- **THEN** 该事件不写入 `eve_http_log`

### Requirement: 表公共字段与类型

系统 SHALL 在新建 `eve_http_log` 表时定义公共列：`id UUID`、`timestamp DateTime64(6, 'UTC')`、`flow_id UInt64`、`in_iface LowCardinality(String)`、`host LowCardinality(String)`、`src_mac String`、`dst_mac String`、`vlan Array(UInt16)`、`src_ip String`、`src_port UInt16`、`dst_ip String`、`dst_port UInt16`、`proto LowCardinality(String)`、`pkt_src LowCardinality(String)`、`tx_id UInt64`。

#### Scenario: 新建表包含公共列

- **WHEN** 在空数据库上初始化 ClickHouse 表结构
- **THEN** `eve_http_log` 包含上述公共列及对应类型

### Requirement: 表 HTTP 字段与类型

系统 SHALL 在新建 `eve_http_log` 表时定义 HTTP 列：`method LowCardinality(String)`、`url String`、`protocol LowCardinality(String)`、`status UInt16`、`xff String`、`req_hdr String`、`resp_hdr String`、`req_body String`、`resp_body String`、`resp_line String`。表中 SHALL NOT 包含 `icmp_type` 和 `icmp_code` 列。

#### Scenario: 新建表包含 HTTP 列

- **WHEN** 在空数据库上初始化 ClickHouse 表结构
- **THEN** `eve_http_log` 包含上述十个 HTTP 列及对应类型

#### Scenario: 不包含 ICMP 列

- **WHEN** 检查新建 `eve_http_log` 表的列
- **THEN** 表中不存在 `icmp_type` 和 `icmp_code`

### Requirement: 表引擎、分区、排序与 TTL

`eve_http_log` SHALL 使用 `MergeTree` 引擎，按 `toStartOfMonth(timestamp)` 分区，排序键为 `(timestamp, src_ip, dst_ip)`，并设置 `TTL toDateTime(timestamp) + INTERVAL 180 DAY DELETE`。

#### Scenario: 新建表使用指定存储设置

- **WHEN** 在空数据库上初始化 ClickHouse 表结构
- **THEN** `eve_http_log` 的表引擎为 `MergeTree`，分区表达式、排序键和 TTL 与上述定义一致

### Requirement: HTTP 字段映射

系统 SHALL 将 HTTP 字段映射为：`method` 取 `http.http_method`，`url` 取 `http.url`，`protocol` 取 `http.protocol`，`status` 取 `http.status`，`req_hdr` 取 `http.http_request_header`，`resp_hdr` 取 `http.http_response_header`，`req_body` 取 `http.http_request_body`，`resp_body` 取 `http.http_response_body`，`resp_line` 取 `http.http_response_line`。

#### Scenario: HTTP 字段完整

- **WHEN** 收到包含完整 `http` 对象的 HTTP 事件
- **THEN** 各列值与对应的 `http.*` 输入字段一致

### Requirement: 可选字段缺省值

当 `http` 对象或其中可选字段缺失时，系统 SHALL 为缺失字段写入空字符串、`status` 写 0，并仍写入一行；`tx_id` 缺失时写 `18446744073709551615`，`flow_id` 缺失时写 0，`vlan` 缺失时写空数组。所有列均不使用 `Nullable`。

#### Scenario: http 对象缺失

- **WHEN** 收到 `event_type` 为 `http` 但没有 `http` 对象的事件
- **THEN** 仍写入一行，HTTP 各列为空字符串或 0

#### Scenario: 可选字段缺失

- **WHEN** 事件中的 `http.url` 和 `http.status` 缺失
- **THEN** `url` 列为空字符串，`status` 列为 0

#### Scenario: tx_id 缺失

- **WHEN** 事件没有 `tx_id` 字段
- **THEN** `tx_id` 列为 `18446744073709551615`

### Requirement: 仅从 http.xff 读取 xff

系统 SHALL 只从 `http.xff` 获取 `xff` 字段并写入 `eve_http_log.xff`；事件顶层的 `xff` 即使存在也 SHALL NOT 被读取或写入。

#### Scenario: http.xff 存在

- **WHEN** 事件同时包含顶层 `xff` 和 `http.xff`
- **THEN** `xff` 列写入 `http.xff` 的值

#### Scenario: 只有顶层 xff

- **WHEN** 事件只有顶层 `xff` 而没有 `http.xff`
- **THEN** `xff` 列为空字符串

### Requirement: 原样保存头部与正文

系统 SHALL 将 `http.http_request_header`、`http.http_response_header`、`http.http_request_body`、`http.http_response_body` 原样写入对应列，不做 Base64 解码、截断或内容校验。

#### Scenario: 保存 Base64 正文

- **WHEN** 事件的 `http.http_request_body` 是 Base64 字符串
- **THEN** `req_body` 列保存与该字符串完全一致的值

#### Scenario: 保存头部

- **WHEN** HTTP 事件包含请求头和响应头字符串
- **THEN** `req_hdr` 与 `resp_hdr` 分别保存原始字符串

### Requirement: 不迁移已有表

此变更 SHALL NOT 为已存在的 `eve_http_log` 表执行 `ALTER TABLE` 或回填数据；新结构只出现在新建表时。

#### Scenario: 已有表保持不变

- **WHEN** 使用已存在的 `eve_http_log` 表启动采集
- **THEN** 采集流程不执行修改该表结构的操作

### Requirement: 不实现其他功能

此变更 SHALL 仅涉及建表和字段写入，不增加 HTTP 查询 API、筛选、排序键或索引调整、前端展示、导出，也不提供读取这些数据的对外界面。

#### Scenario: 不增加额外对外功能

- **WHEN** HTTP 事件已写入 ClickHouse
- **THEN** 系统不提供新的 HTTP 查询 API 或界面
