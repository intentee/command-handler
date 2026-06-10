use anyhow::Result;
use async_trait::async_trait;
use tokio_util::sync::CancellationToken;

#[async_trait(?Send)]
pub trait Handler {
    async fn handle(self, cancellation_token: CancellationToken) -> Result<()>;
}
