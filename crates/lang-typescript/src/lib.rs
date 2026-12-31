//! TypeScript and JavaScript.

mod meaning;
mod modules;

use lexis_tree::{Files, Language, Outside, Resolver, Unit};

pub struct TypeScript;

impl Language for TypeScript {
    fn name(&self) -> &'static str {
        "typescript"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["ts", "tsx", "mts", "cts", "js", "jsx", "mjs", "cjs"]
    }

    fn read(&self, path: &str, source: &str) -> Option<Unit> {
        meaning::read(path, source)
    }

    fn resolver<'a>(&self, files: &'a dyn Files) -> Box<dyn Resolver + 'a> {
        Box::new(modules::Modules::new(files))
    }

    fn outside(&self) -> Outside {
        Outside {
            modules: &["fs", "fs-extra", "child_process", "net", "http", "https", "http2", "dgram", "dns", "tls", "readline", "sqlite", "bun.sqlite", "bun:sqlite"],
            names: &["fetch", "localStorage", "sessionStorage", "indexedDB", "WebSocket", "XMLHttpRequest", "EventSource", "process.env", "Deno", "Bun"],
            host: &[
                "document", "window", "navigator", "requestAnimationFrame", "createImageBitmap", "OffscreenCanvas", "AudioContext", "OfflineAudioContext", "VideoEncoder",
                "VideoDecoder", "AudioEncoder", "AudioDecoder", "MediaRecorder", "MediaSource", "Worker", "SharedWorker", "showOpenFilePicker", "showSaveFilePicker", "showDirectoryPicker",
            ],
        }
    }
}
