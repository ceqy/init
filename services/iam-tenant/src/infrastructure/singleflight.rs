//! Singleflight — 缓存击穿防护
//!
//! 当多个并发请求同时 cache miss 同一个 key 时，
//! 只有第一个请求执行加载函数，其余请求等待并共享结果。

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{Mutex, broadcast};

/// 通用 singleflight 组件
///
/// `V` 必须是 Clone + Send + Sync，因为结果会被广播给所有等待者。
pub struct Singleflight<V: Clone + Send + Sync + 'static> {
    #[allow(clippy::type_complexity)]
    in_flight: Arc<Mutex<HashMap<String, broadcast::Sender<Result<V, String>>>>>,
}

impl<V: Clone + Send + Sync + 'static> Singleflight<V> {
    pub fn new() -> Self {
        Self {
            in_flight: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// 执行带去重的异步加载
    ///
    /// - 如果当前没有相同 key 的请求在执行，启动加载并广播结果
    /// - 如果已有相同 key 的请求在执行，等待其结果
    pub async fn load<F, Fut>(&self, key: &str, loader: F) -> Result<V, String>
    where
        F: FnOnce() -> Fut,
        Fut: std::future::Future<Output = Result<V, String>> + Send,
    {
        // 快速路径：检查是否有 in-flight 请求
        {
            let map = self.in_flight.lock().await;
            if let Some(tx) = map.get(key) {
                // 已有请求在执行，订阅结果
                let mut rx = tx.subscribe();
                drop(map); // 释放锁
                return rx.recv().await.map_err(|e| format!("Singleflight recv error: {}", e))?;
            }
        }

        // 慢路径：注册 in-flight 并执行加载
        let (tx, _) = broadcast::channel(1);
        {
            let mut map = self.in_flight.lock().await;
            // 双重检查：可能在等待锁的过程中另一个请求已经注册
            if let Some(existing_tx) = map.get(key) {
                let mut rx = existing_tx.subscribe();
                drop(map);
                return rx.recv().await.map_err(|e| format!("Singleflight recv error: {}", e))?;
            }
            map.insert(key.to_string(), tx.clone());
        }

        // 执行加载函数
        let result = loader().await;

        // 广播结果并清理
        let _ = tx.send(result.clone());
        {
            let mut map = self.in_flight.lock().await;
            map.remove(key);
        }

        result
    }
}

impl<V: Clone + Send + Sync + 'static> Default for Singleflight<V> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    #[tokio::test]
    async fn test_single_request_executes_loader() {
        let sf: Singleflight<String> = Singleflight::new();

        let result = sf
            .load("key1", || async { Ok("value1".to_string()) })
            .await;

        assert_eq!(result.unwrap(), "value1");
    }

    #[tokio::test]
    async fn test_concurrent_requests_share_result() {
        let sf = Arc::new(Singleflight::<String>::new());
        let call_count = Arc::new(AtomicU32::new(0));

        let mut handles = Vec::new();

        for _ in 0..10 {
            let sf = sf.clone();
            let count = call_count.clone();
            handles.push(tokio::spawn(async move {
                sf.load("same-key", || {
                    let count = count.clone();
                    async move {
                        count.fetch_add(1, Ordering::SeqCst);
                        // 模拟数据库查询延迟
                        tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
                        Ok("shared-value".to_string())
                    }
                })
                .await
            }));
        }

        let mut results = Vec::new();
        for handle in handles {
            results.push(handle.await.unwrap());
        }

        // 所有请求都应该得到结果
        for result in &results {
            assert_eq!(result.as_ref().unwrap(), "shared-value");
        }

        // 加载函数应该只被调用 1-2 次（取决于时序，但远少于 10 次）
        let actual_calls = call_count.load(Ordering::SeqCst);
        assert!(
            actual_calls <= 2,
            "Expected at most 2 loader calls, got {}",
            actual_calls
        );
    }

    #[tokio::test]
    async fn test_different_keys_execute_independently() {
        let sf = Arc::new(Singleflight::<String>::new());

        let sf1 = sf.clone();
        let sf2 = sf.clone();

        let (r1, r2) = tokio::join!(
            sf1.load("key-a", || async { Ok("value-a".to_string()) }),
            sf2.load("key-b", || async { Ok("value-b".to_string()) }),
        );

        assert_eq!(r1.unwrap(), "value-a");
        assert_eq!(r2.unwrap(), "value-b");
    }

    #[tokio::test]
    async fn test_error_is_propagated() {
        let sf: Singleflight<String> = Singleflight::new();

        let result = sf
            .load("err-key", || async { Err("db error".to_string()) })
            .await;

        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "db error");
    }

    #[tokio::test]
    async fn test_key_cleaned_up_after_completion() {
        let sf: Singleflight<String> = Singleflight::new();

        // 第一次调用
        sf.load("reuse-key", || async { Ok("first".to_string()) })
            .await
            .unwrap();

        // 第二次调用同一个 key 应该重新执行 loader（因为第一次已完成并清理）
        let result = sf
            .load("reuse-key", || async { Ok("second".to_string()) })
            .await;

        assert_eq!(result.unwrap(), "second");
    }
}
