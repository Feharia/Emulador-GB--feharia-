//! Saída de vídeo por textura externa do Flutter (`irondash_texture`).

use super::pattern::{HEIGHT, WIDTH};
use irondash_engine_context::EngineContext;
use irondash_texture::{
    BoxedPixelData, PayloadProvider, PixelData, PixelFormat, SendableTexture, SimplePixelData,
    Texture,
};
use std::sync::{Arc, Mutex, mpsc};

/// Guarda o último quadro; o Flutter pede uma cópia na thread de rasterização.
struct Provider {
    frame: Mutex<Vec<u8>>,
}

impl PayloadProvider<BoxedPixelData> for Provider {
    fn get_payload(&self) -> BoxedPixelData {
        let frame = self.frame.lock().unwrap_or_else(|e| e.into_inner()).clone();
        SimplePixelData::new_boxed(WIDTH as i32, HEIGHT as i32, frame)
    }
}

pub struct VideoOutput {
    provider: Arc<Provider>,
    texture: Option<Arc<SendableTexture<BoxedPixelData>>>,
    pub texture_id: i64,
}

impl VideoOutput {
    /// A textura precisa nascer na thread principal da plataforma.
    pub fn create(engine_handle: i64) -> Result<Self, String> {
        // Os padrões gerados são RGBA; se alguma plataforma pedir BGRA, é preciso converter.
        if !matches!(PixelData::FORMAT, PixelFormat::RGBA) {
            return Err("formato de pixel BGRA ainda não suportado no protótipo".into());
        }
        let provider = Arc::new(Provider {
            frame: Mutex::new(vec![0; WIDTH * HEIGHT * 4]),
        });
        let (tx, rx) = mpsc::channel();
        let p = provider.clone();
        EngineContext::perform_on_main_thread(move || {
            let made = (|| -> Result<_, String> {
                #[cfg(target_os = "android")]
                init_android_context(engine_handle)?;
                let t = Texture::<BoxedPixelData>::new_with_provider(engine_handle, p)
                    .map_err(|e| e.to_string())?;
                Ok((t.id(), t.into_sendable_texture()))
            })();
            let _ = tx.send(made);
        })
        .map_err(|e| e.to_string())?;
        let (texture_id, texture) = rx.recv().map_err(|e| e.to_string())??;
        Ok(Self {
            provider,
            texture: Some(texture),
            texture_id,
        })
    }

    pub fn push(&self, frame: Vec<u8>) {
        *self
            .provider
            .frame
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = frame;
        if let Some(t) = &self.texture {
            t.mark_frame_available();
        }
    }
}

impl Drop for VideoOutput {
    fn drop(&mut self) {
        // No Android, `unregisterTexture` só roda na thread principal; no Windows tanto faz.
        if let Some(texture) = self.texture.take() {
            let _ = EngineContext::perform_on_main_thread(move || drop(texture));
        }
    }
}

/// O `cpal` usa a JavaVM e um `Context` guardados no `ndk_context`, que um app Flutter não inicializa.
/// Roda na thread principal, uma única vez; a referência à Activity é mantida viva de propósito.
#[cfg(target_os = "android")]
fn init_android_context(engine_handle: i64) -> Result<(), String> {
    static DONE: std::sync::Once = std::sync::Once::new();
    let mut result = Ok(());
    DONE.call_once(|| {
        result = (|| {
            let activity = EngineContext::get()
                .and_then(|c| c.get_activity(engine_handle))
                .map_err(|e| e.to_string())?;
            let vm = EngineContext::get_java_vm().map_err(|e| e.to_string())?;
            // SAFETY: os ponteiros valem enquanto o processo viver (VM) e a referência global não for liberada.
            unsafe {
                ndk_context::initialize_android_context(
                    vm.get_java_vm_pointer().cast(),
                    activity.as_obj().as_raw().cast(),
                );
            }
            std::mem::forget(activity);
            Ok(())
        })();
    });
    result
}
