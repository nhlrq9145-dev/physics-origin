//! WebGPU (`wgpu`) Custom Render Pipelines for Real-Time Physics-Formula Shaders inside `egui_wgpu`.
//! Automatically adapts output color encoding to `render_state.target_format.is_srgb()` for 1:1 color match with egui!

use bytemuck::{Pod, Zeroable};
use eframe::egui;
use eframe::egui_wgpu::{self, wgpu};
use std::sync::Arc;

pub const QUANTUM_MAX_CELLS: usize = 256 * 256;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct QuantumUniforms {
    pub viewport: [f32; 4],
    pub camera: [f32; 4],
    pub bg_color: [f32; 4],
    pub grid_color: [f32; 4],
    pub accent_color: [f32; 4],
    pub style_params: [f32; 4],
    pub domain_params: [f32; 4], // half_extent, grid_n, max_density, viz_mode
    pub extra_params: [f32; 4],  // show_grid, show_potential, v_scale, has_state
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct SpacetimeUniforms {
    pub viewport: [f32; 4],
    pub camera: [f32; 4],
    pub bg_color: [f32; 4],    // rgb = canvas color, a = 1.0 if target is sRGB else 0.0
    pub grid_color: [f32; 4],  // rgb = major grid color, a = effective major grid opacity
    pub accent_color: [f32; 4],
    pub style_params: [f32; 4], // x = shader_style_id, yzw = axis_tint rgb
    pub bh1: [f32; 4],
    pub bh2: [f32; 4],
    pub gw_params: [f32; 4],
    pub cosmo_params: [f32; 4],
    pub mode_flags: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct WaveUniforms {
    pub viewport: [f32; 4],
    pub camera: [f32; 4],
    pub bg_color: [f32; 4],    // rgb = canvas color, a = 1.0 if target is sRGB else 0.0
    pub grid_color: [f32; 4],  // rgb = major grid color, a = effective major grid opacity
    pub style_params: [f32; 4], // x = shader_style_id, yzw = axis_tint rgb
    pub fluid_params: [f32; 4],
    pub emitters_pos: [[f32; 4]; 8],
    pub emitters_vel: [[f32; 4]; 8],
}

pub struct GpuFieldResources {
    pub target_is_srgb: bool,

    pub spacetime_pipeline: wgpu::RenderPipeline,
    pub spacetime_buffer: wgpu::Buffer,
    pub spacetime_bind_group: wgpu::BindGroup,

    pub wave_pipeline: wgpu::RenderPipeline,
    pub wave_buffer: wgpu::Buffer,
    pub wave_bind_group: wgpu::BindGroup,

    pub quantum_pipeline: wgpu::RenderPipeline,
    pub quantum_uniform_buffer: wgpu::Buffer,
    pub quantum_storage_buffer: wgpu::Buffer,
    pub quantum_bind_group: wgpu::BindGroup,
}

impl GpuFieldResources {
    pub fn init(render_state: &egui_wgpu::RenderState) {
        let device = &render_state.device;
        let target_format = render_state.target_format;
        let target_is_srgb = target_format.is_srgb();

        // Build both real-time formula shader pipelines
        let build = |label: &str, wgsl: &str, buf_size: u64| {
            let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(label),
                source: wgpu::ShaderSource::Wgsl(wgsl.into()),
            });
            let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: buf_size,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some(label),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });
            let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some(label),
                layout: &bgl,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: buffer.as_entire_binding(),
                }],
            });
            let pl_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some(label),
                bind_group_layouts: &[&bgl],
                push_constant_ranges: &[],
            });
            let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&pl_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: "vs_main",
                    buffers: &[],
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: "fs_main",
                    targets: &[Some(wgpu::ColorTargetState {
                        format: target_format,
                        blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview: None,
                cache: None,
            });
            (pipeline, buffer, bind_group)
        };

        let (spacetime_pipeline, spacetime_buffer, spacetime_bind_group) = build(
            "spacetime_field_wgsl",
            include_str!("shaders/spacetime_field.wgsl"),
            std::mem::size_of::<SpacetimeUniforms>() as u64,
        );
        let (wave_pipeline, wave_buffer, wave_bind_group) = build(
            "wave_field_wgsl",
            include_str!("shaders/wave_field.wgsl"),
            std::mem::size_of::<WaveUniforms>() as u64,
        );

        // Build Quantum 2D Wavefunction Shader Pipeline (Uniform + 256×256 Storage Buffer)
        let q_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("quantum_field_wgsl"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/quantum_field.wgsl").into()),
        });
        let quantum_uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("quantum_uniform_buffer"),
            size: std::mem::size_of::<QuantumUniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let quantum_storage_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("quantum_storage_buffer"),
            size: (QUANTUM_MAX_CELLS * std::mem::size_of::<[f32; 4]>()) as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let q_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("quantum_bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let quantum_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("quantum_bg"),
            layout: &q_bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: quantum_uniform_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: quantum_storage_buffer.as_entire_binding(),
                },
            ],
        });
        let q_pl_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("quantum_pl_layout"),
            bind_group_layouts: &[&q_bgl],
            push_constant_ranges: &[],
        });
        let quantum_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("quantum_field_pipeline"),
            layout: Some(&q_pl_layout),
            vertex: wgpu::VertexState {
                module: &q_shader,
                entry_point: "vs_main",
                buffers: &[],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &q_shader,
                entry_point: "fs_main",
                targets: &[Some(wgpu::ColorTargetState {
                    format: target_format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        render_state
            .renderer
            .write()
            .callback_resources
            .insert(GpuFieldResources {
                target_is_srgb,
                spacetime_pipeline,
                spacetime_buffer,
                spacetime_bind_group,
                wave_pipeline,
                wave_buffer,
                wave_bind_group,
                quantum_pipeline,
                quantum_uniform_buffer,
                quantum_storage_buffer,
                quantum_bind_group,
            });
    }
}

pub struct SpacetimeShaderCallback {
    pub uniforms: SpacetimeUniforms,
}

impl egui_wgpu::CallbackTrait for SpacetimeShaderCallback {
    fn prepare(
        &self,
        _device: &wgpu::Device,
        queue: &wgpu::Queue,
        _screen_descriptor: &egui_wgpu::ScreenDescriptor,
        _egui_encoder: &mut wgpu::CommandEncoder,
        callback_resources: &mut egui_wgpu::CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        if let Some(res) = callback_resources.get::<GpuFieldResources>() {
            let mut u = self.uniforms;
            u.bg_color[3] = if res.target_is_srgb { 1.0 } else { 0.0 };
            queue.write_buffer(&res.spacetime_buffer, 0, bytemuck::bytes_of(&u));
        }
        Vec::new()
    }

    fn paint(
        &self,
        _info: egui::PaintCallbackInfo,
        render_pass: &mut wgpu::RenderPass<'static>,
        callback_resources: &egui_wgpu::CallbackResources,
    ) {
        if let Some(res) = callback_resources.get::<GpuFieldResources>() {
            render_pass.set_pipeline(&res.spacetime_pipeline);
            render_pass.set_bind_group(0, &res.spacetime_bind_group, &[]);
            render_pass.draw(0..3, 0..1);
        }
    }
}

pub struct WaveShaderCallback {
    pub uniforms: WaveUniforms,
}

impl egui_wgpu::CallbackTrait for WaveShaderCallback {
    fn prepare(
        &self,
        _device: &wgpu::Device,
        queue: &wgpu::Queue,
        _screen_descriptor: &egui_wgpu::ScreenDescriptor,
        _egui_encoder: &mut wgpu::CommandEncoder,
        callback_resources: &mut egui_wgpu::CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        if let Some(res) = callback_resources.get::<GpuFieldResources>() {
            let mut u = self.uniforms;
            u.bg_color[3] = if res.target_is_srgb { 1.0 } else { 0.0 };
            queue.write_buffer(&res.wave_buffer, 0, bytemuck::bytes_of(&u));
        }
        Vec::new()
    }

    fn paint(
        &self,
        _info: egui::PaintCallbackInfo,
        render_pass: &mut wgpu::RenderPass<'static>,
        callback_resources: &egui_wgpu::CallbackResources,
    ) {
        if let Some(res) = callback_resources.get::<GpuFieldResources>() {
            render_pass.set_pipeline(&res.wave_pipeline);
            render_pass.set_bind_group(0, &res.wave_bind_group, &[]);
            render_pass.draw(0..3, 0..1);
        }
    }
}

pub struct QuantumShaderCallback {
    pub uniforms: QuantumUniforms,
    pub field_data: Arc<Vec<[f32; 4]>>,
}

impl egui_wgpu::CallbackTrait for QuantumShaderCallback {
    fn prepare(
        &self,
        _device: &wgpu::Device,
        queue: &wgpu::Queue,
        _screen_descriptor: &egui_wgpu::ScreenDescriptor,
        _egui_encoder: &mut wgpu::CommandEncoder,
        callback_resources: &mut egui_wgpu::CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        if let Some(res) = callback_resources.get::<GpuFieldResources>() {
            let mut u = self.uniforms;
            u.bg_color[3] = if res.target_is_srgb { 1.0 } else { 0.0 };
            queue.write_buffer(&res.quantum_uniform_buffer, 0, bytemuck::bytes_of(&u));
            let n_copy = self.field_data.len().min(QUANTUM_MAX_CELLS);
            if n_copy > 0 {
                queue.write_buffer(
                    &res.quantum_storage_buffer,
                    0,
                    bytemuck::cast_slice(&self.field_data[..n_copy]),
                );
            }
        }
        Vec::new()
    }

    fn paint(
        &self,
        _info: egui::PaintCallbackInfo,
        render_pass: &mut wgpu::RenderPass<'static>,
        callback_resources: &egui_wgpu::CallbackResources,
    ) {
        if let Some(res) = callback_resources.get::<GpuFieldResources>() {
            render_pass.set_pipeline(&res.quantum_pipeline);
            render_pass.set_bind_group(0, &res.quantum_bind_group, &[]);
            render_pass.draw(0..3, 0..1);
        }
    }
}
