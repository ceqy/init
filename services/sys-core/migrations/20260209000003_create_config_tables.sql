-- 配置分组表
CREATE TABLE IF NOT EXISTS config_groups (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    code            VARCHAR(100)    NOT NULL UNIQUE,
    name            VARCHAR(200)    NOT NULL,
    localized_name  JSONB,
    description     TEXT            NOT NULL DEFAULT '',
    parent_id       UUID            REFERENCES config_groups(id) ON DELETE SET NULL,
    sort_order      INT             NOT NULL DEFAULT 0,

    -- 审计
    created_by      VARCHAR(100)    NOT NULL DEFAULT '',
    created_at      TIMESTAMPTZ     NOT NULL DEFAULT now(),
    updated_by      VARCHAR(100)    NOT NULL DEFAULT '',
    updated_at      TIMESTAMPTZ     NOT NULL DEFAULT now()
);

CREATE INDEX idx_config_groups_parent ON config_groups (parent_id);
CREATE INDEX idx_config_groups_code ON config_groups (code);

-- 配置项表
CREATE TABLE IF NOT EXISTS configs (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    key             VARCHAR(500)    NOT NULL,
    name            VARCHAR(200)    NOT NULL,
    localized_name  JSONB,
    description     TEXT            NOT NULL DEFAULT '',

    -- 分组
    group_id        UUID            REFERENCES config_groups(id) ON DELETE SET NULL,

    -- 值
    value_type      SMALLINT        NOT NULL DEFAULT 1,
    value           TEXT            NOT NULL DEFAULT '',
    default_value   TEXT            NOT NULL DEFAULT '',

    -- 约束
    is_required     BOOLEAN         NOT NULL DEFAULT FALSE,
    is_encrypted    BOOLEAN         NOT NULL DEFAULT FALSE,
    validation_rule VARCHAR(500)    NOT NULL DEFAULT '',
    allowed_values  JSONB,
    min_value       DOUBLE PRECISION,
    max_value       DOUBLE PRECISION,

    -- 作用域
    scope           SMALLINT        NOT NULL DEFAULT 1,
    scope_value     VARCHAR(200)    NOT NULL DEFAULT '',

    -- 状态
    is_active       BOOLEAN         NOT NULL DEFAULT TRUE,
    is_readonly     BOOLEAN         NOT NULL DEFAULT FALSE,

    -- 审计
    created_by      VARCHAR(100)    NOT NULL DEFAULT '',
    created_at      TIMESTAMPTZ     NOT NULL DEFAULT now(),
    updated_by      VARCHAR(100)    NOT NULL DEFAULT '',
    updated_at      TIMESTAMPTZ     NOT NULL DEFAULT now(),

    -- 唯一约束: key + scope + scope_value
    CONSTRAINT uq_configs_key_scope UNIQUE (key, scope, scope_value)
);

CREATE INDEX idx_configs_key ON configs (key);
CREATE INDEX idx_configs_group ON configs (group_id);
CREATE INDEX idx_configs_scope ON configs (scope, scope_value);
CREATE INDEX idx_configs_active ON configs (is_active);
