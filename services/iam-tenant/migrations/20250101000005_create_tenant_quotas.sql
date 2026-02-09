-- 创建租户配额表
CREATE TABLE IF NOT EXISTS tenant_quotas (
    -- 主键
    id UUID PRIMARY KEY,

    -- 关联
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,

    -- 配额键
    quota_key VARCHAR(100) NOT NULL,

    -- 限制与使用
    limit_value BIGINT NOT NULL,
    current_usage BIGINT NOT NULL DEFAULT 0,

    -- 重置策略
    reset_period VARCHAR(50), -- Daily, Weekly, Monthly
    last_reset_at TIMESTAMPTZ,

    -- 警告阈值
    warning_threshold INTEGER DEFAULT 80, -- 百分比
    critical_threshold INTEGER DEFAULT 90, -- 百分比

    -- 超额配置
    allow_overage BOOLEAN NOT NULL DEFAULT false,
    overage_rate DECIMAL(10, 4), -- 每单位超额费用

    -- 审计字段
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_by UUID,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_by UUID
);

-- 索引
CREATE INDEX idx_tenant_quotas_tenant_id ON tenant_quotas(tenant_id);
CREATE INDEX idx_tenant_quotas_quota_key ON tenant_quotas(quota_key);
CREATE UNIQUE INDEX idx_tenant_quotas_tenant_key ON tenant_quotas(tenant_id, quota_key);

-- 检查约束
ALTER TABLE tenant_quotas ADD CONSTRAINT ck_tenant_quotas_reset_period CHECK (reset_period IS NULL OR reset_period IN ('Daily', 'Weekly', 'Monthly'));
ALTER TABLE tenant_quotas ADD CONSTRAINT ck_tenant_quotas_usage CHECK (current_usage >= 0);
ALTER TABLE tenant_quotas ADD CONSTRAINT ck_tenant_quotas_limit CHECK (limit_value > 0);

-- 常见配额键的注释
COMMENT ON COLUMN tenant_quotas.quota_key IS 'Common keys: max_users, max_api_keys, max_storage_gb, max_file_size_mb, max_custom_roles, max_webhooks, max_integrations, max_org_hierarchy_levels, max_api_calls_per_day, monthly_active_users, bandwidth_gb';
