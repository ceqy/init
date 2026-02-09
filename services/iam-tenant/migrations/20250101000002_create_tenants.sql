-- 创建租户主表
CREATE TABLE IF NOT EXISTS tenants (
    -- 主键
    id UUID PRIMARY KEY,

    -- 唯一标识
    slug VARCHAR(100) NOT NULL UNIQUE,
    domain VARCHAR(255) UNIQUE,

    -- 基本信息
    name VARCHAR(255) NOT NULL,
    description TEXT,
    email VARCHAR(255) NOT NULL,
    phone VARCHAR(50),

    -- 层级关系
    parent_tenant_id UUID REFERENCES tenants(id) ON DELETE SET NULL,
    hierarchy_level INTEGER NOT NULL DEFAULT 0,

    -- 区域与隔离
    region_id UUID NOT NULL REFERENCES regions(id),
    isolation_level VARCHAR(50) NOT NULL DEFAULT 'SHARED',

    -- 状态机 (8个状态)
    status VARCHAR(50) NOT NULL DEFAULT 'PENDING_VERIFICATION',

    -- 试用期
    trial_start_date TIMESTAMPTZ,
    trial_end_date TIMESTAMPTZ,

    -- 安全配置
    encryption_key_id VARCHAR(255),
    ip_whitelist TEXT[], -- CIDR 数组
    
    -- 密码策略 (JSONB)
    password_policy JSONB NOT NULL DEFAULT '{"min_length":8,"require_uppercase":true,"require_lowercase":true,"require_numbers":true,"require_special":false,"expiry_days":90}',

    -- 会话策略 (JSONB)
    session_policy JSONB NOT NULL DEFAULT '{"timeout_minutes":30,"max_concurrent_sessions":5}',

    -- 元数据
    metadata JSONB DEFAULT '{}',

    -- 审计字段
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_by UUID,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_by UUID,
    deleted_at TIMESTAMPTZ
);

-- 索引
CREATE INDEX idx_tenants_slug ON tenants(slug);
CREATE INDEX idx_tenants_domain ON tenants(domain) WHERE domain IS NOT NULL;
CREATE INDEX idx_tenants_status ON tenants(status);
CREATE INDEX idx_tenants_region_id ON tenants(region_id);
CREATE INDEX idx_tenants_parent_tenant_id ON tenants(parent_tenant_id) WHERE parent_tenant_id IS NOT NULL;
CREATE INDEX idx_tenants_created_at ON tenants(created_at DESC);
CREATE INDEX idx_tenants_deleted_at ON tenants(deleted_at) WHERE deleted_at IS NOT NULL;

-- 检查约束
ALTER TABLE tenants ADD CONSTRAINT ck_tenants_hierarchy_level CHECK (hierarchy_level >= 0 AND hierarchy_level <= 5);
ALTER TABLE tenants ADD CONSTRAINT ck_tenants_isolation_level CHECK (isolation_level IN ('SHARED', 'DEDICATED_SCHEMA', 'DEDICATED_INSTANCE'));
ALTER TABLE tenants ADD CONSTRAINT ck_tenants_status CHECK (status IN ('PENDING_VERIFICATION', 'TRIAL', 'ACTIVE', 'PAYMENT_OVERDUE', 'SUSPENDED', 'OFFBOARDING', 'ARCHIVED', 'DELETED'));
