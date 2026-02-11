# Task 6: 数据库列名修复完成

## 问题描述

iam-tenant 服务启动后，清理任务报错：
```
Failed to run periodic cleanup error=Database error: Failed to find expired subscriptions: 
error returned from database: column "plan" does not exist
```

后续又发现：
```
Failed to run periodic cleanup error=Database error: Failed to find expired subscriptions: 
error returned from database: column "cancelled_at" does not exist
```

## 根本原因

数据库迁移文件 `20250206000001_align_column_names.sql` 将列名标准化为：
- `plan` → `plan_id` (更明确的命名)
- `cancelled_at` → `canceled_at` (美式拼写，一个 'l')

但代码中的 SQL 查询仍使用旧的列名。

## 修复内容

### 1. 修复 `plan` → `plan_id`

修改了以下文件中的所有 SQL 查询：

**services/iam-tenant/src/infrastructure/persistence/postgres_subscription_repository.rs**
- `find_by_id()`: `SELECT ... plan_id as plan ...`
- `find_by_tenant_id()`: `SELECT ... plan_id as plan ...`
- `find_expiring_soon()`: `SELECT ... plan_id as plan ...`
- `find_expired()`: `SELECT ... plan_id as plan ...`
- `list()`: `SELECT ... plan_id as plan ...`
- `save()`: `INSERT INTO ... plan_id ...`
- `update()`: `UPDATE ... SET plan_id = ...`
- 动态查询条件: `AND plan_id = $n`

**services/iam-tenant/src/infrastructure/persistence/tx_repositories.rs**
- `find_by_tenant_id()`: `SELECT ... plan_id as plan ...`
- `save()`: `INSERT INTO ... plan_id ...`
- `update()`: `UPDATE ... SET plan_id = ...`

### 2. 修复 `cancelled_at` → `canceled_at`

修改了以下文件中的所有 SQL 查询和结构体：

**postgres_subscription_repository.rs**
- 所有 SELECT 查询: `cancelled_at` → `canceled_at`
- INSERT 查询: `cancelled_at` → `canceled_at`
- UPDATE 查询: `cancelled_at` → `canceled_at`
- `SubscriptionRow` 结构体字段: `cancelled_at` → `canceled_at`
- `TryFrom` 实现: `row.cancelled_at` → `row.canceled_at`

**tx_repositories.rs**
- 所有 SELECT 查询: `cancelled_at` → `canceled_at`
- INSERT 查询: `cancelled_at` → `canceled_at`
- UPDATE 查询: `cancelled_at` → `canceled_at`
- `SubscriptionRow` 结构体字段: `cancelled_at` → `canceled_at`
- `TryFrom` 实现: `row.cancelled_at` → `row.canceled_at`

## 技术细节

### 使用别名保持兼容性

为了避免修改 Rust 结构体字段名，使用 SQL 别名：
```sql
SELECT plan_id as plan, canceled_at, ...
FROM subscriptions
```

这样：
- 数据库使用标准化的列名 `plan_id`, `canceled_at`
- Rust 代码中的 `SubscriptionRow` 结构体保持不变
- `sqlx::FromRow` 自动映射别名到结构体字段

### 修复的查询方法

1. **读取操作** (8 处)
   - `find_by_id()`
   - `find_by_tenant_id()` (2 个文件)
   - `find_expiring_soon()`
   - `find_expired()`
   - `list()`

2. **写入操作** (4 处)
   - `save()` (2 个文件)
   - `update()` (2 个文件)

3. **动态查询** (2 处)
   - `list()` 中的 WHERE 条件
   - `list()` 中的 COUNT 查询

## 验证结果

### 编译成功
```bash
cargo build -p iam-tenant --release
# ✅ Finished `release` profile [optimized] target(s) in 34.13s
```

### 服务启动成功
```bash
RUST_LOG=info ./target/release/iam-tenant
```

日志显示：
- ✅ PostgreSQL 连接池创建成功
- ✅ Redis 连接创建成功
- ✅ Kafka SASL 认证成功
- ✅ ClickHouse 连接池创建成功
- ✅ Etcd 客户端创建成功
- ✅ 清理任务启动成功
- ✅ **没有数据库列名错误**

### 健康检查通过
```bash
curl http://localhost:51053/health
# {"status":"healthy","checks":[
#   {"name":"postgres","status":"healthy"},
#   {"name":"redis","status":"healthy"},
#   {"name":"kafka","status":"healthy"},
#   {"name":"clickhouse","status":"healthy"},
#   {"name":"etcd","status":"healthy"}
# ]}
```

## 经验教训

### 1. 数据库迁移与代码同步
- 数据库迁移修改列名后，必须同步更新所有 SQL 查询
- 使用 `grep` 搜索所有使用旧列名的地方
- 考虑使用 sqlx 的编译时检查 (`sqlx::query!` 宏)

### 2. 命名规范
- 外键列使用 `_id` 后缀更清晰 (`plan_id` 而非 `plan`)
- 统一使用美式拼写 (`canceled` 而非 `cancelled`)
- 在迁移文件中明确说明命名变更原因

### 3. 测试策略
- 数据库相关的修改应该有集成测试覆盖
- 启动服务后观察后台任务日志
- 使用健康检查端点验证所有依赖

### 4. SQL 别名技巧
- 使用 `column_name as alias` 可以在不修改 Rust 代码的情况下适配数据库变更
- 适合渐进式迁移场景

## 相关文件

### 修改的文件
- `services/iam-tenant/src/infrastructure/persistence/postgres_subscription_repository.rs`
- `services/iam-tenant/src/infrastructure/persistence/tx_repositories.rs`

### 参考的迁移文件
- `services/iam-tenant/migrations/20250101000004_create_subscriptions.sql` (原始表定义)
- `services/iam-tenant/migrations/20250206000001_align_column_names.sql` (列名标准化)

## 下一步

- [x] 修复所有数据库列名不匹配问题
- [x] 验证服务启动无错误
- [x] 验证健康检查通过
- [ ] 考虑添加集成测试覆盖 subscription repository
- [ ] 考虑使用 `sqlx::query!` 宏进行编译时 SQL 检查

## 总结

成功修复了 iam-tenant 服务中的数据库列名不匹配问题。通过系统地搜索和替换所有使用旧列名的 SQL 查询，确保了代码与数据库 schema 的一致性。服务现在可以正常启动，所有后台任务（清理任务、Outbox 处理器）都运行正常，没有数据库错误。
