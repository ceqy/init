//! 键变更监听模块
//!
//! 提供 Etcd 键变更监听功能：
//! - 单键监听
//! - 前缀监听

use errors::{AppError, AppResult};
use etcd_client::{EventType, WatchOptions, WatchStream, Watcher};
use tokio::sync::mpsc;
use tracing::{debug, error, info, warn};

use crate::EtcdClient;

/// 键变更事件类型
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WatchEventType {
    /// 键被创建或更新
    Put,
    /// 键被删除
    Delete,
}

/// 键变更事件
#[derive(Debug, Clone)]
pub struct WatchEvent {
    /// 事件类型
    pub event_type: WatchEventType,
    /// 键
    pub key: String,
    /// 值 (删除事件时可能为空)
    pub value: Option<String>,
    /// 修订版本
    pub mod_revision: i64,
}

/// Watch 句柄，用于取消监听
pub struct WatchHandle {
    cancel_tx: mpsc::Sender<()>,
}

impl WatchHandle {
    /// 取消监听
    pub async fn cancel(self) -> AppResult<()> {
        self.cancel_tx
            .send(())
            .await
            .map_err(|_| AppError::internal("Failed to send cancel signal"))?;
        Ok(())
    }
}

impl EtcdClient {
    /// 监听单个键的变更
    ///
    /// # 参数
    /// - `key`: 要监听的键
    /// - `event_tx`: 事件发送通道
    ///
    /// # 返回
    /// 返回 WatchHandle 用于取消监听
    pub async fn watch(
        &mut self,
        key: impl Into<String>,
        event_tx: mpsc::Sender<WatchEvent>,
    ) -> AppResult<WatchHandle> {
        let key = key.into();
        info!("Starting watch on key: {}", key);

        let (watcher, stream): (Watcher, WatchStream) = self
            .inner()
            .watch(key.as_bytes(), None)
            .await
            .map_err(|e| AppError::internal(format!("Failed to create watcher: {}", e)))?;

        let (cancel_tx, cancel_rx) = mpsc::channel::<()>(1);
        let watch_key = key.clone();

        spawn_watch_task(watcher, stream, cancel_rx, event_tx, watch_key);

        Ok(WatchHandle { cancel_tx })
    }

    /// 监听前缀下所有键的变更
    ///
    /// # 参数
    /// - `prefix`: 要监听的前缀
    /// - `event_tx`: 事件发送通道
    ///
    /// # 返回
    /// 返回 WatchHandle 用于取消监听
    pub async fn watch_prefix(
        &mut self,
        prefix: impl Into<String>,
        event_tx: mpsc::Sender<WatchEvent>,
    ) -> AppResult<WatchHandle> {
        let prefix = prefix.into();
        info!("Starting watch on prefix: {}", prefix);

        let options = WatchOptions::new().with_prefix();

        let (watcher, stream): (Watcher, WatchStream) = self
            .inner()
            .watch(prefix.as_bytes(), Some(options))
            .await
            .map_err(|e| AppError::internal(format!("Failed to create prefix watcher: {}", e)))?;

        let (cancel_tx, cancel_rx) = mpsc::channel::<()>(1);
        let watch_prefix = prefix.clone();

        spawn_watch_task(watcher, stream, cancel_rx, event_tx, watch_prefix);

        Ok(WatchHandle { cancel_tx })
    }
}

/// 启动 watch 任务
fn spawn_watch_task(
    mut watcher: Watcher,
    mut stream: WatchStream,
    mut cancel_rx: mpsc::Receiver<()>,
    event_tx: mpsc::Sender<WatchEvent>,
    watch_key: String,
) {
    tokio::spawn(async move {
        loop {
            tokio::select! {
                _ = cancel_rx.recv() => {
                    info!("Watch cancelled for: {}", watch_key);
                    if let Err(e) = watcher.cancel().await {
                        warn!("Failed to cancel watcher: {}", e);
                    }
                    break;
                }
                msg = stream.message() => {
                    match msg {
                        Ok(Some(response)) => {
                            for event in response.events() {
                                if let Some(kv) = event.kv() {
                                    let event_type = match event.event_type() {
                                        EventType::Put => WatchEventType::Put,
                                        EventType::Delete => WatchEventType::Delete,
                                    };

                                    let key = kv.key_str().unwrap_or_default().to_string();
                                    let value = kv.value_str().ok().map(|s: &str| s.to_string());
                                    let mod_revision = kv.mod_revision();

                                    let watch_event = WatchEvent {
                                        event_type,
                                        key,
                                        value,
                                        mod_revision,
                                    };

                                    debug!("Watch event: {:?}", watch_event);

                                    if event_tx.send(watch_event).await.is_err() {
                                        warn!("Event receiver dropped, stopping watch");
                                        break;
                                    }
                                }
                            }
                        }
                        Ok(None) => {
                            info!("Watch stream ended for: {}", watch_key);
                            break;
                        }
                        Err(e) => {
                            error!("Watch error for {}: {}", watch_key, e);
                            break;
                        }
                    }
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_watch_event_type_equality() {
        assert_eq!(WatchEventType::Put, WatchEventType::Put);
        assert_eq!(WatchEventType::Delete, WatchEventType::Delete);
        assert_ne!(WatchEventType::Put, WatchEventType::Delete);
    }

    #[test]
    fn test_watch_event_clone() {
        let event = WatchEvent {
            event_type: WatchEventType::Put,
            key: "test/key".to_string(),
            value: Some("test_value".to_string()),
            mod_revision: 123,
        };

        let cloned = event.clone();
        assert_eq!(cloned.event_type, WatchEventType::Put);
        assert_eq!(cloned.key, "test/key");
        assert_eq!(cloned.value, Some("test_value".to_string()));
        assert_eq!(cloned.mod_revision, 123);
    }
}
