//! Player names drawn at display resolution after scaling the world and before the hand and HUD.
use super::{ENTITY_ATTRIBUTES, Vertex, entity_shader, linear_blend, reuse, upload::Uploads};

pub(super) struct PlayerLabels {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    projection: wgpu::Buffer,
    vertices: Option<wgpu::Buffer>,
    binding: Option<(wgpu::TextureView, wgpu::BindGroup)>,
}

impl PlayerLabels {
    pub fn new(
        device: &wgpu::Device,
        kept: &reuse::On<'_>,
        entities: &wgpu::BindGroupLayout,
        format: wgpu::TextureFormat,
    ) -> Self {
        let layout = kept.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Player label inputs"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
            ],
        });
        let pipeline_layout = kept.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Player label layout"),
            bind_group_layouts: &[Some(entities), Some(&layout)],
            ..Default::default()
        });
        let shader = kept.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Player labels"),
            source: wgpu::ShaderSource::Wgsl(
                (entity_shader() + include_str!("player_labels.wgsl")).into(),
            ),
        });
        let pipeline = kept.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Display-resolution player labels"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_player_label"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: size_of::<Vertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &ENTITY_ATTRIBUTES,
                })],
            },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_player_label"),
                compilation_options: wgpu::PipelineCompilationOptions {
                    constants: &linear_blend::frame_constants(format, false),
                    ..Default::default()
                },
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let projection = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Player label projection"),
            size: 64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            pipeline,
            layout,
            projection,
            vertices: None,
            binding: None,
        }
    }

    pub fn forget_depth(&mut self) {
        self.binding = None;
    }

    pub fn prepare(
        &mut self,
        device: &wgpu::Device,
        uploads: &mut Uploads,
        encoder: &mut wgpu::CommandEncoder,
        vertices: &[Vertex],
        projection: glam::Mat4,
        depth: &wgpu::TextureView,
    ) {
        let bytes = bytemuck::cast_slice(vertices);
        if self
            .vertices
            .as_ref()
            .is_none_or(|buffer| buffer.size() < bytes.len() as u64)
        {
            self.vertices = Some(device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Player label vertices"),
                size: (bytes.len() as u64).next_power_of_two(),
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        uploads.buffer(encoder, self.vertices.as_ref().unwrap(), 0, bytes);
        uploads.buffer(
            encoder,
            &self.projection,
            0,
            bytemuck::bytes_of(&projection.to_cols_array()),
        );
        if self
            .binding
            .as_ref()
            .is_none_or(|(previous, _)| previous != depth)
        {
            self.binding = Some((
                depth.clone(),
                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("Player label scene depth"),
                    layout: &self.layout,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 2,
                            resource: self.projection.as_entire_binding(),
                        },
                        wgpu::BindGroupEntry {
                            binding: 3,
                            resource: wgpu::BindingResource::TextureView(depth),
                        },
                    ],
                }),
            ));
        }
    }

    pub fn draw(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        entities: &wgpu::BindGroup,
        indices: &wgpu::Buffer,
        quads: u32,
    ) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Display-resolution player labels"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, entities, &[]);
        pass.set_bind_group(1, &self.binding.as_ref().unwrap().1, &[]);
        pass.set_vertex_buffer(0, self.vertices.as_ref().unwrap().slice(..));
        pass.set_index_buffer(indices.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(0..6 * quads, 0, 0..1);
    }
}
