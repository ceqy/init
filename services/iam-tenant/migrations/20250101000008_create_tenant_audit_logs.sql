-- 创建租户审计日志表 (分区表)
CREATE TABLE IF NOT EXISTS tenant_audit_logs (
    -- 主键
    id UUID NOT NULL,

    -- 关联
    tenant_id UUID NOT NULL,

    -- 操作者
    actor_id UUID NOT NULL,
    actor_type VARCHAR(50) NOT NULL, -- USER, SYSTEM, API

    -- 操作信息
    action VARCHAR(100) NOT NULL,
    resource_type VARCHAR(100),
    resource_id UUID,

    -- 元数据
    metadata JSONB DEFAULT '{}',

    -- 请求信息
    ip_address INET,
    user_agent TEXT,

    -- 结果
    status VARCHAR(50) NOT NULL, -- SUCCESS, FAILURE
    error_message TEXT,

    -- 时间戳
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
) PARTITION BY RANGE (created_at);

-- 创建分区 (按月分区，预创建6个月)
CREATE TABLE tenant_audit_logs_2025_01 PARTITION OF tenant_audit_logs
    FOR VALUES FROM ('2025-01-01') TO ('2025-02-01');

CREATE TABLE tenant_audit_logs_2025_02 PARTITION OF tenant_audit_logs
    FOR VALUES FROM ('2025-02-01') TO ('2025-03-01');

CREATE TABLE tenant_audit_logs_2025_03 PARTITION OF tenant_audit_logs
    FOR VALUES FROM ('2025-03-01') TO ('2025-04-01');

CREATE TABLE tenant_audit_logs_2025_04 PARTITION OF tenant_audit_logs
    FOR VALUES FROM ('2025-04-01') TO ('2025-05-01');

CREATE TABLE tenant_audit_logs_2025_05 PARTITION OF tenant_audit_logs
    FOR VALUES FROM ('2025-05-01') TO ('2025-06-01');

CREATE TABLE tenant_audit_logs_2025_06 PARTITION OF tenant_audit_logs
    FOR VALUES FROM ('2025-06-01') TO ('2025-07-01');

-- 索引 (在父表上创建)
CREATE INDEX idx_tenant_audit_logs_tenant_id ON tenant_audit_logs(tenant_id, created_at DESC);
CREATE INDEX idx_tenant_audit_logs_actor_id ON tenant_audit_logs(actor_id, created_at DESC);
CREATE INDEX idx_tenant_audit_logs_action ON tenant_audit_logs(action);
CREATE INDEX idx_tenant_audit_logs_created_at ON tenant_audit_logs(created_at DESC);

-- 检查约束
ALTER TABLE tenant_audit_logs ADD CONSTRAINT ck_tenant_audit_logs_actor_type CHECK (actor_type IN ('USER', 'SYSTEM', 'API'));
ALTER TABLE tenant_audit_logs ADD CONSTRAINT ck_tenant_audit_logs_status CHECK (status IN ('SUCCESS', 'FAILURE'));

-- 常见操作的注释
COMMENT ON COLUMN tenant_audit_logs.action IS 'Common actions: TENANT_CREATED, TENANT_UPDATED, TENANT_DELETED, TENANT_ACTIVATED, TENANT_SUSPENDED, SUBSCRIPTION_CHANGED, ADMIN_ADDED, ADMIN_REMOVED, CONFIG_UPDATED, QUOTA_CHANGED';
