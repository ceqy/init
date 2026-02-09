-- 创建发票表
CREATE TABLE IF NOT EXISTS invoices (
    -- 主键
    id UUID PRIMARY KEY,

    -- 关联
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    subscription_id UUID REFERENCES subscriptions(id) ON DELETE SET NULL,

    -- 发票编号
    invoice_number VARCHAR(100) NOT NULL UNIQUE,

    -- 金额
    subtotal DECIMAL(10, 2) NOT NULL,
    tax_amount DECIMAL(10, 2) NOT NULL DEFAULT 0.00,
    discount_amount DECIMAL(10, 2) NOT NULL DEFAULT 0.00,
    total_amount DECIMAL(10, 2) NOT NULL,
    currency VARCHAR(3) NOT NULL DEFAULT 'USD',

    -- 状态 (DRAFT/PENDING/PAID/OVERDUE/CANCELLED)
    status VARCHAR(50) NOT NULL DEFAULT 'DRAFT',

    -- 时间
    invoice_date DATE NOT NULL,
    due_date DATE NOT NULL,
    paid_at TIMESTAMPTZ,

    -- 支付信息
    stripe_invoice_id VARCHAR(255),
    payment_method VARCHAR(50),

    -- 优惠券
    coupon_code VARCHAR(50),
    coupon_discount_percentage INTEGER,
    coupon_discount_amount DECIMAL(10, 2),

    -- 明细 (JSONB 存储行项目)
    line_items JSONB NOT NULL DEFAULT '[]',

    -- 税务信息
    tax_id VARCHAR(100),
    billing_address JSONB,

    -- PDF 文件
    pdf_url TEXT,

    -- 审计字段
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_by UUID,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_by UUID
);

-- 索引
CREATE INDEX idx_invoices_tenant_id ON invoices(tenant_id);
CREATE INDEX idx_invoices_subscription_id ON invoices(subscription_id) WHERE subscription_id IS NOT NULL;
CREATE INDEX idx_invoices_invoice_number ON invoices(invoice_number);
CREATE INDEX idx_invoices_status ON invoices(status);
CREATE INDEX idx_invoices_invoice_date ON invoices(invoice_date DESC);
CREATE INDEX idx_invoices_due_date ON invoices(due_date);
CREATE INDEX idx_invoices_stripe_invoice_id ON invoices(stripe_invoice_id) WHERE stripe_invoice_id IS NOT NULL;

-- 检查约束
ALTER TABLE invoices ADD CONSTRAINT ck_invoices_status CHECK (status IN ('DRAFT', 'PENDING', 'PAID', 'OVERDUE', 'CANCELLED'));
ALTER TABLE invoices ADD CONSTRAINT ck_invoices_amounts CHECK (subtotal >= 0 AND tax_amount >= 0 AND discount_amount >= 0 AND total_amount >= 0);
