//! 指数退避重试机制
//!
//! 为 MinIO 操作提供自动重试功能，处理临时性网络故障

use errors::{AppError, AppResult};
use std::future::Future;
use std::time::Duration;
use tokio::time::sleep;
use tracing::{debug, warn};

/// 重试配置
#[derive(Debug, Clone)]
pub struct RetryConfig {
    /// 最大重试次数
    pub max_retries: u32,
    /// 初始退避时间
    pub initial_backoff: Duration,
    /// 最大退避时间
    pub max_backoff: Duration,
    /// 退避乘数
    pub multiplier: f64,
}

impl Default for RetryConfig {
    fn default() -> Self {
        Self {
            max_retries: 3,
            initial_backoff: Duration::from_millis(100),
            max_backoff: Duration::from_secs(10),
            multiplier: 2.0,
        }
    }
}

impl RetryConfig {
    /// 创建新的重试配置
    pub fn new(max_retries: u32) -> Self {
        Self {
            max_retries,
            ..Default::default()
        }
    }

    /// 设置初始退避时间
    pub fn with_initial_backoff(mut self, duration: Duration) -> Self {
        self.initial_backoff = duration;
        self
    }

    /// 设置最大退避时间
    pub fn with_max_backoff(mut self, duration: Duration) -> Self {
        self.max_backoff = duration;
        self
    }

    /// 设置退避乘数
    pub fn with_multiplier(mut self, multiplier: f64) -> Self {
        self.multiplier = multiplier;
        self
    }

    /// 计算第 n 次重试的退避时间
    fn backoff_duration(&self, attempt: u32) -> Duration {
        let backoff = self.initial_backoff.as_millis() as f64 * self.multiplier.powi(attempt as i32);
        let backoff_ms = backoff.min(self.max_backoff.as_millis() as f64) as u64;
        Duration::from_millis(backoff_ms)
    }
}

/// 带重试的操作执行器
pub struct RetryExecutor {
    config: RetryConfig,
}

impl RetryExecutor {
    /// 创建新的重试执行器
    pub fn new(config: RetryConfig) -> Self {
        Self { config }
    }

    /// 使用默认配置创建执行器
    pub fn with_defaults() -> Self {
        Self::new(RetryConfig::default())
    }

    /// 执行带重试的异步操作
    pub async fn execute<F, Fut, T>(&self, operation: F) -> AppResult<T>
    where
        F: Fn() -> Fut,
        Fut: Future<Output = AppResult<T>>,
    {
        let mut last_error = None;

        for attempt in 0..=self.config.max_retries {
            match operation().await {
                Ok(result) => {
                    if attempt > 0 {
                        debug!("Operation succeeded after {} retries", attempt);
                    }
                    return Ok(result);
                }
                Err(e) => {
                    // 判断是否为可重试的错误
                    if !Self::is_retryable(&e) {
                        return Err(e);
                    }

                    last_error = Some(e);

                    if attempt < self.config.max_retries {
                        let backoff = self.config.backoff_duration(attempt);
                        warn!(
                            attempt = attempt + 1,
                            max_retries = self.config.max_retries,
                            backoff_ms = backoff.as_millis(),
                            "Operation failed, retrying..."
                        );
                        sleep(backoff).await;
                    }
                }
            }
        }

        Err(last_error.unwrap_or_else(|| AppError::internal("Retry exhausted with no error")))
    }

    /// 判断错误是否可重试
    fn is_retryable(error: &AppError) -> bool {
        // 网络错误、超时、服务暂时不可用等可以重试
        // 认证错误、权限错误、资源不存在等不应重试
        match error {
            AppError::NotFound(_) => false,
            AppError::Unauthorized(_) => false,
            AppError::Forbidden(_) => false,
            AppError::Validation(_) => false,
            _ => true,
        }
    }
}

/// 便捷函数：使用默认配置执行带重试的操作
pub async fn with_retry<F, Fut, T>(operation: F) -> AppResult<T>
where
    F: Fn() -> Fut,
    Fut: Future<Output = AppResult<T>>,
{
    RetryExecutor::with_defaults().execute(operation).await
}

/// 便捷函数：使用自定义重试次数执行操作
pub async fn with_retry_count<F, Fut, T>(max_retries: u32, operation: F) -> AppResult<T>
where
    F: Fn() -> Fut,
    Fut: Future<Output = AppResult<T>>,
{
    RetryExecutor::new(RetryConfig::new(max_retries))
        .execute(operation)
        .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    #[tokio::test]
    async fn test_retry_success_first_attempt() {
        let result = with_retry(|| async { Ok::<_, AppError>(42) }).await;
        assert_eq!(result.unwrap(), 42);
    }

    #[tokio::test]
    async fn test_retry_success_after_failures() {
        let attempts = AtomicU32::new(0);

        let result = with_retry(|| {
            let count = attempts.fetch_add(1, Ordering::SeqCst);
            async move {
                if count < 2 {
                    Err(AppError::internal("temporary failure"))
                } else {
                    Ok(42)
                }
            }
        })
        .await;

        assert_eq!(result.unwrap(), 42);
        assert_eq!(attempts.load(Ordering::SeqCst), 3);
    }

    #[tokio::test]
    async fn test_retry_non_retryable_error() {
        let attempts = AtomicU32::new(0);

        let result = with_retry(|| {
            attempts.fetch_add(1, Ordering::SeqCst);
            async { Err::<i32, _>(AppError::not_found("not found")) }
        })
        .await;

        assert!(result.is_err());
        // 不可重试的错误应该只尝试一次
        assert_eq!(attempts.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn test_backoff_duration() {
        let config = RetryConfig::default();

        let d0 = config.backoff_duration(0);
        let d1 = config.backoff_duration(1);
        let d2 = config.backoff_duration(2);

        assert_eq!(d0, Duration::from_millis(100));
        assert_eq!(d1, Duration::from_millis(200));
        assert_eq!(d2, Duration::from_millis(400));
    }

    #[test]
    fn test_backoff_max_cap() {
        let config = RetryConfig::default().with_max_backoff(Duration::from_millis(300));

        let d5 = config.backoff_duration(5);
        assert_eq!(d5, Duration::from_millis(300));
    }
}
