#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

use anyhow::Result;
use tokio::spawn;
use tokio_util::sync::CancellationToken;

#[cfg(unix)]
use self::unix::ShutdownSignals as PlatformShutdownSignals;
#[cfg(unix)]
use self::unix::register_shutdown_signals as register_platform_shutdown_signals;
#[cfg(windows)]
use self::windows::ShutdownSignals as PlatformShutdownSignals;
#[cfg(windows)]
use self::windows::register_shutdown_signals as register_platform_shutdown_signals;

pub struct ShutdownSignals {
    platform_shutdown_signals: PlatformShutdownSignals,
}

impl ShutdownSignals {
    pub async fn wait(self) -> Result<()> {
        self.platform_shutdown_signals.wait().await;

        Ok(())
    }
}

impl From<ShutdownSignals> for CancellationToken {
    fn from(shutdown_signals: ShutdownSignals) -> Self {
        let cancellation_token = CancellationToken::new();
        let signal_cancellation_token = cancellation_token.clone();

        spawn(async move {
            shutdown_signals.platform_shutdown_signals.wait().await;
            signal_cancellation_token.cancel();
        });

        cancellation_token
    }
}

pub fn register_shutdown_signals() -> Result<ShutdownSignals> {
    register_platform_shutdown_signals().map(|platform_shutdown_signals| ShutdownSignals {
        platform_shutdown_signals,
    })
}

#[cfg(all(test, unix))]
mod tests {
    use nix::sys::signal::Signal as UnixSignal;
    use nix::sys::signal::raise;
    use tokio_util::sync::CancellationToken;

    use super::register_shutdown_signals;

    #[tokio::test]
    async fn wait_returns_on_shutdown_signal() {
        let shutdown_signals = register_shutdown_signals().unwrap();

        raise(UnixSignal::SIGTERM).unwrap();

        shutdown_signals.wait().await.unwrap();
    }

    #[tokio::test]
    async fn into_cancellation_token_cancels_on_shutdown() {
        let cancellation_token: CancellationToken = register_shutdown_signals().unwrap().into();

        raise(UnixSignal::SIGINT).unwrap();

        cancellation_token.cancelled().await;

        assert!(cancellation_token.is_cancelled());
    }
}
