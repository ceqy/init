-- Create outbox table for transactional outbox pattern
CREATE TABLE IF NOT EXISTS outbox (
    id VARCHAR(255) PRIMARY KEY,
    aggregate_type VARCHAR(100) NOT NULL,
    aggregate_id VARCHAR(255) NOT NULL,
    event_type VARCHAR(100) NOT NULL,
    payload TEXT NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    processed_at TIMESTAMP WITH TIME ZONE,

    -- Index for querying pending messages
    CONSTRAINT check_processed_at CHECK (processed_at IS NULL OR processed_at >= created_at)
);

-- Index for efficient pending message queries
CREATE INDEX idx_outbox_pending ON outbox (created_at) WHERE processed_at IS NULL;

-- Index for cleanup of processed messages
CREATE INDEX idx_outbox_processed ON outbox (processed_at) WHERE processed_at IS NOT NULL;

-- Index for aggregate tracking
CREATE INDEX idx_outbox_aggregate ON outbox (aggregate_type, aggregate_id);

COMMENT ON TABLE outbox IS 'Transactional outbox pattern for reliable event publishing';
