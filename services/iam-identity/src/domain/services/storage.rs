use async_trait::async_trait;
use errors::AppResult;
#[async_trait]
pub trait StorageService: Send + Sync {
    /// 上传文件
    async fn upload(&self, key: &str, data: Vec<u8>, content_type: &str) -> AppResult<()>;

    /// 获取预签名上传 URL
    async fn presigned_put_url(&self, key: &str, expires_secs: u64) -> AppResult<String>;

    /// 获取预签名下载 URL
    async fn presigned_get_url(&self, key: &str, expires_secs: u64) -> AppResult<String>;

    /// 删除文件
    async fn delete(&self, key: &str) -> AppResult<()>;
}
