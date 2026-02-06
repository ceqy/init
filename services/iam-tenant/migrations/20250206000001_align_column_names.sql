-- 对齐 SQL 列名与 Rust Repository 查询列名

-- ========== subscriptions 表 ==========

-- 1. 重命名 plan → plan_id
ALTER TABLE subscriptions RENAME COLUMN plan TO plan_id;

-- 2. 重命名 cancelled_at → canceled_at (美式拼写)
ALTER TABLE subscriptions RENAME COLUMN cancelled_at TO canceled_at;

-- 3. 更新 status CHECK 约束：添加 CANCELED、EXPIRED，保留 TRIAL
ALTER TABLE subscriptions DROP CONSTRAINT IF EXISTS ck_subscriptions_status;
ALTER TABLE subscriptions ADD CONSTRAINT ck_subscriptions_status
    CHECK (status IN ('ACTIVE', 'PAST_DUE', 'CANCELED', 'EXPIRED', 'TRIAL'));

-- 4. 更新 plan CHECK 约束（列已重命名为 plan_id）
ALTER TABLE subscriptions DROP CONSTRAINT IF EXISTS ck_subscriptions_plan;
ALTER TABLE subscriptions ADD CONSTRAINT ck_subscriptions_plan_id
    CHECK (plan_id IN ('Free', 'Growth', 'Pro', 'Enterprise'));

-- 5. 迁移现有数据：CANCELLED → CANCELED
UPDATE subscriptions SET status = 'CANCELED' WHERE status = 'CANCELLED';

-- 6. 更新索引（plan → plan_id）
DROP INDEX IF EXISTS idx_subscriptions_plan;
CREATE INDEX idx_subscriptions_plan_id ON subscriptions(plan_id);

-- ========== tenant_quotas 表 ==========

-- 1. 重命名 quota_limit → limit_value
ALTER TABLE tenant_quotas RENAME COLUMN quota_limit TO limit_value;

-- 2. 重命名 reset_interval → reset_period
ALTER TABLE tenant_quotas RENAME COLUMN reset_interval TO reset_period;

-- 3. 更新 reset_period CHECK 约束：使用 PascalCase
ALTER TABLE tenant_quotas DROP CONSTRAINT IF EXISTS ck_tenant_quotas_reset_interval;
ALTER TABLE tenant_quotas ADD CONSTRAINT ck_tenant_quotas_reset_period
    CHECK (reset_period IS NULL OR reset_period IN ('Daily', 'Weekly', 'Monthly'));

-- 4. 更新 limit CHECK 约束（列已重命名为 limit_value）
ALTER TABLE tenant_quotas DROP CONSTRAINT IF EXISTS ck_tenant_quotas_limit;
ALTER TABLE tenant_quotas ADD CONSTRAINT ck_tenant_quotas_limit_value CHECK (limit_value > 0);

-- 5. 迁移现有数据：大写 → PascalCase
UPDATE tenant_quotas SET reset_period = 'Daily' WHERE reset_period = 'DAILY';
UPDATE tenant_quotas SET reset_period = 'Weekly' WHERE reset_period = 'WEEKLY';
UPDATE tenant_quotas SET reset_period = 'Monthly' WHERE reset_period = 'MONTHLY';
-- NEVER 不再是有效值，设为 NULL
UPDATE tenant_quotas SET reset_period = NULL WHERE reset_period = 'NEVER';
