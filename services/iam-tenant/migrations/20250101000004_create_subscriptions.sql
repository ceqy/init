-- 创建订阅表
CREATE TABLE IF NOT EXISTS subscriptions (
    -- 主键
    id UUID PRIMARY KEY,

    -- 关联
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,

    -- 订阅计划 (Free/Growth/Pro/Enterprise)
    plan_id VARCHAR(50) NOT NULL,

    -- 计费周期 (Monthly/Yearly)
    billing_cycle VARCHAR(50) NOT NULL,

    -- 状态 (ACTIVE/PAST_DUE/CANCELED/TRIAL)
    status VARCHAR(50) NOT NULL DEFAULT 'TRIAL',

    -- 周期时间
    current_period_start TIMESTAMPTZ NOT NULL,
    current_period_end TIMESTAMPTZ NOT NULL,

    -- 支付集成
    stripe_customer_id VARCHAR(255),
    stripe_subscription_id VARCHAR(255),

    -- 价格
    amount DECIMAL(10, 2) NOT NULL DEFAULT 0.00,
    currency VARCHAR(3) NOT NULL DEFAULT 'USD',

    -- 试用
    trial_start TIMESTAMPTZ,
    trial_end TIMESTAMPTZ,

    -- 取消信息
    cancel_at_period_end BOOLEAN NOT NULL DEFAULT false,
    canceled_at TIMESTAMPTZ,
    cancellation_reason TEXT,

    -- 审计字段
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_by UUID,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_by UUID
);

-- 索引
CREATE INDEX idx_subscriptions_tenant_id ON subscriptions(tenant_id);
CREATE INDEX idx_subscriptions_plan ON subscriptions(plan_id);
CREATE INDEX idx_subscriptions_status ON subscriptions(status);
CREATE INDEX idx_subscriptions_stripe_customer_id ON subscriptions(stripe_customer_id) WHERE stripe_customer_id IS NOT NULL;
CREATE INDEX idx_subscriptions_current_period_end ON subscriptions(current_period_end);

-- 检查约束
ALTER TABLE subscriptions ADD CONSTRAINT ck_subscriptions_plan CHECK (plan_id IN ('Free', 'Growth', 'Pro', 'Enterprise'));
ALTER TABLE subscriptions ADD CONSTRAINT ck_subscriptions_billing_cycle CHECK (billing_cycle IN ('Monthly', 'Yearly'));
ALTER TABLE subscriptions ADD CONSTRAINT ck_subscriptions_status CHECK (status IN ('ACTIVE', 'PAST_DUE', 'CANCELED', 'TRIAL'));
