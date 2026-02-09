-- 创建租户特性开关表
CREATE TABLE IF NOT EXISTS tenant_feature_flags (
    -- 主键
    id UUID PRIMARY KEY,

    -- 关联
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,

    -- 特性键
    feature_key VARCHAR(100) NOT NULL,

    -- 启用状态
    enabled BOOLEAN NOT NULL DEFAULT false,

    -- 配置 (JSONB 存储灰度发布配置等)
    config JSONB DEFAULT '{}',

    -- 灰度发布百分比 (0-100)
    rollout_percentage INTEGER DEFAULT 100,

    -- 审计字段
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_by UUID,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_by UUID
);

-- 索引
CREATE INDEX idx_tenant_feature_flags_tenant_id ON tenant_feature_flags(tenant_id);
CREATE INDEX idx_tenant_feature_flags_feature_key ON tenant_feature_flags(feature_key);
CREATE UNIQUE INDEX idx_tenant_feature_flags_tenant_key ON tenant_feature_flags(tenant_id, feature_key);
CREATE INDEX idx_tenant_feature_flags_enabled ON tenant_feature_flags(enabled);

-- 检查约束
ALTER TABLE tenant_feature_flags ADD CONSTRAINT ck_tenant_feature_flags_rollout CHECK (rollout_percentage >= 0 AND rollout_percentage <= 100);
