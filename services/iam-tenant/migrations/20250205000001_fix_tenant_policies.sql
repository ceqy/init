-- 修复租户表的密码策略和会话策略字段
-- 将分散的字段合并为 JSONB 字段

-- 1. 添加新的 JSONB 字段
ALTER TABLE tenants 
ADD COLUMN IF NOT EXISTS password_policy_new JSONB,
ADD COLUMN IF NOT EXISTS session_policy_new JSONB;

-- 2. 迁移现有数据（如果有旧字段）
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM information_schema.columns 
               WHERE table_name = 'tenants' AND column_name = 'password_min_length') THEN
        UPDATE tenants SET 
            password_policy_new = jsonb_build_object(
                'min_length', COALESCE(password_min_length, 8),
                'require_uppercase', COALESCE(password_require_uppercase, true),
                'require_lowercase', COALESCE(password_require_lowercase, true),
                'require_numbers', COALESCE(password_require_numbers, true),
                'require_special', COALESCE(password_require_special, false),
                'expiry_days', COALESCE(password_expiry_days, 90)
            ),
            session_policy_new = jsonb_build_object(
                'timeout_minutes', COALESCE(session_timeout_minutes, 30),
                'max_concurrent_sessions', COALESCE(max_concurrent_sessions, 5)
            );
        
        -- 删除旧字段
        ALTER TABLE tenants 
        DROP COLUMN IF EXISTS password_min_length,
        DROP COLUMN IF EXISTS password_require_uppercase,
        DROP COLUMN IF EXISTS password_require_lowercase,
        DROP COLUMN IF EXISTS password_require_numbers,
        DROP COLUMN IF EXISTS password_require_special,
        DROP COLUMN IF EXISTS password_expiry_days,
        DROP COLUMN IF EXISTS session_timeout_minutes,
        DROP COLUMN IF EXISTS max_concurrent_sessions;
    END IF;
END $$;

-- 3. 重命名新字段
ALTER TABLE tenants 
DROP COLUMN IF EXISTS password_policy,
DROP COLUMN IF EXISTS session_policy;

ALTER TABLE tenants 
RENAME COLUMN password_policy_new TO password_policy;

ALTER TABLE tenants 
RENAME COLUMN session_policy_new TO session_policy;

-- 4. 设置默认值和非空约束
ALTER TABLE tenants 
ALTER COLUMN password_policy SET DEFAULT '{"min_length":8,"require_uppercase":true,"require_lowercase":true,"require_numbers":true,"require_special":false,"expiry_days":90}'::jsonb,
ALTER COLUMN password_policy SET NOT NULL;

ALTER TABLE tenants 
ALTER COLUMN session_policy SET DEFAULT '{"timeout_minutes":30,"max_concurrent_sessions":5}'::jsonb,
ALTER COLUMN session_policy SET NOT NULL;

-- 5. 更新任何 NULL 值
UPDATE tenants 
SET password_policy = '{"min_length":8,"require_uppercase":true,"require_lowercase":true,"require_numbers":true,"require_special":false,"expiry_days":90}'::jsonb
WHERE password_policy IS NULL;

UPDATE tenants 
SET session_policy = '{"timeout_minutes":30,"max_concurrent_sessions":5}'::jsonb
WHERE session_policy IS NULL;
