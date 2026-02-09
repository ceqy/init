-- 创建租户配置表
CREATE TABLE IF NOT EXISTS tenant_configs (
    -- 主键
    id UUID PRIMARY KEY,

    -- 关联
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,

    -- 配置类型 (branding/security/identity/features)
    config_type VARCHAR(50) NOT NULL,

    -- 配置内容 (JSONB)
    config_value JSONB NOT NULL DEFAULT '{}',

    -- 版本控制
    version INTEGER NOT NULL DEFAULT 1,

    -- 审计字段
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_by UUID,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_by UUID
);

-- 索引
CREATE INDEX idx_tenant_configs_tenant_id ON tenant_configs(tenant_id);
CREATE INDEX idx_tenant_configs_config_type ON tenant_configs(config_type);
CREATE UNIQUE INDEX idx_tenant_configs_tenant_type ON tenant_configs(tenant_id, config_type);

-- 检查约束
ALTER TABLE tenant_configs ADD CONSTRAINT ck_tenant_configs_type CHECK (config_type IN ('branding', 'security', 'identity', 'features'));

-- 配置类型说明
COMMENT ON COLUMN tenant_configs.config_type IS 'branding: logo, colors, theme; security: ip_whitelist, 2fa_required; identity: custom_domain, sso_config, idp_config; features: enabled_modules';
