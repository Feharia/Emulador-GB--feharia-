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
    texture: Arc<SendableTexture<BoxedPixelData>>,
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
            let made = Texture::<BoxedPixelData>::new_with_provider(engine_handle, p)
                .map(|t| (t.id(), t.into_sendable_texture()))
                .map_err(|e| e.to_string());
            let _ = tx.send(made);
        })
        .map_err(|e| e.to_string())?;
        let (texture_id, texture) = rx.recv().map_err(|e| e.to_string())??;
        Ok(Self {
            provider,
            texture,
            texture_id,
        })
    }

    pub fn push(&self, frame: Vec<u8>) {
        *self
            .provider
            .frame
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = frame;
        self.texture.mark_frame_available();
    }
}
