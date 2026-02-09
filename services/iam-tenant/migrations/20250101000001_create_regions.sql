-- 创建区域表
CREATE TABLE IF NOT EXISTS regions (
    -- 主键
    id UUID PRIMARY KEY,

    -- 基本信息
    code VARCHAR(50) NOT NULL UNIQUE,
    name VARCHAR(255) NOT NULL,
    description TEXT,

    -- 地理信息
    country_code VARCHAR(2) NOT NULL,
    timezone VARCHAR(50) NOT NULL,

    -- 数据库连接信息
    db_host VARCHAR(255),
    db_port INTEGER,
    db_name VARCHAR(100),

    -- 状态
    is_active BOOLEAN NOT NULL DEFAULT true,

    -- 审计字段
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_by UUID,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_by UUID
);

-- 索引
CREATE INDEX idx_regions_code ON regions(code);
CREATE INDEX idx_regions_is_active ON regions(is_active);

-- 插入默认区域数据
INSERT INTO regions (id, code, name, description, country_code, timezone, is_active) VALUES
    ('00000000-0000-0000-0000-000000000001', 'us-east-1', 'US East (N. Virginia)', 'United States East Coast', 'US', 'America/New_York', true),
    ('00000000-0000-0000-0000-000000000002', 'us-west-1', 'US West (N. California)', 'United States West Coast', 'US', 'America/Los_Angeles', true),
    ('00000000-0000-0000-0000-000000000003', 'eu-west-1', 'EU (Ireland)', 'European Union West', 'IE', 'Europe/Dublin', true),
    ('00000000-0000-0000-0000-000000000004', 'eu-central-1', 'EU (Frankfurt)', 'European Union Central', 'DE', 'Europe/Berlin', true),
    ('00000000-0000-0000-0000-000000000005', 'ap-southeast-1', 'Asia Pacific (Singapore)', 'Asia Pacific Southeast', 'SG', 'Asia/Singapore', true),
    ('00000000-0000-0000-0000-000000000006', 'ap-northeast-1', 'Asia Pacific (Tokyo)', 'Asia Pacific Northeast', 'JP', 'Asia/Tokyo', true),
    ('00000000-0000-0000-0000-000000000007', 'cn-north-1', 'China (Beijing)', 'China North', 'CN', 'Asia/Shanghai', true);
