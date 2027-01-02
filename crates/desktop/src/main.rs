mod controller;
use controller::{Controller, PadEvent};
use driftwillow_desktop::avatar::AvatarPose;
use driftwillow_desktop::bench::BenchPanel;
use driftwillow_desktop::clock::{Clock, Visual};
use driftwillow_desktop::gesture::{NetGesture, Source};
use driftwillow_desktop::hud::Hud;
use driftwillow_desktop::journal::JournalPanel;
use driftwillow_desktop::menu::{Menu, MenuCommand};
use driftwillow_desktop::pad::{self, Gate, Snapshot};
use driftwillow_desktop::pocket::PocketPanel;
use driftwillow_desktop::resident::ResidentPanel;
use driftwillow_desktop::room::cottage;
use driftwillow_desktop::savefile::SaveSlot;
use driftwillow_desktop::shop::ShopPanel;
use driftwillow_desktop::storage::StoragePanel;
use driftwillow_desktop::terrain_season;
use driftwillow_desktop::trade::TradePanel;
use driftwillow_desktop::{Mesh, Motion, View};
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
    pose: AvatarPose,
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
                size: 64,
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
        let pose = AvatarPose::of(world);
        let a = pose.mesh();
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
            pose,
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
        self.update_actor(device, world);
    }
    fn update_actor(&mut self, device: &wgpu::Device, world: &World) {
        let pose = AvatarPose::of(world);
        if self.pose != pose {
            self.pose = pose;
            let mesh = pose.mesh();
            self.actor_count = mesh.count();
            self.actor = buffer(device, &mesh);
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
        let frame = driftwillow_desktop::camera::frame(
            world,
            view,
            self.size.width,
            self.size.height,
            self.visual,
        );
        queue.write_buffer(&self.uniforms[0], 0, &frame.terrain);
        queue.write_buffer(&self.uniforms[1], 0, &frame.actor);
        let sky = frame.sky;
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

        self.scene.update_actor(&self.device, world);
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
    // The actual GPU atlas is read-only, caches an unchanged overlay, and updates only selection.
    let atlas_hud = Menu::Atlas(2, 2).overlay(hud, &world, time);
    let terrain_before = scene.mesh.clone();
    scene.update_hud(&device, atlas_hud);
    scene.render(&device, &queue, &target_view, &world, View::Island);
    let atlas = readback(&device, &queue, &target, size)?;
    let cached = scene.hud.as_ref().expect("atlas buffer").1.clone();
    scene.update_hud(&device, atlas_hud);
    if scene.hud.as_ref().expect("atlas buffer").1 != cached {
        return Err("Unchanged atlas uploaded again".into());
    }
    scene.update_hud(&device, Menu::Atlas(3, 2).overlay(hud, &world, time));
    scene.render(&device, &queue, &target_view, &world, View::Island);
    let selected = readback(&device, &queue, &target, size)?;
    if atlas == overlay || atlas == selected || scene.mesh != terrain_before {
        return Err("Atlas composition/selection/cache invariant failed".into());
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
    let mut net = World::new(42);
    net.x = 13500;
    net.z = 14250;
    net.facing = (0, -1);
    net.pockets
        .insert(driftwillow_world::pockets::Item::Twig, 5);
    if net.craft_net() != driftwillow_world::crafting::Craft::Built || net.toggle_net() != 1 {
        return Err("Net fixture invalid".into());
    }
    let mut net_scene = GpuScene::new(&device, format, size, &net);
    let terrain = net_scene.mesh.clone();
    net_scene.render(&device, &queue, &target_view, &net, View::Island);
    let carrying = readback(&device, &queue, &target, size)?;
    let mut gesture = NetGesture::default();
    if !gesture.press(&mut net, Source::Keyboard) {
        return Err("Net brace failed".into());
    }
    net_scene.update_actor(&device, &net);
    net_scene.render(&device, &queue, &target_view, &net, View::Island);
    let braced = readback(&device, &queue, &target, size)?;
    if carrying == braced || terrain != net_scene.mesh {
        return Err("Net brace did not update actor only".into());
    }
    gesture.cancel(&mut net);
    net_scene.update_actor(&device, &net);
    net_scene.render(&device, &queue, &target_view, &net, View::Island);
    let cancelled = readback(&device, &queue, &target, size)?;
    if carrying != cancelled {
        return Err("Cancelled net pose differs".into());
    }
    let avatar_buffer = net_scene.actor.clone();
    net.facing = (1, 0);
    net_scene.update_actor(&device, &net);
    net_scene.render(&device, &queue, &target_view, &net, View::Island);
    let east = readback(&device, &queue, &target, size)?;
    net.facing = (-1, 0);
    net_scene.render(&device, &queue, &target_view, &net, View::Island);
    let west = readback(&device, &queue, &target, size)?;
    if east == west || avatar_buffer != net_scene.actor || terrain != net_scene.mesh {
        return Err("Avatar facing did not update without geometry".into());
    }
    let mut bench =
        World::load_hex(include_str!("../../../web/tests/fixtures/dw35-placed-bench.hex").trim())
            .map_err(|_| "Bench fixture invalid")?;
    let mut sitting = GpuScene::new(&device, format, size, &bench);
    let terrain_before = sitting.mesh.clone();
    sitting.render(&device, &queue, &target_view, &bench, View::Island);
    let standing_image = readback(&device, &queue, &target, size)?;
    for _ in 0..30 {
        if bench.bench_resting() {
            break;
        }
        bench.step(0, -100, false);
    }
    if !bench.bench_resting() {
        return Err("Fixture did not sit".into());
    }
    sitting.update_actor(&device, &bench);
    sitting.render(&device, &queue, &target_view, &bench, View::Island);
    let resting_image = readback(&device, &queue, &target, size)?;
    if standing_image == resting_image || sitting.mesh != terrain_before {
        return Err("Seat pose failed or changed terrain".into());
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
        "Offscreen island verified: backend={:?}, device_type={:?}, {} opaque colors, repeat/camera/movement/night/HUD/pockets/workbench/cottage/trade/shop/journal/donation/chest/resident/net pose/facing/rest/atlas checks passed",
        adapter.get_info().backend,
        adapter.get_info().device_type,
        distinct
    );
    Ok(())
}

/// Deterministic, uninstrumented native release workload. Separate CPU submit
/// time from command completion wall time; no swapchain, input injection, or
/// display capture. The same GPU scene renders a 1280x720 synthetic island.
async fn benchmark_native() -> Result<()> {
    if cfg!(debug_assertions) {
        return Err("Use an uninstrumented release build for the benchmark".into());
    }
    use driftwillow_desktop::benchmark::Stats;
    let instance =
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions::default())
        .await?;
    let (device, queue) = adapter
        .request_device(&wgpu::DeviceDescriptor::default())
        .await?;
    let size = PhysicalSize::new(1280, 720);
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("Deterministic benchmark island"),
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
    let view = target.create_view(&Default::default());
    let mut world = World::new(42);
    let time = CivilTime::new(2027, 1, 1, 12, 0).expect("benchmark date");
    world.refresh_day(time);
    let mut scene = GpuScene::new(&device, format, size, &world);
    scene.visual = Visual::at(&world, time);
    scene.rebuild(&device, &world);
    let mut submit = Vec::with_capacity(240);
    let mut complete = Vec::with_capacity(240);
    for i in 0..272 {
        let (dx, dz) = [(100, 0), (0, 100), (-100, 0), (0, -100)][(i / 24) % 4];
        world.step(dx, dz, false);
        let start = Instant::now();
        scene.update_actor(&device, &world);
        scene.update_hud(
            &device,
            Hud {
                controller: Some(pad::Profile::Switch),
                ..Hud::new(&world, time, View::Island, false, true)
            },
        );
        scene.render(&device, &queue, &view, &world, View::Island);
        let submitted = start.elapsed();
        device.poll(wgpu::PollType::wait_indefinitely())?;
        let completed = start.elapsed();
        if i >= 32 {
            submit.push(submitted.as_micros() as u64);
            complete.push(completed.as_micros() as u64);
        }
    }
    let pixels = readback(&device, &queue, &target, size)?;
    let colors = pixels
        .as_chunks::<4>()
        .0
        .iter()
        .copied()
        .collect::<std::collections::BTreeSet<_>>()
        .len();
    if colors < 10 {
        return Err("Benchmark target was blank".into());
    }
    println!(
        "backend={:?} device_type={:?} size={}x{} colors={} exe_bytes={}",
        adapter.get_info().backend,
        adapter.get_info().device_type,
        size.width,
        size.height,
        colors,
        std::fs::metadata(std::env::current_exe()?)?.len()
    );
    println!(
        "{}",
        Stats::from_microseconds(submit)
            .expect("240 samples")
            .line("CPU encode + submit")
    );
    println!(
        "{}",
        Stats::from_microseconds(complete)
            .expect("240 samples")
            .line("Command completion wall")
    );
    println!(
        "terrain_vertices={} actor_vertices={} hud_vertices={}",
        scene.count,
        scene.actor_count,
        scene.hud.as_ref().map_or(0, |(_, _, count)| *count)
    );
    #[cfg(target_os = "linux")]
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        for line in status
            .lines()
            .filter(|l| l.starts_with("VmHWM:") || l.starts_with("VmRSS:"))
        {
            println!("{line}");
        }
    }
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
    gesture: NetGesture,
    pad_gate: Gate,
    pad_last: Option<Snapshot>,
    pad_vector: (i32, i32, bool),
    focused: bool,
    view: View,
    paused: bool,
    menu: Menu,
    next: Instant,
    error: Option<String>,
}
impl App {
    fn cancel_gesture(&mut self, source: Option<Source>) {
        let changed = if let Some(source) = source {
            self.gesture.cancel_source(&mut self.world, source)
        } else {
            self.gesture.cancel(&mut self.world)
        };
        if changed && let Some(g) = self.graphics.as_ref() {
            g.window.request_redraw();
        }
    }
    fn clear_pad(&mut self) {
        self.cancel_gesture(Some(Source::Controller));
        self.pad_vector = (0, 0, false);
        self.pad_gate.reset();
        if self.focused {
            let _ = self.pad_gate.read(self.pad_last);
        }
    }
    fn movement(&self) -> (i32, i32, bool) {
        let keyboard =
            self.motion.north || self.motion.south || self.motion.west || self.motion.east;
        pad::combined(self.motion.vector(), keyboard, self.pad_vector)
    }
    fn moving(&self) -> bool {
        let (x, z, _) = self.movement();
        x != 0 || z != 0
    }
    fn dispatch_key(&mut self, code: KeyCode, pressed: bool, repeat: bool) {
        self.dispatch_from(code, pressed, repeat, Source::Keyboard);
    }
    fn dispatch_from(&mut self, code: KeyCode, pressed: bool, repeat: bool, source: Source) {
        if code == KeyCode::F8 && pressed && !repeat {
            self.cancel_gesture(None);
            self.motion = Motion::default();
            self.pad_gate.set_profile(self.pad_gate.profile().next());
            self.clear_pad();
            if let Some(g) = self.graphics.as_ref() {
                g.window.request_redraw();
            }
            return;
        }
        let previous = (self.menu.is_open(), self.paused);
        let tool = self.world.active_tool();
        self.handle_key(code, pressed, repeat, source);
        if previous != (self.menu.is_open(), self.paused) {
            self.cancel_gesture(None);
            self.clear_pad();
        } else if tool != self.world.active_tool() {
            self.cancel_gesture(None);
        }
    }
    fn handle_pad(&mut self, snapshot: Option<Snapshot>) {
        self.pad_last = snapshot;
        if !self.focused {
            self.clear_pad();
            return;
        }
        let was_moving = self.moving();
        let Some(frame) = self.pad_gate.read(snapshot) else {
            self.pad_vector = (0, 0, false);
            self.cancel_gesture(Some(Source::Controller));
            return;
        };
        if frame.interact_released() {
            self.dispatch_from(KeyCode::KeyE, false, false, Source::Controller);
        }
        self.pad_vector = if self.paused || self.menu.is_open() {
            (0, 0, false)
        } else {
            frame.vector
        };
        if !was_moving && self.moving() {
            self.next = Instant::now();
        }
        if let Some(action) = frame.action(self.menu.is_open()) {
            let key = match action {
                pad::Action::Interact => KeyCode::KeyE,
                pad::Action::Pickup => KeyCode::KeyF,
                pad::Action::Pockets => KeyCode::KeyI,
                pad::Action::Pause | pad::Action::Close => KeyCode::Escape,
                pad::Action::Journal => KeyCode::KeyJ,
                pad::Action::Atlas => KeyCode::KeyM,
                pad::Action::Tools => KeyCode::Tab,
                pad::Action::Camera => KeyCode::KeyC,
                pad::Action::Craft => KeyCode::KeyB,
                pad::Action::Trade => KeyCode::KeyT,
                pad::Action::Shop => KeyCode::KeyU,
                pad::Action::PrevTool => KeyCode::KeyQ,
                pad::Action::NextTool => KeyCode::KeyX,
                pad::Action::Up => KeyCode::ArrowUp,
                pad::Action::Down => KeyCode::ArrowDown,
                pad::Action::Left => KeyCode::ArrowLeft,
                pad::Action::Right => KeyCode::ArrowRight,
                pad::Action::Confirm => KeyCode::Enter,
                pad::Action::Mark => KeyCode::Space,
                pad::Action::Tab => KeyCode::Tab,
                pad::Action::PageUp => KeyCode::PageUp,
                pad::Action::PageDown => KeyCode::PageDown,
            };
            self.dispatch_from(key, true, false, Source::Controller);
        }
    }

    /// One keyboard-equivalent command path, suitable for event-based controller input too.
    fn handle_key(&mut self, code: KeyCode, pressed: bool, repeat: bool, source: Source) {
        let Some(g) = self.graphics.as_mut() else {
            return;
        };
        // Do not resume held movement through OS auto-repeat or focus-generated presses.
        if repeat && pressed {
            return;
        }
        if self.menu.is_open() {
            if !pressed {
                return;
            }
            if !matches!(code, KeyCode::F5 | KeyCode::F12) {
                use MenuCommand::*;
                let command = match (self.menu, code) {
                    (_, KeyCode::Escape)
                    | (Menu::Tools(..), KeyCode::Tab)
                    | (Menu::Pockets(_), KeyCode::KeyI)
                    | (Menu::Bench(_), KeyCode::KeyB)
                    | (Menu::Trade(..), KeyCode::KeyT)
                    | (Menu::Shop(_), KeyCode::KeyU)
                    | (Menu::Journal(..), KeyCode::KeyJ)
                    | (Menu::Atlas(..), KeyCode::KeyM)
                    | (Menu::Rug(..), KeyCode::KeyY)
                    | (Menu::Table(..), KeyCode::KeyK)
                    | (Menu::Seat(..), KeyCode::KeyZ)
                    | (Menu::Market(..), KeyCode::KeyN)
                    | (Menu::Cultivar(..), KeyCode::KeyL)
                    | (Menu::Roof(..), KeyCode::KeyH)
                    | (Menu::Care(..), KeyCode::F2)
                    | (Menu::Fence(..), KeyCode::F3)
                    | (Menu::Mail(..), KeyCode::F4)
                    | (Menu::Weather, KeyCode::F6)
                    | (Menu::Trail(..), KeyCode::F7)
                    | (Menu::Looks(..), KeyCode::F9)
                    | (Menu::IslandReview(..), KeyCode::F10)
                    | (Menu::CatchDay(..), KeyCode::F11) => Close,
                    (_, KeyCode::ArrowUp) => Up,
                    (_, KeyCode::ArrowDown) => Down,
                    (_, KeyCode::ArrowLeft) => Left,
                    (_, KeyCode::ArrowRight) => Right,
                    (_, KeyCode::PageUp) => PageUp,
                    (_, KeyCode::PageDown) => PageDown,
                    (_, KeyCode::Tab) => Tab,
                    (_, KeyCode::Space) => Mark,
                    (_, KeyCode::Enter) => Activate,
                    _ => return,
                };
                let change = self.menu.apply(&mut self.world, self.civil, command);
                if change.changed {
                    self.dirty = true;
                    self.close_armed = false;
                }
                if change.rebuild {
                    g.rebuild(&self.world);
                }
                if command == Close {
                    self.motion = Motion::default();
                    self.next = Instant::now();
                }
                g.window.request_redraw();
                return;
            }
        }
        if self.paused
            && !(matches!(code, KeyCode::Escape | KeyCode::F5 | KeyCode::F12) && pressed && !repeat)
        {
            return;
        }
        if code == KeyCode::KeyE && self.world.net_equipped() {
            if pressed {
                if self.gesture.press(&mut self.world, source) {
                    g.window.request_redraw();
                }
            } else if let Some(result) = self.gesture.release(&mut self.world, source) {
                if matches!(result, 1 | 4) {
                    self.dirty = true;
                    self.close_armed = false;
                    g.rebuild(&self.world);
                }
                g.window.request_redraw();
            }
            return;
        }
        match code {
            KeyCode::KeyW | KeyCode::ArrowUp => self.motion.north = pressed,
            KeyCode::KeyA | KeyCode::ArrowLeft => self.motion.west = pressed,
            KeyCode::KeyS | KeyCode::ArrowDown => self.motion.south = pressed,
            KeyCode::KeyD | KeyCode::ArrowRight => self.motion.east = pressed,
            KeyCode::ShiftLeft | KeyCode::ShiftRight => self.motion.running = pressed,
            KeyCode::Escape if pressed && !repeat => {
                self.paused = !self.paused;
                self.motion = Motion::default();
                g.window.set_title(if self.paused {
                    "Driftwillow • Paused · Esc resumes"
                } else {
                    "Driftwillow • Exploring"
                });
            }
            KeyCode::F5 if pressed && !repeat => match self.save_slot.save(&self.world) {
                Ok(()) => {
                    self.dirty = false;
                    self.close_armed = false;
                    g.window.set_title("Driftwillow • Island saved");
                }
                Err(e) => g
                    .window
                    .set_title(&format!("Save failed: {e}. F12 exports draft.")),
            },
            KeyCode::F12 if pressed && !repeat => match self.save_slot.export_draft(&self.world) {
                Ok(path) => g
                    .window
                    .set_title(&format!("Draft exported: {}", path.display())),
                Err(e) => g.window.set_title(&format!("Draft export failed: {e}")),
            },
            KeyCode::F11 if pressed && !repeat => {
                self.menu = Menu::CatchDay(self.world.catch_day_open(self.civil), 0);
                self.motion = Motion::default();
                g.window.request_redraw();
            }
            KeyCode::F10 if pressed && !repeat => {
                self.menu = Menu::IslandReview(self.world.island_review());
                self.motion = Motion::default();
                g.window.request_redraw();
            }
            KeyCode::F9 if pressed && !repeat => {
                let code = self.world.appearance_code();
                self.menu = Menu::Looks(code, code, 0);
                self.motion = Motion::default();
                g.window.request_redraw();
            }
            KeyCode::F7 if pressed && !repeat => {
                let (day, station) =
                    driftwillow_desktop::trail::TrailPanel::current(&self.world, self.civil);
                self.menu = Menu::Trail(day, station, 0);
                self.motion = Motion::default();
                g.window.request_redraw();
            }
            KeyCode::F6 if pressed && !repeat => {
                self.menu = Menu::Weather;
                self.motion = Motion::default();
                g.window.request_redraw();
            }
            KeyCode::F4 if pressed && !repeat => {
                let (day, kind) = driftwillow_desktop::mail::MailPanel::newest(&self.world);
                self.menu = Menu::Mail(day, kind);
                self.motion = Motion::default();
                g.window.request_redraw();
            }
            KeyCode::F3 if pressed && !repeat && self.world.fence_target() != 0 => {
                let (target, expected) =
                    driftwillow_desktop::fence::FencePanel::current(&self.world);
                self.menu = Menu::Fence(target, expected, expected, 0);
                self.motion = Motion::default();
                g.window.request_redraw();
            }
            KeyCode::F2 if pressed && !repeat => {
                self.menu = Menu::Care(self.world.daily_key());
                self.motion = Motion::default();
                g.window.request_redraw();
            }
            KeyCode::KeyH
                if pressed
                    && !repeat
                    && driftwillow_desktop::roof::RoofPanel::can_open(&self.world) =>
            {
                let finish = self.world.roof_finish();
                self.menu = Menu::Roof(finish, finish);
                self.motion = Motion::default();
                g.window.request_redraw();
            }
            KeyCode::KeyL
                if pressed
                    && !repeat
                    && driftwillow_desktop::cultivar::CultivarPanel::can_open(&self.world) =>
            {
                self.menu = Menu::Cultivar(0);
                self.motion = Motion::default();
                g.window.request_redraw();
            }
            KeyCode::KeyN
                if pressed
                    && !repeat
                    && self.world.interact() == driftwillow_world::Action::House =>
            {
                self.menu = Menu::Market(self.world.market_review(self.civil), 1, 0);
                self.motion = Motion::default();
                g.window.request_redraw();
            }
            KeyCode::KeyM if pressed && !repeat && self.world.room().is_none() => {
                let (x, z) = driftwillow_desktop::atlas::Atlas::player(&self.world);
                self.menu = Menu::Atlas(x, z);
                self.motion = Motion::default();
            }
            KeyCode::KeyJ if pressed && !repeat => {
                self.menu = Menu::Journal(0, false);
                self.motion = Motion::default();
            }
            KeyCode::KeyU if pressed && !repeat && ShopPanel::can_open(&self.world) => {
                self.menu = Menu::Shop(0);
                self.motion = Motion::default();
            }
            KeyCode::KeyT if pressed && !repeat && TradePanel::can_open(&self.world) => {
                self.menu = Menu::Trade(0, 0);
                self.motion = Motion::default();
            }
            KeyCode::KeyB if pressed && !repeat && BenchPanel::can_open(&self.world) => {
                self.menu = Menu::Bench(0);
                self.motion = Motion::default();
            }
            KeyCode::Tab if pressed && !repeat && self.world.room().is_none() => {
                let expected = self.world.tool_choice_state();
                self.menu = Menu::Tools(expected, self.world.active_tool(), 0);
                self.motion = Motion::default();
            }
            KeyCode::KeyI if pressed && !repeat => {
                self.menu = Menu::Pockets(0);
                self.motion = Motion::default();
            }
            KeyCode::KeyQ if pressed && !repeat => {
                self.world.cycle_tool(-1);
                self.dirty = true;
            }
            KeyCode::KeyX if pressed && !repeat => {
                self.world.cycle_tool(1);
                self.dirty = true;
            }
            KeyCode::KeyP if pressed && !repeat => {
                if self.world.toggle_path_mode() != 0 {
                    self.dirty = true;
                    self.close_armed = false;
                }
            }
            KeyCode::Digit1 | KeyCode::Digit2 | KeyCode::Digit3 if pressed && !repeat => {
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
            KeyCode::KeyZ
                if pressed
                    && !repeat
                    && driftwillow_desktop::seat::SeatPanel::can_open(&self.world) =>
            {
                self.menu = Menu::Seat(self.world.window_seat(), self.world.window_seat());
                self.motion = Motion::default();
                g.window.request_redraw();
            }
            KeyCode::KeyK
                if pressed
                    && !repeat
                    && driftwillow_desktop::table::TablePanel::can_open(&self.world) =>
            {
                self.menu = Menu::Table(self.world.side_table(), self.world.side_table());
                self.motion = Motion::default();
                g.window.request_redraw();
            }
            KeyCode::KeyY
                if pressed
                    && !repeat
                    && driftwillow_desktop::rug::RugPanel::can_open(&self.world) =>
            {
                self.menu = Menu::Rug(self.world.rug_pose(), self.world.rug_pose());
                self.motion = Motion::default();
                g.window.request_redraw();
            }
            KeyCode::KeyR | KeyCode::KeyV | KeyCode::KeyO | KeyCode::KeyG
                if pressed && !repeat && self.world.room().is_some() =>
            {
                let result = match code {
                    KeyCode::KeyR => {
                        self.world
                            .arrange_cottage(1 - u32::from(self.world.cottage_layout()))
                            == 1
                    }
                    KeyCode::KeyV => self.world.cycle_room_decor() != 0,
                    KeyCode::KeyG => {
                        let current = u32::from(self.world.woven_rug());
                        self.world.change_woven_rug(current, current % 3 + 1) == 1
                    }
                    _ => self.world.cycle_outfit() != 0,
                };
                if result {
                    self.dirty = true;
                    self.close_armed = false;
                    g.rebuild(&self.world);
                    g.window.request_redraw();
                }
            }
            KeyCode::KeyC if pressed && !repeat => {
                self.view = self.view.next();
                g.window.request_redraw();
            }
            KeyCode::KeyF if pressed && !repeat => {
                if !matches!(self.world.pickup(), Pickup::Nothing | Pickup::Full) {
                    self.dirty = true;
                    self.close_armed = false;
                    g.rebuild(&self.world);
                    g.window.request_redraw();
                }
            }
            KeyCode::KeyE if pressed && !repeat => {
                let changed = match self.world.context_hint() {
                    7 | 45 => {
                        self.menu = Menu::Resident(0);
                        self.motion = Motion::default();
                        matches!(ResidentPanel::greet(&mut self.world), 1 | 3)
                    }

                    44 => {
                        self.menu = Menu::Storage(0, 1, true);
                        self.motion = Motion::default();
                        false
                    }

                    38 | 39 | 41 => matches!(self.world.path_action(), 1 | 2 | 4),
                    29 => self.world.kick_hole(),

                    15 | 33 => {
                        self.menu = Menu::Journal(0, true);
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
                            | driftwillow_world::fishing::FishAction::CopperwakeLanded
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
        if pressed && !repeat {
            self.next = Instant::now();
            g.window.request_redraw();
        }
    }
}
impl ApplicationHandler<PadEvent> for App {
    fn user_event(&mut self, _event: &ActiveEventLoop, event: PadEvent) {
        let PadEvent::Snapshot(snapshot) = event;
        self.handle_pad(snapshot);
    }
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
                    self.menu = Menu::None;
                    self.gesture.cancel(&mut self.world);
                    self.motion = Motion::default();
                    g.window.set_title(
                        "Save failed. F12 exports draft; close again to discard unsaved changes.",
                    );
                }
            }
            WindowEvent::Resized(s) => g.resize(s),
            WindowEvent::Focused(true) => {
                self.focused = true;
                self.clear_pad();
            }
            WindowEvent::Focused(false) => {
                self.focused = false;
                self.pad_vector = (0, 0, false);
                self.pad_gate.reset();
                self.gesture.cancel(&mut self.world);
                g.window.request_redraw();
                self.paused = true;
                self.menu = Menu::None;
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
            WindowEvent::KeyboardInput {
                event: key,
                is_synthetic,
                ..
            } => {
                let PhysicalKey::Code(code) = key.physical_key else {
                    return;
                };
                let pressed = key.state == ElementState::Pressed;
                self.dispatch_key(code, pressed, key.repeat || (is_synthetic && pressed));
            }
            WindowEvent::RedrawRequested => {
                if let Err(e) = g.draw(
                    &self.world,
                    self.view,
                    self.menu.overlay(
                        Hud {
                            controller: Some(self.pad_gate.profile()),
                            ..Hud::new(&self.world, self.civil, self.view, self.paused, self.dirty)
                        },
                        &self.world,
                        self.civil,
                    ),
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
            || self.menu.is_open()
            || (!self.moving() && !matches!(self.world.fishing().status(), 1 | 2))
        {
            event.set_control_flow(ControlFlow::WaitUntil(self.next_clock));
            return;
        }
        let now = Instant::now();
        let mut steps = 0;
        let fled = self.world.insect_fled_count();
        let prior_fishing = self.world.fishing().status();
        while self.next <= now && steps < 6 {
            let (dx, dz, run) = self.movement();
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
            && (self.moving()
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
        Some(arg) if arg=="--benchmark-native" && args.next().is_none()=>{
            return pollster::block_on(benchmark_native());
        }
        Some(arg) if arg == "--controller-probe" && args.next().is_none() => {
            println!(
                "Controller backend ready; {} connected",
                controller::probe()?
            );
            return Ok(());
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
        _ => return Err(
            "Use --render-test, --clock-test, --controller-probe, --benchmark-native, --island FILE, or no arguments"
                .into(),
        ),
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
        gesture: NetGesture::default(),
        pad_gate: Gate::with_profile(pad::Profile::Switch),
        pad_last: None,
        pad_vector: (0, 0, false),
        focused: false,
        view: View::default(),
        paused: false,
        menu: Menu::None,
        next: Instant::now(),
        error: None,
    };
    let event_loop = EventLoop::<PadEvent>::with_user_event().build()?;
    let _controller = Controller::spawn(event_loop.create_proxy());
    event_loop.run_app(&mut app)?;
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
