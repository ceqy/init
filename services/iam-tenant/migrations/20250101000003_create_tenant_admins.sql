-- 创建租户管理员表
CREATE TABLE IF NOT EXISTS tenant_admins (
    -- 主键
    id UUID PRIMARY KEY,

    -- 关联
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    user_id UUID NOT NULL,

    -- 角色 (Owner/Admin/BillingAdmin)
    role VARCHAR(50) NOT NULL,

    -- 邀请信息
    invited_by UUID,
    invited_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    -- 状态
    is_active BOOLEAN NOT NULL DEFAULT true,

    -- 审计字段
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_by UUID,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_by UUID
);

-- 索引
CREATE INDEX idx_tenant_admins_tenant_id ON tenant_admins(tenant_id);
CREATE INDEX idx_tenant_admins_user_id ON tenant_admins(user_id);
CREATE INDEX idx_tenant_admins_role ON tenant_admins(role);
CREATE UNIQUE INDEX idx_tenant_admins_tenant_user ON tenant_admins(tenant_id, user_id);

-- 检查约束
ALTER TABLE tenant_admins ADD CONSTRAINT ck_tenant_admins_role CHECK (role IN ('Owner', 'Admin', 'BillingAdmin'));
