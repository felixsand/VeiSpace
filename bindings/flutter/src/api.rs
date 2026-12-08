use anyhow::{anyhow, Result};
use futures::lock::Mutex;
use veispace::Engine;

static ENGINE: Mutex<Option<Engine>> = Mutex::new(None);

pub async fn engine_version() -> String {
    veispace::VERSION.to_owned()
}

pub async fn initialize() -> Result<()> {
    if try_initialize().await? {
        Ok(())
    } else {
        Err(veispace::Error::Busy.into())
    }
}

/// Returns false when another writer owns the local replica.
pub async fn try_initialize() -> Result<bool> {
    let mut slot = ENGINE.lock().await;
    if slot.is_none() {
        match Engine::start(None).await {
            Ok(engine) => *slot = Some(engine),
            Err(veispace::Error::Busy) => return Ok(false),
            Err(error) => return Err(error.into()),
        }
    }
    Ok(true)
}

pub async fn read_note() -> Result<Option<String>> {
    let slot = ENGINE.lock().await;
    Ok(slot
        .as_ref()
        .ok_or_else(|| anyhow!("Engine is closed"))?
        .read()
        .await?)
}

pub async fn create_note() -> Result<()> {
    let mut slot = ENGINE.lock().await;
    Ok(slot
        .as_mut()
        .ok_or_else(|| anyhow!("Engine is closed"))?
        .create()
        .await?)
}

pub async fn save_note(text: String) -> Result<()> {
    let mut slot = ENGINE.lock().await;
    Ok(slot
        .as_mut()
        .ok_or_else(|| anyhow!("Engine is closed"))?
        .edit(&text)
        .await?)
}

pub async fn shutdown() {
    let mut slot = ENGINE.lock().await;
    if let Some(engine) = slot.take() {
        engine.shutdown().await;
    }
}
