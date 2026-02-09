-- 配置变更历史表
CREATE TABLE IF NOT EXISTS config_change_history (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    config_id       UUID            NOT NULL REFERENCES configs(id) ON DELETE CASCADE,
    change_type     VARCHAR(50)     NOT NULL,
    field_name      VARCHAR(200)    NOT NULL DEFAULT '',
    old_value       TEXT            NOT NULL DEFAULT '',
    new_value       TEXT            NOT NULL DEFAULT '',
    changed_by      VARCHAR(100)    NOT NULL DEFAULT '',
    changed_at      TIMESTAMPTZ     NOT NULL DEFAULT now(),
    change_reason   TEXT            NOT NULL DEFAULT ''
);

CREATE INDEX idx_config_change_history_config ON config_change_history (config_id);
CREATE INDEX idx_config_change_history_time ON config_change_history (changed_at);
