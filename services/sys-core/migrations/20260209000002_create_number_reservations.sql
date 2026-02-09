-- 编号预留表
CREATE TABLE IF NOT EXISTS number_reservations (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    number_range_id UUID            NOT NULL REFERENCES number_ranges(id) ON DELETE CASCADE,
    number          VARCHAR(200)    NOT NULL,
    reserved_by     VARCHAR(100)    NOT NULL DEFAULT '',
    reserved_at     TIMESTAMPTZ     NOT NULL DEFAULT now(),
    expires_at      TIMESTAMPTZ     NOT NULL,
    status          SMALLINT        NOT NULL DEFAULT 1,

    CONSTRAINT uq_number_reservations_number UNIQUE (number_range_id, number)
);

CREATE INDEX idx_number_reservations_range ON number_reservations (number_range_id);
CREATE INDEX idx_number_reservations_status ON number_reservations (status);
CREATE INDEX idx_number_reservations_expires ON number_reservations (expires_at) WHERE status = 1;
