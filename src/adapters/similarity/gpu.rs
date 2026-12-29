//! GPU similarity engine (wgpu: Metal / Vulkan / DX12). Densifies rows and
//! computes blocks of A·Bᵀ with a 16×16 tiled compute shader, merging
//! top-k on the CPU. Exact: produces the same neighbours as `CpuSimilarity`.

use crate::adapters::similarity::cpu::CpuSimilarity;
use crate::core::contexts::space::vector::{Row, TopK};
use crate::ports::SimilarityEngine;
use rayon::prelude::*;
use std::sync::mpsc;
use wgpu::util::DeviceExt;

const SHADER: &str = r#"
struct Params { rows_a: u32, rows_b: u32, k: u32, _pad: u32 }

@group(0) @binding(0) var<storage, read> a: array<f32>;
@group(0) @binding(1) var<storage, read> b: array<f32>;
@group(0) @binding(2) var<storage, read_write> out: array<f32>;
@group(0) @binding(3) var<uniform> p: Params;

var<workgroup> ta: array<array<f32, 16>, 16>;
var<workgroup> tb: array<array<f32, 16>, 16>;

@compute @workgroup_size(16, 16)
fn main(@builtin(workgroup_id) wg: vec3<u32>, @builtin(local_invocation_id) lid: vec3<u32>) {
    let row = wg.y * 16u + lid.y;
    let col = wg.x * 16u + lid.x;
    let brow = wg.x * 16u + lid.y;
    var acc = 0.0;
    let tiles = (p.k + 15u) / 16u;
    for (var t = 0u; t < tiles; t = t + 1u) {
        let kk = t * 16u + lid.x;
        var va = 0.0;
        var vb = 0.0;
        if (row < p.rows_a && kk < p.k) { va = a[row * p.k + kk]; }
        if (brow < p.rows_b && kk < p.k) { vb = b[brow * p.k + kk]; }
        ta[lid.y][lid.x] = va;
        tb[lid.y][lid.x] = vb;
        workgroupBarrier();
        for (var i = 0u; i < 16u; i = i + 1u) {
            acc = acc + ta[lid.y][i] * tb[lid.x][i];
        }
        workgroupBarrier();
    }
    if (row < p.rows_a && col < p.rows_b) {
        out[row * p.rows_b + col] = acc;
    }
}
"#;

struct Gpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::ComputePipeline,
    name: String,
    /// Largest storage binding we may use, in bytes.
    max_binding: u64,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Params {
    rows_a: u32,
    rows_b: u32,
    k: u32,
    _pad: u32,
}

impl Gpu {
    fn new() -> Option<Gpu> {
        pollster::block_on(Self::init())
    }

    async fn init() -> Option<Gpu> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                ..Default::default()
            })
            .await
            .ok()?;
        let info = adapter.get_info();
        if info.device_type == wgpu::DeviceType::Cpu {
            return None;
        }
        let limits = adapter.limits();
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("lexis"),
                required_limits: limits.clone(),
                ..Default::default()
            })
            .await
            .ok()?;
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("gram"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("gram"),
            layout: None,
            module: &module,
            entry_point: Some("main"),
            compilation_options: Default::default(),
            cache: None,
        });
        let max_binding = (limits.max_storage_buffer_binding_size as u64).min(limits.max_buffer_size);
        Some(Gpu { device, queue, pipeline, name: format!("{} ({:?})", info.name, info.backend), max_binding })
    }

    /// Upload a row-major `rows × k` matrix once so it can be reused.
    fn upload(&self, data: &[f32]) -> wgpu::Buffer {
        self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("matrix"),
            contents: bytemuck::cast_slice(data),
            usage: wgpu::BufferUsages::STORAGE,
        })
    }

    /// out = A · Bᵀ, `rows_a × rows_b`, for uploaded A (`rows_a × k`) and B.
    fn block(&self, a: &wgpu::Buffer, rows_a: u32, b: &wgpu::Buffer, rows_b: u32, k: u32) -> Vec<f32> {
        let out_bytes = rows_a as u64 * rows_b as u64 * 4;
        let out = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("out"),
            size: out_bytes,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let staging = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("staging"),
            size: out_bytes,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let params = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("params"),
            contents: bytemuck::bytes_of(&Params { rows_a, rows_b, k, _pad: 0 }),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let layout = self.pipeline.get_bind_group_layout(0);
        let bind = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("gram"),
            layout: &layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: a.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: b.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 2, resource: out.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 3, resource: params.as_entire_binding() },
            ],
        });
        let mut enc = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_compute_pass(&Default::default());
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &bind, &[]);
            pass.dispatch_workgroups(rows_b.div_ceil(16), rows_a.div_ceil(16), 1);
        }
        enc.copy_buffer_to_buffer(&out, 0, &staging, 0, out_bytes);
        self.queue.submit([enc.finish()]);

        let (tx, rx) = mpsc::channel();
        staging.map_async(wgpu::MapMode::Read, .., move |r| {
            let _ = tx.send(r);
        });
        let _ = self.device.poll(wgpu::PollType::Wait { submission_index: None, timeout: None });
        rx.recv().expect("gpu map callback").expect("gpu map");
        let view = staging.get_mapped_range(..).expect("mapped range");
        let v = bytemuck::cast_slice::<u8, f32>(&view).to_vec();
        drop(view);
        staging.unmap();
        v
    }
}

pub struct GpuSimilarity {
    gpu: Gpu,
}

impl GpuSimilarity {
    /// `None` when no hardware adapter is available.
    pub fn new() -> Option<Self> {
        Gpu::new().map(|gpu| GpuSimilarity { gpu })
    }

    fn densify(rows: &[Row], dim: usize) -> Vec<f32> {
        let mut dense = vec![0f32; rows.len() * dim];
        for (i, row) in rows.iter().enumerate() {
            for &(c, w) in row {
                dense[i * dim + c as usize] = w;
            }
        }
        dense
    }
}

impl SimilarityEngine for GpuSimilarity {
    fn knn(&self, rows: &[Row], dim: usize, k: usize) -> Vec<Row> {
        let g = &self.gpu;
        let n = rows.len();
        // Chunk so both the input slab and the output block fit one binding.
        let mut chunk = 4096usize;
        while chunk > 64 && ((chunk * dim * 4) as u64 > g.max_binding || (chunk * chunk * 4) as u64 > g.max_binding) {
            chunk /= 2;
        }
        let starts: Vec<usize> = (0..n).step_by(chunk).collect();
        let bufs: Vec<(wgpu::Buffer, usize)> = starts
            .iter()
            .map(|&s| {
                let e = (s + chunk).min(n);
                (g.upload(&Self::densify(&rows[s..e], dim)), e - s)
            })
            .collect();
        let mut out: Vec<TopK> = (0..n).map(|_| TopK::new(k)).collect();
        for (ci, (ba, na)) in bufs.iter().enumerate() {
            let sa = starts[ci];
            for (cj, (bb, nb)) in bufs.iter().enumerate() {
                let sb = starts[cj];
                let block = g.block(ba, *na as u32, bb, *nb as u32, dim as u32);
                out[sa..sa + na].par_iter_mut().enumerate().for_each(|(i, top)| {
                    let r = sa + i;
                    for (j, &s) in block[i * nb..(i + 1) * nb].iter().enumerate() {
                        if sb + j != r && s > 0.0 {
                            top.push((sb + j) as u32, s);
                        }
                    }
                });
            }
        }
        out.into_iter().map(TopK::into_row).collect()
    }

    fn gram(&self, rows: &[Row], dim: usize) -> Vec<f32> {
        let n = rows.len();
        let fits = ((n * dim * 4) as u64) <= self.gpu.max_binding && ((n * n * 4) as u64) <= self.gpu.max_binding;
        if n == 0 || !fits {
            return CpuSimilarity.gram(rows, dim);
        }
        let b = self.gpu.upload(&Self::densify(rows, dim));
        self.gpu.block(&b, n as u32, &b, n as u32, dim as u32)
    }

    fn describe(&self) -> String {
        self.gpu.name.clone()
    }

    fn accelerated(&self) -> bool {
        true
    }
}
