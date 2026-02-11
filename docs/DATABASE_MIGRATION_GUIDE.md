# 数据库迁移指南

## 问题：Vault 环境下如何运行迁移？

### 核心矛盾

```
服务运行时 → 从 Vault 读取配置 ✅
迁移工具   → sqlx CLI 不支持 Vault ❌
```

---

## 解决方案：三层配置优先级

```
环境变量 > Vault > 本地配置文件
```

### 优先级说明

1. **环境变量**（最高优先级）
   - 用于：CI/CD、迁移脚本、临时覆盖
   - 示例：`DATABASE_URL=postgres://...`

2. **Vault**（生产环境）
   - 用于：服务运行时配置
   - 路径：`services/{env}/{service}/database`

3. **本地配置文件**（开发环境）
   - 用于：本地开发、文档参考
   - 文件：`services/{service}/config/default.toml`

---

## 使用方法

### 方法 1：使用迁移脚本（推荐）

```bash
# 自动从 Vault 或配置文件读取
./scripts/migrate-database.sh mdm-material run

# 查看迁移状态
./scripts/migrate-database.sh mdm-material info

# 回滚最后一次迁移
./scripts/migrate-database.sh mdm-material revert
```

**脚本会自动：**
1. 检查 `DATABASE_URL` 环境变量
2. 如果没有，从 Vault 读取
3. 如果 Vault 不可用，从本地配置文件读取

---

### 方法 2：手动指定数据库 URL

```bash
# 直接指定数据库连接
DATABASE_URL=postgres://postgres:postgres@localhost:5432/erp \
  ./scripts/migrate-database.sh mdm-material run

# 或者使用 sqlx 直接运行
cd services/mdm-material
DATABASE_URL=postgres://postgres:postgres@localhost:5432/erp \
  sqlx migrate run
```

---

### 方法 3：从 Vault 手动读取

```bash
# 1. 从 Vault 读取数据库 URL
export DATABASE_URL=$(vault kv get -field=url services/local/mdm-material/database)

# 2. 运行迁移
cd services/mdm-material
sqlx migrate run --database-url "$DATABASE_URL"
```

---

## 不同环境的使用场景

### 本地开发环境

```bash
# 场景 1：没有 Vault（使用本地配置）
unset VAULT_ADDR VAULT_TOKEN
./scripts/migrate-database.sh mdm-material run

# 场景 2：有 Vault（自动从 Vault 读取）
export VAULT_ADDR=http://10.0.0.10:10018
export VAULT_TOKEN=hvs.xxx
./scripts/migrate-database.sh mdm-material run

# 场景 3：临时覆盖（使用环境变量）
DATABASE_URL=postgres://test:test@localhost:5432/test_db \
  ./scripts/migrate-database.sh mdm-material run
```

---

### CI/CD 环境

```yaml
# GitHub Actions 示例
- name: Run database migrations
  env:
    DATABASE_URL: ${{ secrets.DATABASE_URL }}
  run: |
    ./scripts/migrate-database.sh mdm-material run
```

```yaml
# GitLab CI 示例
migrate:
  stage: deploy
  variables:
    DATABASE_URL: $DATABASE_URL_SECRET
  script:
    - ./scripts/migrate-database.sh mdm-material run
```

---

### 生产环境

```bash
# 方案 1：从 Vault 读取（推荐）
export VAULT_ADDR=https://vault.prod.example.com
export VAULT_ROLE_ID=xxx
export VAULT_SECRET_ID=xxx
export APP_ENV=production

./scripts/migrate-database.sh mdm-material run

# 方案 2：使用环境变量（更安全）
DATABASE_URL=$(vault kv get -field=url services/production/mdm-material/database) \
  ./scripts/migrate-database.sh mdm-material run
```

---

## 常见问题

### Q1: 迁移脚本找不到数据库 URL

**错误信息：**
```
❌ Failed to read database URL from Vault
   Path: services/local/mdm-material/database
```

**解决方案：**

```bash
# 选项 1：配置 Vault
vault kv put services/local/mdm-material/database \
  url=postgres://postgres:postgres@localhost:5432/erp

# 选项 2：使用环境变量
export DATABASE_URL=postgres://postgres:postgres@localhost:5432/erp
./scripts/migrate-database.sh mdm-material run

# 选项 3：确保本地配置文件存在
cat services/mdm-material/config/default.toml
```

---

### Q2: 为什么不直接用 sqlx migrate？

**可以！但需要手动指定数据库 URL：**

```bash
# 需要手动指定
cd services/mdm-material
sqlx migrate run --database-url postgres://...

# 使用脚本更方便（自动读取配置）
./scripts/migrate-database.sh mdm-material run
```

---

### Q3: 如何在不同环境使用不同数据库？

**使用环境变量覆盖：**

```bash
# 开发环境
DATABASE_URL=postgres://localhost:5432/dev_db \
  ./scripts/migrate-database.sh mdm-material run

# 测试环境
DATABASE_URL=postgres://test-db:5432/test_db \
  ./scripts/migrate-database.sh mdm-material run

# 生产环境（从 Vault 读取）
APP_ENV=production \
  ./scripts/migrate-database.sh mdm-material run
```

---

## 最佳实践

### 1. 开发环境

```bash
# 使用本地配置或 Vault
./scripts/migrate-database.sh mdm-material run
```

### 2. CI/CD 环境

```bash
# 使用环境变量（从 CI secrets）
DATABASE_URL=$CI_DATABASE_URL \
  ./scripts/migrate-database.sh mdm-material run
```

### 3. 生产环境

```bash
# 从 Vault 读取（最安全）
export VAULT_ADDR=https://vault.prod.example.com
export VAULT_ROLE_ID=$PROD_ROLE_ID
export VAULT_SECRET_ID=$PROD_SECRET_ID
export APP_ENV=production

./scripts/migrate-database.sh mdm-material run
```

---

## 配置优先级示例

假设有以下配置：

```bash
# 1. 本地配置文件
# services/mdm-material/config/default.toml
[database]
url = "postgres://localhost:5432/local_db"

# 2. Vault 配置
# services/local/mdm-material/database
url = "postgres://localhost:5432/vault_db"

# 3. 环境变量
export DATABASE_URL=postgres://localhost:5432/env_db
```

**实际使用的数据库：**
```
env_db  # 环境变量优先级最高
```

如果没有环境变量：
```
vault_db  # Vault 次之
```

如果 Vault 也没有：
```
local_db  # 本地配置文件最后
```

---

## 总结

**核心原则：**
1. ✅ 服务运行时优先使用 Vault
2. ✅ 迁移工具使用环境变量或脚本
3. ✅ 本地配置文件作为默认值和文档
4. ✅ 环境变量可以覆盖任何配置源

**推荐做法：**
- 开发环境：使用迁移脚本（自动选择配置源）
- CI/CD：使用环境变量（从 secrets 读取）
- 生产环境：从 Vault 读取（通过脚本）

**一句话：**
> 迁移工具不支持 Vault？没关系，用环境变量覆盖就行了！
