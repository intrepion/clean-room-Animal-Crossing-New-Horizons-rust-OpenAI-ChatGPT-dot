use driftwillow_desktop::bench::BenchPanel;
use driftwillow_desktop::clock::{Clock, Visual};
use driftwillow_desktop::hud::Hud;
use driftwillow_desktop::journal::JournalPanel;
use driftwillow_desktop::pocket::PocketPanel;
use driftwillow_desktop::resident::ResidentPanel;
use driftwillow_desktop::room::{camera as room_camera, cottage};
use driftwillow_desktop::savefile::SaveSlot;
use driftwillow_desktop::shop::ShopPanel;
use driftwillow_desktop::storage::StoragePanel;
use driftwillow_desktop::terrain_season;
use driftwillow_desktop::trade::TradePanel;
use driftwillow_desktop::{Mesh, Motion, View, actor_for};
use driftwillow_world::{Action, Pickup, World, calendar::CivilTime};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use wgpu::util::DeviceExt;
use winit::{
    application::ApplicationHandler,
    dpi::{LogicalSize, PhysicalSize},
    event::{ElementState, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{Window, WindowId},
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const STEP: Duration = Duration::from_nanos(16_666_667);
fn buffer(device: &wgpu::Device, mesh: &Mesh) -> wgpu::Buffer {
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("Island mesh"),
        contents: &mesh.bytes,
        usage: wgpu::BufferUsages::VERTEX,
    })
}
fn depth(device: &wgpu::Device, size: PhysicalSize<u32>) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("Island depth"),
            size: wgpu::Extent3d {
                width: size.width.max(1),
                height: size.height.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth24Plus,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
        .create_view(&Default::default())
}
struct GpuScene {
    visual: Visual,
    size: PhysicalSize<u32>,
    pipeline: wgpu::RenderPipeline,
    hud_pipeline: wgpu::RenderPipeline,
    hud: Option<(Hud, wgpu::Buffer, u32)>,
    depth: wgpu::TextureView,
    mesh: wgpu::Buffer,
    count: u32,
    actor: wgpu::Buffer,
    actor_count: u32,
    outfit: u8,
    uniforms: [wgpu::Buffer; 2],
    groups: [wgpu::BindGroup; 2],
}
impl GpuScene {
    fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        size: PhysicalSize<u32>,
        world: &World,
    ) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Rolling island"),
            source: wgpu::ShaderSource::Wgsl(include_str!("island.wgsl").into()),
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Island native pipeline"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 24,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0=>Float32x3,1=>Float32x3],
                })],
                compilation_options: Default::default(),
            },
            primitive: Default::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth24Plus,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::LessEqual),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        });
        let hud_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Original bitmap HUD"),
            source: wgpu::ShaderSource::Wgsl(include_str!("hud.wgsl").into()),
        });
        let hud_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Screen space HUD"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &hud_shader,
                entry_point: Some("vs"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 24,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0=>Float32x3,1=>Float32x3],
                })],
                compilation_options: Default::default(),
            },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &hud_shader,
                entry_point: Some("fs"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        });
        let uniforms = std::array::from_fn(|_| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Camera"),
                size: 48,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        });
        let groups = std::array::from_fn(|i| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("Camera binding"),
                layout: &pipeline.get_bind_group_layout(0),
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniforms[i].as_entire_binding(),
                }],
            })
        });
        let visual = Visual::at(
            world,
            CivilTime::new(2027, 1, 1, 12, 0).expect("preview civil time"),
        );
        let m = if world.room().is_some() {
            cottage(world)
        } else {
            terrain_season(world, visual.season)
        };
        let count = m.count();
        let mesh = buffer(device, &m);
        let a = actor_for(world.wardrobe());
        let actor_count = a.count();
        let actor = buffer(device, &a);

        let depth = depth(device, size);
        Self {
            visual,
            size,
            pipeline,
            hud_pipeline,
            hud: None,
            depth,
            mesh,
            count,
            actor,
            actor_count,
            outfit: world.wardrobe(),
            uniforms,
            groups,
        }
    }
    fn resize(&mut self, device: &wgpu::Device, size: PhysicalSize<u32>) {
        self.size = size;
        self.depth = depth(device, size);
        self.hud = None;
    }
    fn rebuild(&mut self, device: &wgpu::Device, world: &World) {
        let m = if world.room().is_some() {
            cottage(world)
        } else {
            terrain_season(world, self.visual.season)
        };
        self.count = m.count();
        self.mesh = buffer(device, &m);
        if self.outfit != world.wardrobe() {
            self.outfit = world.wardrobe();
            let a = actor_for(self.outfit);
            self.actor_count = a.count();
            self.actor = buffer(device, &a);
        }
    }
    fn update_hud(&mut self, device: &wgpu::Device, hud: Hud) {
        if self
            .hud
            .as_ref()
            .is_some_and(|(previous, _, _)| *previous == hud)
        {
            return;
        }
        let mesh = hud.mesh(self.size.width, self.size.height);
        self.hud = Some((hud, buffer(device, &mesh), mesh.count()));
    }
    fn render(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        target: &wgpu::TextureView,
        world: &World,
        view: View,
    ) {
        let sky = if let Some(room) = world.room() {
            queue.write_buffer(
                &self.uniforms[0],
                0,
                &room_camera(world, self.size.width, self.size.height, [0., 0., 0.]),
            );
            queue.write_buffer(
                &self.uniforms[1],
                0,
                &room_camera(
                    world,
                    self.size.width,
                    self.size.height,
                    [room.x as f32 / 1000., 0., room.z as f32 / 1000.],
                ),
            );
            [0.14, 0.19, 0.17]
        } else {
            let camera = [world.x as f32 / 1000., world.z as f32 / 1000.];
            queue.write_buffer(
                &self.uniforms[0],
                0,
                &view.lit_uniform(
                    self.size.width,
                    self.size.height,
                    camera,
                    [0., 0., 0.],
                    self.visual.ambient,
                ),
            );
            queue.write_buffer(
                &self.uniforms[1],
                0,
                &view.lit_uniform(
                    self.size.width,
                    self.size.height,
                    camera,
                    [camera[0], 0., camera[1]],
                    self.visual.ambient,
                ),
            );
            self.visual.sky
        };
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Island frame"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: f64::from(sky[0]),
                            g: f64::from(sky[1]),
                            b: f64::from(sky[2]),
                            a: 1.,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.pipeline);
            for (i, mesh, count) in [
                (0, &self.mesh, self.count),
                (1, &self.actor, self.actor_count),
            ] {
                pass.set_bind_group(0, &self.groups[i], &[]);
                pass.set_vertex_buffer(0, mesh.slice(..));
                pass.draw(0..count, 0..1);
            }
        }
        if let Some((_, mesh, count)) = &self.hud {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Island HUD"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.hud_pipeline);
            pass.set_vertex_buffer(0, mesh.slice(..));
            pass.draw(0..*count, 0..1);
        }
        queue.submit([encoder.finish()]);
    }
}
struct Graphics {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    scene: GpuScene,
    size: PhysicalSize<u32>,
}
impl Graphics {
    async fn new(window: Arc<Window>, event: &ActiveEventLoop, world: &World) -> Result<Self> {
        let instance =
            wgpu::Instance::new(wgpu::InstanceDescriptor::new_with_display_handle_from_env(
                Box::new(event.owned_display_handle()),
            ));
        let surface = instance.create_surface(window.clone())?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await?;
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor::default())
            .await?;
        let size = window.inner_size();
        let config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .ok_or("No surface format")?;
        surface.configure(&device, &config);

        let scene = GpuScene::new(&device, config.format, size, world);
        Ok(Self {
            window,
            surface,
            device,
            queue,
            config,
            scene,
            size,
        })
    }
    fn resize(&mut self, size: PhysicalSize<u32>) {
        self.size = size;
        if size.width == 0 || size.height == 0 {
            return;
        }
        self.config.width = size.width;
        self.config.height = size.height;
        self.surface.configure(&self.device, &self.config);
        self.scene.resize(&self.device, size);
        self.window.request_redraw();
    }
    fn rebuild(&mut self, world: &World) {
        self.scene.rebuild(&self.device, world);
    }
    fn draw(&mut self, world: &World, view: View, hud: Hud) -> Result<()> {
        if self.size.width == 0 || self.size.height == 0 {
            return Ok(());
        }
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t)
            | wgpu::CurrentSurfaceTexture::Suboptimal(t) => t,
            wgpu::CurrentSurfaceTexture::Outdated => {
                self.surface.configure(&self.device, &self.config);
                self.window.request_redraw();
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
                return Ok(());
            }
            _ => return Err("Island surface unavailable".into()),
        };

        self.scene.update_hud(&self.device, hud);
        self.scene.render(
            &self.device,
            &self.queue,
            &frame.texture.create_view(&Default::default()),
            world,
            view,
        );
        self.queue.present(frame);
        Ok(())
    }
}
fn readback(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    target: &wgpu::Texture,
    size: PhysicalSize<u32>,
) -> Result<Vec<u8>> {
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("Offscreen island readback"),
        size: u64::from(size.width) * u64::from(size.height) * 4,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    encoder.copy_texture_to_buffer(
        target.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(size.width * 4),
                rows_per_image: Some(size.height),
            },
        },
        wgpu::Extent3d {
            width: size.width,
            height: size.height,
            depth_or_array_layers: 1,
        },
    );
    queue.submit([encoder.finish()]);
    let slice = buffer.slice(..);
    let (send, receive) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| {
        let _ = send.send(result);
    });
    device.poll(wgpu::PollType::wait_indefinitely())?;
    receive.recv()??;
    let mapped = slice.get_mapped_range()?;
    Ok(mapped.to_vec())
}
async fn render_test() -> Result<()> {
    let instance =
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions::default())
        .await?;
    let (device, queue) = adapter
        .request_device(&wgpu::DeviceDescriptor::default())
        .await?;
    let size = PhysicalSize::new(256, 192);
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("Offscreen island scene"),
        size: wgpu::Extent3d {
            width: size.width,
            height: size.height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let target_view = target.create_view(&Default::default());
    let mut world = World::new(42);
    let mut scene = GpuScene::new(&device, format, size, &world);
    scene.render(&device, &queue, &target_view, &world, View::Island);
    let first = readback(&device, &queue, &target, size)?;
    scene.render(&device, &queue, &target_view, &world, View::Island);
    let repeat = readback(&device, &queue, &target, size)?;
    scene.render(&device, &queue, &target_view, &world, View::Overhead);
    let overhead = readback(&device, &queue, &target, size)?;
    for _ in 0..10 {
        world.step(100, 0, true);
    }
    scene.render(&device, &queue, &target_view, &world, View::Island);
    let moved = readback(&device, &queue, &target, size)?;
    scene.visual = Visual::at(
        &world,
        CivilTime::new(2027, 1, 1, 22, 0).expect("night test"),
    );
    scene.render(&device, &queue, &target_view, &world, View::Island);
    let night = readback(&device, &queue, &target, size)?;
    if night == moved {
        return Err("Night lighting did not change frame".into());
    }
    let time = CivilTime::new(2027, 1, 1, 22, 0).expect("HUD time");
    let hud = Hud::new(&world, time, View::Island, false, false);
    scene.update_hud(&device, hud);
    scene.render(&device, &queue, &target_view, &world, View::Island);
    let overlay = readback(&device, &queue, &target, size)?;
    let saved_buffer = scene.hud.as_ref().expect("HUD buffer").1.clone();
    scene.update_hud(&device, hud);
    if scene.hud.as_ref().expect("HUD buffer").1 != saved_buffer {
        return Err("Unchanged HUD was uploaded again".into());
    }
    scene.render(&device, &queue, &target_view, &world, View::Island);
    let overlay_repeat = readback(&device, &queue, &target, size)?;
    scene.update_hud(
        &device,
        Hud {
            paused: true,
            ..hud
        },
    );
    scene.render(&device, &queue, &target_view, &world, View::Island);
    let paused_overlay = readback(&device, &queue, &target, size)?;
    if overlay == night
        || overlay != overlay_repeat
        || overlay == paused_overlay
        || overlay[(size.width * size.height * 4 / 2) as usize..]
            != night[(size.width * size.height * 4 / 2) as usize..]
    {
        return Err("HUD composition invariant failed".into());
    }
    scene.update_hud(
        &device,
        Hud {
            pocket: Some(PocketPanel::new(&world, 0)),
            ..hud
        },
    );
    scene.render(&device, &queue, &target_view, &world, View::Island);
    let pockets = readback(&device, &queue, &target, size)?;
    if pockets == overlay || pockets == paused_overlay {
        return Err("Pocket panel did not render".into());
    }
    scene.update_hud(
        &device,
        Hud {
            bench: Some(BenchPanel::new(&world, 0)),
            ..hud
        },
    );
    scene.render(&device, &queue, &target_view, &world, View::Island);
    let bench = readback(&device, &queue, &target, size)?;
    if bench == pockets || bench == overlay {
        return Err("Workbench panel did not render".into());
    }
    let mut indoor =
        World::load_hex(include_str!("../../../web/tests/fixtures/dw36-cottage.hex").trim())
            .map_err(|_| "Cottage fixture invalid")?;
    let mut indoor_scene = GpuScene::new(&device, format, size, &indoor);
    indoor_scene.render(&device, &queue, &target_view, &indoor, View::Island);
    let inside = readback(&device, &queue, &target, size)?;
    let indoor_geometry = indoor_scene.mesh.clone();
    for _ in 0..12 {
        indoor.step(0, -100, false);
    }
    indoor_scene.render(&device, &queue, &target_view, &indoor, View::Vista);
    let walked = readback(&device, &queue, &target, size)?;
    if inside == first || inside == walked || indoor_scene.mesh != indoor_geometry {
        return Err("Indoor scene or movement invariant failed".into());
    }
    let expanded = World::load_hex(
        include_str!("../../../web/tests/fixtures/dw37-expanded-cottage.hex").trim(),
    )
    .map_err(|_| "Cottage fixture invalid")?;
    indoor_scene.rebuild(&device, &expanded);
    indoor_scene.render(&device, &queue, &target_view, &expanded, View::Island);
    let larger = readback(&device, &queue, &target, size)?;
    if larger == walked || larger == inside {
        return Err("Expanded cottage image did not change".into());
    }
    scene.update_hud(
        &device,
        Hud {
            trade: Some(TradePanel::new(&world, 0, 0)),
            ..hud
        },
    );
    scene.render(&device, &queue, &target_view, &world, View::Island);
    let trade = readback(&device, &queue, &target, size)?;
    if trade == bench || trade == pockets || trade == overlay {
        return Err("Trade review panel didn't render".into());
    }
    scene.update_hud(
        &device,
        Hud {
            shop: Some(ShopPanel::new(&world, 0)),
            ..hud
        },
    );
    scene.render(&device, &queue, &target_view, &world, View::Island);
    let shop = readback(&device, &queue, &target, size)?;
    if shop == trade || shop == bench {
        return Err("Improvement counter did not render".into());
    }
    scene.update_hud(
        &device,
        Hud {
            journal: Some(JournalPanel::new(&world, 0, false)),
            ..hud
        },
    );
    scene.render(&device, &queue, &target_view, &world, View::Island);
    let journal = readback(&device, &queue, &target, size)?;
    scene.update_hud(
        &device,
        Hud {
            journal: Some(JournalPanel::new(&world, 0, true)),
            ..hud
        },
    );
    scene.render(&device, &queue, &target_view, &world, View::Island);
    let museum = readback(&device, &queue, &target, size)?;
    if journal == shop || museum == journal {
        return Err("Journal pages did not render".into());
    }
    let mut donation =
        World::load_hex(include_str!("../../../web/tests/fixtures/dw21-fossil-counter.hex").trim())
            .map_err(|_| "Donation fixture invalid")?;
    let panel = JournalPanel::new(&donation, 2, true);
    scene.update_hud(
        &device,
        Hud {
            journal: Some(panel),
            ..hud
        },
    );
    scene.render(&device, &queue, &target_view, &world, View::Island);
    let reviewed = readback(&device, &queue, &target, size)?;
    if panel.activate(&mut donation) != 1 {
        return Err("Donation failed".into());
    }
    scene.update_hud(
        &device,
        Hud {
            journal: Some(JournalPanel::new(&donation, 2, true)),
            ..hud
        },
    );
    scene.render(&device, &queue, &target_view, &world, View::Island);
    let displayed = readback(&device, &queue, &target, size)?;
    if displayed == reviewed {
        return Err("Donation status did not redraw".into());
    }
    let mut chest =
        World::load_hex(include_str!("../../../web/tests/fixtures/dw38-stored-shell.hex").trim())
            .map_err(|_| "Chest fixture invalid")?;
    let panel = StoragePanel::new(&chest, 0, 1, false);
    scene.update_hud(
        &device,
        Hud {
            storage: Some(panel),
            ..hud
        },
    );
    scene.render(&device, &queue, &target_view, &world, View::Island);
    let stored = readback(&device, &queue, &target, size)?;
    if panel.activate(&mut chest) != 1 {
        return Err("Native chest transfer failed".into());
    }
    scene.update_hud(
        &device,
        Hud {
            storage: Some(StoragePanel::new(&chest, 0, 1, false)),
            ..hud
        },
    );
    scene.render(&device, &queue, &target_view, &world, View::Island);
    let withdrawn = readback(&device, &queue, &target, size)?;
    if stored == withdrawn {
        return Err("Native chest transfer failed redraw".into());
    }
    let mut neighbor = World::new(42);
    neighbor.x = 18500;
    neighbor.z = 15250;
    neighbor.facing = (0, -1);
    neighbor.refresh_day(time);
    let before = ResidentPanel::new(&neighbor, time, 0);
    scene.update_hud(
        &device,
        Hud {
            resident: Some(before),
            ..hud
        },
    );
    scene.render(&device, &queue, &target_view, &world, View::Island);
    let greeting = readback(&device, &queue, &target, size)?;
    if ResidentPanel::greet(&mut neighbor) != 1 {
        return Err("Native greeting failed".into());
    }
    scene.update_hud(
        &device,
        Hud {
            resident: Some(ResidentPanel::new(&neighbor, time, 0)),
            ..hud
        },
    );
    scene.render(&device, &queue, &target_view, &world, View::Island);
    let greeted = readback(&device, &queue, &target, size)?;
    if greeted == greeting {
        return Err("Resident greeting status did not redraw".into());
    }
    let distinct = first
        .as_chunks::<4>()
        .0
        .iter()
        .copied()
        .collect::<std::collections::BTreeSet<_>>()
        .len();
    if distinct < 10
        || first != repeat
        || first == overhead
        || first == moved
        || !first.as_chunks::<4>().0.iter().all(|pixel| pixel[3] == 255)
    {
        return Err("Offscreen island frames failed image invariants".into());
    }
    println!(
        "Offscreen island verified: backend={:?}, device_type={:?}, {} opaque colors, repeat/camera/movement/night/HUD/pockets/workbench/cottage/trade/shop/journal/donation/chest/resident checks passed",
        adapter.get_info().backend,
        adapter.get_info().device_type,
        distinct
    );
    Ok(())
}
struct App {
    world: World,
    clock: Clock,
    next_clock: Instant,
    civil: CivilTime,
    save_slot: SaveSlot,
    dirty: bool,
    close_armed: bool,
    graphics: Option<Graphics>,
    motion: Motion,
    view: View,
    paused: bool,
    pocket: Option<usize>,
    bench: Option<usize>,
    trade: Option<(usize, u32)>,
    shop: Option<usize>,
    journal: Option<(usize, bool)>,
    storage: Option<(usize, u32, bool)>,
    resident: Option<usize>,
    next: Instant,
    error: Option<String>,
}
impl ApplicationHandler for App {
    fn resumed(&mut self, event: &ActiveEventLoop) {
        if self.graphics.is_some() {
            return;
        }
        let result = (|| -> Result<Graphics> {
            let window=Arc::new(event.create_window(Window::default_attributes().with_title("Driftwillow • WASD/arrows · Shift run · F pickup · E shake · C camera · Esc pause").with_inner_size(LogicalSize::new(960,680)))?);
            pollster::block_on(Graphics::new(window, event, &self.world))
        })();
        match result {
            Ok(mut g) => {
                if let Some(visual) = self.clock.visual() {
                    g.scene.visual = visual;
                    g.rebuild(&self.world);
                }
                g.window.request_redraw();
                self.graphics = Some(g)
            }
            Err(e) => {
                self.error = Some(e.to_string());
                event.exit();
            }
        }
    }
    fn window_event(&mut self, event: &ActiveEventLoop, id: WindowId, ev: WindowEvent) {
        let Some(g) = self.graphics.as_mut() else {
            return;
        };
        if g.window.id() != id {
            return;
        }
        match ev {
            WindowEvent::CloseRequested => {
                if !self.dirty || self.close_armed || self.save_slot.save(&self.world).is_ok() {
                    event.exit();
                } else {
                    self.close_armed = true;
                    self.paused = true;
                    self.motion = Motion::default();
                    g.window.set_title(
                        "Save failed. F12 exports draft; close again to discard unsaved changes.",
                    );
                }
            }
            WindowEvent::Resized(s) => g.resize(s),
            WindowEvent::Focused(false) => {
                g.window.request_redraw();
                self.paused = true;
                self.pocket = None;
                self.bench = None;
                self.trade = None;
                self.shop = None;
                self.journal = None;
                self.storage = None;
                self.resident = None;
                self.motion = Motion::default();
                g.window.set_title("Driftwillow • Paused · Esc resumes");
                if self.dirty {
                    match self.save_slot.save(&self.world) {
                        Ok(()) => self.dirty = false,
                        Err(e) => g
                            .window
                            .set_title(&format!("Save failed: {e}. F12 exports draft.")),
                    }
                }
            }
            WindowEvent::KeyboardInput { event: key, .. } => {
                let PhysicalKey::Code(code) = key.physical_key else {
                    return;
                };
                let pressed = key.state == ElementState::Pressed;
                if let Some(cursor) = self.resident {
                    if !pressed || key.repeat {
                        return;
                    }
                    let panel = ResidentPanel::new(&self.world, self.civil, cursor);
                    match code {
                        KeyCode::Escape => {
                            self.resident = None;
                            self.motion = Motion::default();
                            self.next = Instant::now();
                        }
                        KeyCode::ArrowUp => self.resident = Some(panel.moved(-1)),
                        KeyCode::ArrowDown => self.resident = Some(panel.moved(1)),
                        KeyCode::Enter => {
                            if panel.activate(&mut self.world) == 1 {
                                self.dirty = true;
                                self.close_armed = false;
                            }
                        }
                        KeyCode::F5 | KeyCode::F12 => {}
                        _ => return,
                    }
                    g.window.request_redraw();
                    if !matches!(code, KeyCode::F5 | KeyCode::F12) {
                        return;
                    }
                }
                if let Some((cursor, amount, deposit)) = self.storage {
                    if !pressed || key.repeat {
                        return;
                    }
                    let panel = StoragePanel::new(&self.world, cursor, amount, deposit);
                    match code {
                        KeyCode::Escape => {
                            self.storage = None;
                            self.motion = Motion::default();
                            self.next = Instant::now();
                        }
                        KeyCode::ArrowUp => self.storage = Some((panel.moved(-1), amount, deposit)),
                        KeyCode::ArrowDown => {
                            self.storage = Some((panel.moved(1), amount, deposit))
                        }
                        KeyCode::ArrowLeft => {
                            self.storage = Some((cursor, panel.quantity(-1), deposit))
                        }
                        KeyCode::ArrowRight => {
                            self.storage = Some((cursor, panel.quantity(1), deposit))
                        }
                        KeyCode::PageUp => {
                            self.storage = Some((cursor, panel.quantity(10), deposit))
                        }
                        KeyCode::PageDown => {
                            self.storage = Some((cursor, panel.quantity(-10), deposit))
                        }
                        KeyCode::Tab => self.storage = Some((cursor, amount, !deposit)),
                        KeyCode::Enter => {
                            if panel.activate(&mut self.world) == 1 {
                                self.dirty = true;
                                self.close_armed = false;
                            }
                        }
                        KeyCode::F5 | KeyCode::F12 => {}
                        _ => return,
                    }
                    g.window.request_redraw();
                    if !matches!(code, KeyCode::F5 | KeyCode::F12) {
                        return;
                    }
                }
                if let Some((cursor, museum)) = self.journal {
                    if !pressed || key.repeat {
                        return;
                    }
                    let panel = JournalPanel::new(&self.world, cursor, museum);
                    match code {
                        KeyCode::KeyJ | KeyCode::Escape => {
                            self.journal = None;
                            self.motion = Motion::default();
                            self.next = Instant::now();
                        }
                        KeyCode::ArrowUp => self.journal = Some((panel.moved(-1), museum)),
                        KeyCode::ArrowDown => self.journal = Some((panel.moved(1), museum)),
                        KeyCode::Tab => self.journal = Some((cursor, !museum)),
                        KeyCode::Enter => {
                            if panel.activate(&mut self.world) == 1 {
                                self.dirty = true;
                                self.close_armed = false;
                            }
                        }
                        KeyCode::F5 | KeyCode::F12 => {}
                        _ => return,
                    }
                    g.window.request_redraw();
                    if !matches!(code, KeyCode::F5 | KeyCode::F12) {
                        return;
                    }
                }
                if let Some(cursor) = self.shop {
                    if !pressed || key.repeat {
                        return;
                    }
                    let panel = ShopPanel::new(&self.world, cursor);
                    match code {
                        KeyCode::KeyU | KeyCode::Escape => {
                            self.shop = None;
                            self.motion = Motion::default();
                            self.next = Instant::now();
                        }
                        KeyCode::ArrowUp => self.shop = Some(panel.moved(-1)),
                        KeyCode::ArrowDown => self.shop = Some(panel.moved(1)),
                        KeyCode::Enter => {
                            if ShopPanel::activate(&mut self.world, cursor) == 1 {
                                self.dirty = true;
                                self.close_armed = false;
                                g.rebuild(&self.world);
                            }
                        }
                        KeyCode::F5 | KeyCode::F12 => {}
                        _ => return,
                    }
                    g.window.request_redraw();
                    if !matches!(code, KeyCode::F5 | KeyCode::F12) {
                        return;
                    }
                }
                if let Some((cursor, mask)) = self.trade {
                    if !pressed || key.repeat {
                        return;
                    }
                    let panel = TradePanel::new(&self.world, cursor, mask);
                    match code {
                        KeyCode::KeyT | KeyCode::Escape => {
                            self.trade = None;
                            self.motion = Motion::default();
                            self.next = Instant::now();
                        }
                        KeyCode::ArrowUp => self.trade = Some((panel.moved(-1), panel.mask)),
                        KeyCode::ArrowDown => self.trade = Some((panel.moved(1), panel.mask)),
                        KeyCode::Space => self.trade = Some((panel.cursor, panel.toggled())),
                        KeyCode::Enter => {
                            if panel.activate(&mut self.world) == 1 {
                                self.trade = Some((cursor, 0));
                                self.dirty = true;
                                self.close_armed = false;
                            }
                        }
                        KeyCode::F5 | KeyCode::F12 => {}
                        _ => return,
                    }
                    g.window.request_redraw();
                    if !matches!(code, KeyCode::F5 | KeyCode::F12) {
                        return;
                    }
                }
                if let Some(cursor) = self.bench {
                    if !pressed || key.repeat {
                        return;
                    }
                    let panel = BenchPanel::new(&self.world, cursor);
                    match code {
                        KeyCode::KeyB | KeyCode::Escape => {
                            self.bench = None;
                            self.motion = Motion::default();
                            self.next = Instant::now();
                        }
                        KeyCode::ArrowUp => self.bench = Some(panel.moved(-1)),
                        KeyCode::ArrowDown => self.bench = Some(panel.moved(1)),
                        KeyCode::Enter => {
                            if BenchPanel::activate(&mut self.world, cursor)
                                == driftwillow_world::crafting::Craft::Built
                            {
                                self.dirty = true;
                                self.close_armed = false;
                            }
                        }
                        KeyCode::F5 | KeyCode::F12 => {}
                        _ => return,
                    }
                    g.window.request_redraw();
                    if !matches!(code, KeyCode::F5 | KeyCode::F12) {
                        return;
                    }
                }
                if let Some(cursor) = self.pocket {
                    if !pressed || key.repeat {
                        return;
                    }
                    let panel = PocketPanel::new(&self.world, cursor);
                    match code {
                        KeyCode::KeyI | KeyCode::Escape => {
                            self.pocket = None;
                            self.motion = Motion::default();
                            self.next = Instant::now();
                        }
                        KeyCode::ArrowLeft => self.pocket = Some(panel.moved(-1)),
                        KeyCode::ArrowRight => self.pocket = Some(panel.moved(1)),
                        KeyCode::ArrowUp => self.pocket = Some(panel.moved(-5)),
                        KeyCode::ArrowDown => self.pocket = Some(panel.moved(5)),
                        KeyCode::Enter => {
                            if PocketPanel::activate(&mut self.world, cursor) {
                                g.rebuild(&self.world);
                                self.dirty = true;
                                self.close_armed = false;
                            }
                        }
                        KeyCode::F5 | KeyCode::F12 => {}
                        _ => return,
                    }
                    g.window.request_redraw();
                    if !matches!(code, KeyCode::F5 | KeyCode::F12) {
                        return;
                    }
                }
                if self.paused
                    && !(matches!(code, KeyCode::Escape | KeyCode::F5 | KeyCode::F12)
                        && pressed
                        && !key.repeat)
                {
                    return;
                }
                match code {
                    KeyCode::KeyW | KeyCode::ArrowUp => self.motion.north = pressed,
                    KeyCode::KeyA | KeyCode::ArrowLeft => self.motion.west = pressed,
                    KeyCode::KeyS | KeyCode::ArrowDown => self.motion.south = pressed,
                    KeyCode::KeyD | KeyCode::ArrowRight => self.motion.east = pressed,
                    KeyCode::ShiftLeft | KeyCode::ShiftRight => self.motion.running = pressed,
                    KeyCode::Escape if pressed && !key.repeat => {
                        self.paused = !self.paused;
                        self.motion = Motion::default();
                        g.window.set_title(if self.paused {
                            "Driftwillow • Paused · Esc resumes"
                        } else {
                            "Driftwillow • Exploring"
                        });
                    }
                    KeyCode::F5 if pressed && !key.repeat => {
                        match self.save_slot.save(&self.world) {
                            Ok(()) => {
                                self.dirty = false;
                                self.close_armed = false;
                                g.window.set_title("Driftwillow • Island saved");
                            }
                            Err(e) => g
                                .window
                                .set_title(&format!("Save failed: {e}. F12 exports draft.")),
                        }
                    }
                    KeyCode::F12 if pressed && !key.repeat => {
                        match self.save_slot.export_draft(&self.world) {
                            Ok(path) => g
                                .window
                                .set_title(&format!("Draft exported: {}", path.display())),
                            Err(e) => g.window.set_title(&format!("Draft export failed: {e}")),
                        }
                    }
                    KeyCode::KeyJ if pressed && !key.repeat => {
                        self.journal = Some((0, false));
                        self.motion = Motion::default();
                    }
                    KeyCode::KeyU if pressed && !key.repeat && ShopPanel::can_open(&self.world) => {
                        self.shop = Some(0);
                        self.motion = Motion::default();
                    }
                    KeyCode::KeyT
                        if pressed && !key.repeat && TradePanel::can_open(&self.world) =>
                    {
                        self.trade = Some((0, 0));
                        self.motion = Motion::default();
                    }
                    KeyCode::KeyB
                        if pressed && !key.repeat && BenchPanel::can_open(&self.world) =>
                    {
                        self.bench = Some(0);
                        self.motion = Motion::default();
                    }
                    KeyCode::KeyI if pressed && !key.repeat => {
                        self.pocket = Some(0);
                        self.motion = Motion::default();
                    }
                    KeyCode::KeyQ if pressed && !key.repeat => {
                        self.world.cycle_tool(-1);
                        self.dirty = true;
                    }
                    KeyCode::KeyX if pressed && !key.repeat => {
                        self.world.cycle_tool(1);
                        self.dirty = true;
                    }
                    KeyCode::KeyP if pressed && !key.repeat => {
                        if self.world.toggle_path_mode() != 0 {
                            self.dirty = true;
                            self.close_armed = false;
                        }
                    }
                    KeyCode::Digit1 | KeyCode::Digit2 | KeyCode::Digit3
                        if pressed && !key.repeat =>
                    {
                        let style = match code {
                            KeyCode::Digit1 => 1,
                            KeyCode::Digit2 => 2,
                            _ => 3,
                        };
                        if self.world.select_path_material(style) {
                            self.dirty = true;
                            self.close_armed = false;
                        }
                    }
                    KeyCode::KeyR | KeyCode::KeyV | KeyCode::KeyO
                        if pressed && !key.repeat && self.world.room().is_some() =>
                    {
                        let result = match code {
                            KeyCode::KeyR => {
                                self.world
                                    .arrange_cottage(1 - u32::from(self.world.cottage_layout()))
                                    == 1
                            }
                            KeyCode::KeyV => self.world.cycle_room_decor() != 0,
                            _ => self.world.cycle_outfit() != 0,
                        };
                        if result {
                            self.dirty = true;
                            self.close_armed = false;
                            g.rebuild(&self.world);
                            g.window.request_redraw();
                        }
                    }
                    KeyCode::KeyC if pressed && !key.repeat => {
                        self.view = self.view.next();
                        g.window.request_redraw();
                    }
                    KeyCode::KeyF if pressed && !key.repeat => {
                        if !matches!(self.world.pickup(), Pickup::Nothing | Pickup::Full) {
                            self.dirty = true;
                            self.close_armed = false;
                            g.rebuild(&self.world);
                            g.window.request_redraw();
                        }
                    }
                    KeyCode::KeyE if pressed && !key.repeat => {
                        let changed = match self.world.context_hint() {
                            7 | 45 => {
                                self.resident = Some(0);
                                self.motion = Motion::default();
                                matches!(ResidentPanel::greet(&mut self.world), 1 | 3)
                            }

                            44 => {
                                self.storage = Some((0, 1, true));
                                self.motion = Motion::default();
                                false
                            }

                            38 | 39 | 41 => matches!(self.world.path_action(), 1 | 2 | 4),
                            29 => self.world.kick_hole(),

                            15 | 33 => {
                                self.journal = Some((0, true));
                                self.motion = Motion::default();
                                false
                            }

                            6 => self.world.enter_cottage(),
                            12 => self.world.leave_cottage(),
                            13 | 14 => matches!(self.world.use_furniture(), 1 | 2),

                            17..=19 => matches!(
                                self.world.fish_action_at(self.civil),
                                driftwillow_world::fishing::FishAction::Cast
                                    | driftwillow_world::fishing::FishAction::Early
                                    | driftwillow_world::fishing::FishAction::Landed
                                    | driftwillow_world::fishing::FishAction::FullReleased
                                    | driftwillow_world::fishing::FishAction::MoonstripeLanded
                            ),
                            25..=28 | 35..=37 | 46..=48 if self.world.shovel_equipped() => {
                                self.world.dig_action() != 0
                            }
                            30 | 32 => matches!(self.world.catch_insect(), 1 | 4),
                            49 => self.world.wood_action() == 1,
                            42 => self.world.rotate_bench(),
                            43 => self.world.stand_bench(),
                            53 => self.world.toggle_lantern() != 0,
                            20 => self.world.water_zone() > 0,
                            8..=11 => matches!(self.world.tend_garden(), 1 | 2),
                            _ if self.world.interact() == Action::Tree => {
                                matches!(self.world.shake_tree(), 1 | 5)
                            }
                            _ => false,
                        };
                        if changed {
                            self.dirty = true;
                            self.close_armed = false;
                            g.rebuild(&self.world);
                            g.window.request_redraw();
                        }
                    }
                    _ => {}
                }
                if pressed && !key.repeat {
                    self.next = Instant::now();
                    g.window.request_redraw();
                }
            }
            WindowEvent::RedrawRequested => {
                if let Err(e) = g.draw(
                    &self.world,
                    self.view,
                    Hud {
                        resident: self
                            .resident
                            .map(|cursor| ResidentPanel::new(&self.world, self.civil, cursor)),
                        storage: self.storage.map(|(cursor, amount, deposit)| {
                            StoragePanel::new(&self.world, cursor, amount, deposit)
                        }),
                        journal: self
                            .journal
                            .map(|(cursor, museum)| JournalPanel::new(&self.world, cursor, museum)),
                        shop: self.shop.map(|cursor| ShopPanel::new(&self.world, cursor)),
                        trade: self
                            .trade
                            .map(|(cursor, mask)| TradePanel::new(&self.world, cursor, mask)),
                        bench: self
                            .bench
                            .map(|cursor| BenchPanel::new(&self.world, cursor)),
                        pocket: self
                            .pocket
                            .map(|cursor| PocketPanel::new(&self.world, cursor)),
                        ..Hud::new(&self.world, self.civil, self.view, self.paused, self.dirty)
                    },
                ) {
                    self.error = Some(e.to_string());
                    event.exit();
                }
            }
            _ => {}
        }
    }
    fn about_to_wait(&mut self, event: &ActiveEventLoop) {
        let now = Instant::now();
        if now >= self.next_clock {
            self.next_clock = now + Duration::from_secs(1);
            let civil = local_civil();
            let minute_changed = civil != self.civil;
            self.civil = civil;
            let change = self.clock.observe(&mut self.world, civil);
            if let Some(g) = self.graphics.as_mut() {
                g.scene.visual = change.visual;
                if change.rebuild {
                    g.rebuild(&self.world);
                }
                if change.redraw || minute_changed {
                    g.window.request_redraw();
                }
            }
            if change.save {
                self.dirty = true;
                self.close_armed = false;
                match self.save_slot.save(&self.world) {
                    Ok(()) => self.dirty = false,
                    Err(e) => {
                        if let Some(g) = self.graphics.as_ref() {
                            g.window
                                .set_title(&format!("Daily save failed: {e}. F12 exports draft."))
                        }
                    }
                }
            }
        }
        if self.paused
            || self.pocket.is_some()
            || self.bench.is_some()
            || self.trade.is_some()
            || self.shop.is_some()
            || self.journal.is_some()
            || self.storage.is_some()
            || self.resident.is_some()
            || (!self.motion.active() && !matches!(self.world.fishing().status(), 1 | 2))
        {
            event.set_control_flow(ControlFlow::WaitUntil(self.next_clock));
            return;
        }
        let now = Instant::now();
        let mut steps = 0;
        let fled = self.world.insect_fled_count();
        let prior_fishing = self.world.fishing().status();
        while self.next <= now && steps < 6 {
            let (dx, dz, run) = self.motion.vector();
            self.world.step(dx, dz, run);
            self.dirty = true;
            self.close_armed = false;
            self.next += STEP;
            steps += 1;
        }
        if self.next <= now {
            self.next = now + STEP;
        }
        if steps > 0
            && (self.motion.active()
                || prior_fishing != self.world.fishing().status()
                || fled != self.world.insect_fled_count())
            && let Some(g) = self.graphics.as_mut()
        {
            if self.world.insect_fled_count() != fled {
                g.rebuild(&self.world);
            }
            g.window.request_redraw();
        }
        event.set_control_flow(ControlFlow::WaitUntil(self.next.min(self.next_clock)));
    }
}
fn local_civil() -> CivilTime {
    static WARN: std::sync::Once = std::sync::Once::new();
    let t = time::OffsetDateTime::now_local().unwrap_or_else(|_| {
        WARN.call_once(|| eprintln!("Local timezone unavailable; using UTC until available."));
        time::OffsetDateTime::now_utc()
    });
    u32::try_from(t.year())
        .ok()
        .and_then(|year| {
            CivilTime::new(
                year,
                u32::from(u8::from(t.month())),
                u32::from(t.day()),
                u32::from(t.hour()),
                u32::from(t.minute()),
            )
        })
        .unwrap_or_else(CivilTime::default_epoch)
}
fn default_path() -> Result<std::path::PathBuf> {
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from);
    let root = if cfg!(target_os = "windows") {
        std::env::var_os("APPDATA").map(std::path::PathBuf::from)
    } else if cfg!(target_os = "macos") {
        home.map(|p| p.join("Library/Application Support"))
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(std::path::PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| home.map(|p| p.join(".local/share")))
    };
    Ok(root
        .ok_or("No local data directory; choose --island FILE")?
        .join("Driftwillow")
        .join("island.driftwillow"))
}
fn main() -> Result<()> {
    let mut args = std::env::args_os().skip(1);
    let path = match args.next() {
        None => default_path()?,
        Some(arg) if arg == "--render-test" && args.next().is_none() => {
            return pollster::block_on(render_test());
        }
        Some(arg) if arg == "--clock-test" && args.next().is_none() => {
            let t = local_civil();
            println!(
                "Local civil day {}, minute {}, island day {}",
                t.date_key(),
                t.minute_of_day(),
                t.gameplay_day()
            );
            return Ok(());
        }
        Some(arg) if arg == "--island" => {
            let path = args.next().ok_or("Missing island filename")?;
            if args.next().is_some() {
                return Err("Unexpected argument".into());
            }
            path.into()
        }
        _ => return Err("Use --render-test, --clock-test, --island FILE, or no arguments".into()),
    };
    let (save_slot, loaded) = SaveSlot::open(path)?;
    let mut world = loaded.unwrap_or_else(|| World::new(42));
    let mut clock = Clock::default();
    let civil = local_civil();
    let change = clock.observe(&mut world, civil);
    let mut app = App {
        world,
        clock,
        next_clock: Instant::now() + Duration::from_secs(1),
        civil,
        save_slot,
        dirty: change.save,
        close_armed: false,
        graphics: None,
        motion: Motion::default(),
        view: View::default(),
        paused: false,
        pocket: None,
        bench: None,
        trade: None,
        shop: None,
        journal: None,
        storage: None,
        resident: None,
        next: Instant::now(),
        error: None,
    };
    EventLoop::new()?.run_app(&mut app)?;
    if let Some(error) = app.error {
        return Err(error.into());
    }
    Ok(())
}

#[cfg(test)]
mod native_tests {
    #[test]
    fn shader_is_valid_wgsl() {
        let module = wgpu::naga::front::wgsl::parse_str(include_str!("island.wgsl")).unwrap();
        wgpu::naga::valid::Validator::new(
            wgpu::naga::valid::ValidationFlags::all(),
            wgpu::naga::valid::Capabilities::all(),
        )
        .validate(&module)
        .unwrap();
    }
}
