-- 编号范围表
CREATE TABLE IF NOT EXISTS number_ranges (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    object_type     VARCHAR(100)    NOT NULL,
    subobject       VARCHAR(100)    NOT NULL DEFAULT '',
    fiscal_year     VARCHAR(10)     NOT NULL DEFAULT '',

    -- 编号规则
    prefix          VARCHAR(50)     NOT NULL DEFAULT '',
    suffix          VARCHAR(50)     NOT NULL DEFAULT '',
    number_length   INT             NOT NULL DEFAULT 8,
    from_number     BIGINT          NOT NULL DEFAULT 1,
    to_number       BIGINT          NOT NULL DEFAULT 99999999,
    current_number  BIGINT          NOT NULL DEFAULT 0,
    external_numbering BOOLEAN      NOT NULL DEFAULT FALSE,

    -- 编号模式 (JSON)
    pattern         JSONB,

    -- 高级选项
    year_dependent  BOOLEAN         NOT NULL DEFAULT FALSE,
    month_dependent BOOLEAN         NOT NULL DEFAULT FALSE,
    auto_reset      BOOLEAN         NOT NULL DEFAULT FALSE,
    reset_frequency SMALLINT        NOT NULL DEFAULT 0,

    -- 状态
    status          SMALLINT        NOT NULL DEFAULT 1,
    warning_threshold BIGINT        NOT NULL DEFAULT 100,
    last_used_at    TIMESTAMPTZ,

    -- 审计
    created_by      VARCHAR(100)    NOT NULL DEFAULT '',
    created_at      TIMESTAMPTZ     NOT NULL DEFAULT now(),
    updated_by      VARCHAR(100)    NOT NULL DEFAULT '',
    updated_at      TIMESTAMPTZ     NOT NULL DEFAULT now(),

    -- 唯一约束: object_type + subobject + fiscal_year
    CONSTRAINT uq_number_ranges_key UNIQUE (object_type, subobject, fiscal_year)
);

CREATE INDEX idx_number_ranges_object_type ON number_ranges (object_type);
CREATE INDEX idx_number_ranges_status ON number_ranges (status);
