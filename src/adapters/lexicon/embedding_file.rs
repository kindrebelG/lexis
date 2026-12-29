//! Loads a model2vec model directory (model.safetensors + tokenizer.json).

use crate::core::contexts::space::embedding::Embeddings;
use anyhow::{Context, Result, bail};
use std::{collections::HashMap, path::Path};

pub fn load(dir: &Path) -> Result<Embeddings> {
    let bytes = std::fs::read(dir.join("model.safetensors")).context("model.safetensors")?;
    let n = u64::from_le_bytes(bytes[..8].try_into()?) as usize;
    let header: serde_json::Value = serde_json::from_slice(&bytes[8..8 + n])?;
    let (_, t) = header.as_object().and_then(|o| o.iter().find(|(k, _)| *k != "__metadata__")).context("no tensor")?;
    if t["dtype"] != "F32" {
        bail!("expected F32 embeddings, got {}", t["dtype"]);
    }
    let shape: Vec<usize> = t["shape"].as_array().context("shape")?.iter().filter_map(|v| v.as_u64()).map(|v| v as usize).collect();
    let (a, b) = (t["data_offsets"][0].as_u64().context("offsets")? as usize, t["data_offsets"][1].as_u64().context("offsets")? as usize);
    let raw = &bytes[8 + n + a..8 + n + b];
    let data: Vec<f32> = raw.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect();

    let tok: serde_json::Value = serde_json::from_slice(&std::fs::read(dir.join("tokenizer.json")).context("tokenizer.json")?)?;
    let vocab: HashMap<String, u32> = tok["model"]["vocab"]
        .as_object()
        .context("vocab")?
        .iter()
        .filter_map(|(k, v)| v.as_u64().map(|id| (k.clone(), id as u32)))
        .collect();
    Ok(Embeddings { dim: shape[1], data, vocab })
}

/// Default model location: `$LEXIS_EMBED` or `~/.cache/lexis/potion`.
pub fn default_dir() -> Option<std::path::PathBuf> {
    if let Ok(p) = std::env::var("LEXIS_EMBED") {
        return Some(p.into());
    }
    let home = std::env::var("HOME").ok()?;
    let p = Path::new(&home).join(".cache/lexis/potion");
    p.join("model.safetensors").exists().then_some(p)
}
