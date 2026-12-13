use crate::Error;
use veilid_core::VeilidConfig;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct Writer(std::fs::File);

#[cfg(not(target_arch = "wasm32"))]
impl Writer {
    pub async fn acquire(config: &VeilidConfig) -> Result<Self, Error> {
        use std::{fs, path::Path};
        let directory = Path::new(&config.table_store.directory);
        fs::create_dir_all(directory).map_err(|error| {
            crate::backend_error("writer_directory", error.kind(), Error::Storage)
        })?;
        let file = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(directory.join(format!("{}.writer.lock", config.namespace)))
            .map_err(|error| crate::backend_error("writer_open", error.kind(), Error::Storage))?;
        file.try_lock().map_err(|err| match err {
            fs::TryLockError::WouldBlock => Error::Busy,
            fs::TryLockError::Error(error) => {
                crate::backend_error("writer_lock", error.kind(), Error::Storage)
            }
        })?;
        Ok(Self(file))
    }

    pub async fn release(self) {
        // A child created by a concurrent fork can briefly inherit the open
        // file description until exec. Release its lock before dropping our FD.
        if let Err(error) = self.0.unlock() {
            crate::backend_error("writer_unlock", error.kind(), Error::Storage);
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub(crate) use browser::Writer;

#[cfg(target_arch = "wasm32")]
mod browser {
    use super::*;
    use futures::channel::oneshot;
    use js_sys::{Object, Promise, Reflect};
    use wasm_bindgen::prelude::*;
    use wasm_bindgen_futures::{future_to_promise, spawn_local, JsFuture};

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(catch, js_namespace = ["navigator", "locks"], js_name = request)]
        fn request(name: &str, options: &Object, callback: &JsValue) -> Result<Promise, JsValue>;
    }

    pub struct Writer {
        release: oneshot::Sender<()>,
        finished: oneshot::Receiver<()>,
    }

    impl Writer {
        pub async fn acquire(config: &VeilidConfig) -> Result<Self, Error> {
            let (opened, result) = oneshot::channel();
            let (release, closed) = oneshot::channel();
            let (done, finished) = oneshot::channel();
            let callback = Closure::once(move |lock: JsValue| {
                let acquired = !lock.is_null();
                let _ = opened.send(acquired);
                future_to_promise(async move {
                    if acquired {
                        let _ = closed.await;
                    }
                    Ok(JsValue::UNDEFINED)
                })
            });
            let options = Object::new();
            Reflect::set(&options, &"ifAvailable".into(), &true.into())
                .map_err(|_| Error::Storage)?;
            let promise = request(&config.namespace, &options, callback.as_ref())
                .map_err(|_| Error::Storage)?;
            spawn_local(async move {
                let _ = JsFuture::from(promise).await;
                drop(callback);
                let _ = done.send(());
            });
            if !result.await.map_err(|_| Error::Storage)? {
                return Err(Error::Busy);
            }
            Ok(Self { release, finished })
        }

        pub async fn release(self) {
            drop(self.release);
            let _ = self.finished.await;
        }
    }
}
