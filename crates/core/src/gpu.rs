use crate::config::Effects;
use crate::grade::Grade;


/// Must match `struct U` in shader.wgsl.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Uniforms {
    res: [f32; 2],
    img: [f32; 2],
    t: f32, zoom: f32, pan: f32, _p1: f32,
    _p2: f32, _p3: f32, heat: f32, hue: f32,
    sat: f32, bright: f32, glow: f32, sweep: f32,
    vignette: f32, chroma: f32, grain: f32, ptype: f32,
    pcount: f32, psize: f32, pspeed: f32, wind: f32,
    pr: f32, pg: f32, pb: f32, lightning: f32,
    w: [f32; 4],
    g_mul: [f32; 3], g_exposure: f32,
    g_contrast: f32, g_sat: f32, g_haze: f32, _p0: f32,
    tone: [f32; 4],
    opt: [f32; 4],
    horizon: [f32; 4],
    nature: [f32; 4],
}

impl Uniforms {
    /// Where the sky ends in each picture (night, dawn, day, dusk; 0 = no sky).
    pub fn horizon(mut self, h: [f32; 4]) -> Self {
        self.horizon = h;
        self
    }

    /// Lightning flash brightness right now (0 between flashes); scales the look's lightning.
    pub fn flash(mut self, f: f32) -> Self {
        self.lightning *= f;
        self
    }

    /// `[performance] fast_sampling`
    pub fn fast_sampling(mut self, on: bool) -> Self {
        self.opt[0] = on as u8 as f32;
        self
    }

    /// `w`: weights of the night/dawn/day/dusk pictures; `g`: light grade on top.
    pub fn new(e: &Effects, img: [f32; 2], t: f32, w: [f32; 4], g: &Grade) -> Self {
        let [pr, pg, pb] = e.rgb();
        Self {
            res: [1.0, 1.0], img, t,
            zoom: e.zoom, pan: e.pan, _p1: 0.0, _p2: 0.0, _p3: 0.0,
            heat: e.heat, hue: e.hue, sat: e.saturation, bright: e.brightness, glow: e.glow,
            sweep: e.sweep, vignette: e.vignette, chroma: e.chroma, grain: e.grain,
            ptype: e.particle_kind() as f32, pcount: e.amount as f32, psize: e.size,
            pspeed: e.fall_speed, wind: e.wind, pr, pg, pb, lightning: e.lightning,
            w, g_mul: g.mul, g_exposure: g.exposure, g_contrast: g.contrast, g_sat: g.sat, g_haze: g.haze, _p0: 0.0,
            tone: g.tone,
            opt: [0.0, e.wind_gusts as u8 as f32, 0.0, 0.0],
            horizon: [0.0; 4],
            // pond ripples, tree sway, and the wind (which follows the real wind)
            nature: [e.water, e.trees, e.wind, e.pixel_rows.clamp(60.0, 2000.0)],
        }
    }
}

/// Number of particles to draw this frame (`0` when disabled or fireflies in full daylight).
fn particle_count(u: &Uniforms) -> u32 {
    if u.ptype <= 0.0 || (u.ptype == 3.0 && u.w[2] >= 0.999) {
        0
    } else {
        u.pcount as u32
    }
}

/// Number of stateless gust instances to draw this frame (24 = 6 gusts × 2 slots × 2 ribbons).
fn gust_count(u: &Uniforms) -> u32 {
    if u.opt[1] >= 0.5 && u.nature[2].abs() > 0.35 {
        24
    } else {
        0
    }
}

/// `from_surfaces` errors when the backend offers no adapter at all.
pub const NO_ADAPTER: &str = "no GPU adapter";
pub const NO_CPU_ADAPTER: &str = "no software (CPU) adapter";

pub const OVERLAY_WEATHER: usize = 0;
pub const OVERLAY_PIANO: usize = 1;

/// Must match `struct WU` in shader.wgsl.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct WidgetUniforms {
    rect: [f32; 4],
    screen: [f32; 4],
}

pub struct Screen<W> {
    pub window: W,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    ubuf: wgpu::Buffer,
    bind: wgpu::BindGroup,
    low: Option<LowRes>,
}

/// Target the scene is drawn into before it goes to the screen: at reduced resolution
/// (render_scale < 1), or once for several screens of the same size.
struct LowRes {
    view: wgpu::TextureView,
    blit: wgpu::BindGroup,
    size: [u32; 2],
}

/// The pre-drawn widget image and where it goes.
struct Overlay {
    screen: usize,
    bind: wgpu::BindGroup,
}

/// An uploaded picture and its pre-blurred bloom.
struct Picture {
    tex: wgpu::Texture,
    view: wgpu::TextureView,
    glow_tex: wgpu::Texture,
    glow: wgpu::TextureView,
}

pub struct Gpu<W = ()> {
    instance: wgpu::Instance,
    device: wgpu::Device,
    queue: wgpu::Queue,
    layout: wgpu::BindGroupLayout,
    blit_layout: wgpu::BindGroupLayout,
    widget_layout: wgpu::BindGroupLayout,
    main_pipe: wgpu::RenderPipeline,
    gust_pipe: wgpu::RenderPipeline,
    part_pipe: wgpu::RenderPipeline,
    blit_pipe: wgpu::RenderPipeline,
    widget_pipe: wgpu::RenderPipeline,
    scale: f32,
    sampler: wgpu::Sampler,
    nearest: wgpu::Sampler,
    /// night, dawn, day, dusk (missing ones fall back to a neighbour when binding)
    pictures: [Option<Picture>; 4],
    /// where water (r) and swaying leaves (g) are, from motion::mask
    motion: (wgpu::Texture, wgpu::TextureView),
    /// where each leaf cell reads the picture from in this pose (sway::Sway::map); 1x1 = none
    sway: (wgpu::Texture, wgpu::TextureView),
    /// one per widget (see OVERLAY_*, then widget packages), drawn in this order
    overlays: Vec<Option<Overlay>>,
    pub img_size: [f32; 2],
    format: wgpu::TextureFormat,
    /// the adapter drawing: its graphics API (Dx12 on the desktop; BrowserWebGpu or Gl in a
    /// browser), name, and whether it is a software renderer on the CPU
    info: wgpu::AdapterInfo,
    pub screens: Vec<Screen<W>>,
}

fn tex_entry(binding: u32, visibility: wgpu::ShaderStages) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding, visibility, count: None,
        ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2, multisampled: false },
    }
}

fn sampler_entry(binding: u32, visibility: wgpu::ShaderStages) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry { binding, visibility, count: None, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering) }
}

fn uniform_entry(binding: u32, visibility: wgpu::ShaderStages) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry { binding, visibility, count: None,
        ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None } }
}

impl<W> Gpu<W> {
    /// `targets`: one surface per screen with its handle and size in pixels; none = render to
    /// memory only (`--record`). `instance` decides the backends (DX12 on the desktop, WebGPU or
    /// WebGL2 in a browser). `cpu` asks for the backend's software renderer instead of the
    /// graphics chip: on DX12 that is WARP (Microsoft Basic Render Driver), part of Windows.
    pub async fn from_surfaces(instance: wgpu::Instance, targets: Vec<(W, wgpu::Surface<'static>, (u32, u32))>, cpu: bool) -> Result<Self, String> {
        let (handles, rest): (Vec<_>, Vec<_>) = targets.into_iter().map(|(w, s, size)| (w, (s, size))).unzip();
        let (surfaces, sizes): (Vec<_>, Vec<_>) = rest.into_iter().unzip();
        let adapter = instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower, // integrated GPU is plenty
            compatible_surface: surfaces.first(),
            force_fallback_adapter: cpu,
        })
        .await
        .ok_or(if cpu { NO_CPU_ADAPTER } else { NO_ADAPTER })?;
        // WebGL2 can't do everything WebGPU and DX12 can
        let base = if adapter.get_info().backend == wgpu::Backend::Gl { wgpu::Limits::downlevel_webgl2_defaults() } else { wgpu::Limits::downlevel_defaults() };
        let (device, queue) = adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: None,
                required_features: wgpu::Features::empty(),
                required_limits: base.using_resolution(adapter.limits()),
                memory_hints: wgpu::MemoryHints::MemoryUsage,
            },
            None,
        )
        .await
        .map_err(|e| e.to_string())?;

        // Non-sRGB target so colors match the shader math 1:1 (same as the web version).
        // No windows = recording to files (`--record`): plain RGBA, read back to the CPU.
        let (format, alpha) = match surfaces.first() {
            Some(s) => {
                let caps = s.get_capabilities(&adapter);
                (caps.formats.iter().copied().find(|f| !f.is_srgb()).unwrap_or(caps.formats[0]), caps.alpha_modes[0])
            }
            None => (wgpu::TextureFormat::Rgba8Unorm, wgpu::CompositeAlphaMode::Auto),
        };

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });
        let vis = wgpu::ShaderStages::VERTEX_FRAGMENT;
        let frag = wgpu::ShaderStages::FRAGMENT;
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[uniform_entry(0, vis), tex_entry(1, vis), sampler_entry(2, vis), tex_entry(3, vis), tex_entry(6, vis), tex_entry(7, vis),
                tex_entry(11, vis), tex_entry(12, vis), tex_entry(13, vis), tex_entry(14, vis), tex_entry(15, vis), tex_entry(16, vis)],
        });
        let blit_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[tex_entry(4, frag), sampler_entry(5, frag)],
        });
        let widget_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[uniform_entry(8, vis), tex_entry(9, frag), sampler_entry(10, frag)],
        });
        let pl = |l: &wgpu::BindGroupLayout| device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None, bind_group_layouts: &[l], push_constant_ranges: &[],
        });
        let (main_pl, blit_pl, widget_pl) = (pl(&layout), pl(&blit_layout), pl(&widget_layout));
        let pipe = |layout: &wgpu::PipelineLayout, vs: &str, fs: &str, blend: Option<wgpu::BlendState>| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: None,
                layout: Some(layout),
                vertex: wgpu::VertexState { module: &shader, entry_point: Some(vs), buffers: &[], compilation_options: Default::default() },
                fragment: Some(wgpu::FragmentState {
                    module: &shader, entry_point: Some(fs), compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState { format, blend, write_mask: wgpu::ColorWrites::ALL })],
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview: None,
                cache: None,
            })
        };
        let premul = Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING);
        let main_pipe = pipe(&main_pl, "vs_main", "fs_main", None);
        let gust_pipe = pipe(&main_pl, "vs_gust", "fs_gust", premul);
        let part_pipe = pipe(&main_pl, "vs_part", "fs_part", premul);
        let blit_pipe = pipe(&blit_pl, "vs_main", "fs_blit", None);
        let widget_pipe = pipe(&widget_pl, "vs_widget", "fs_widget", premul);

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, ..Default::default()
        });
        // the widget is drawn at exact screen pixels, so no filtering blur
        let nearest = device.create_sampler(&wgpu::SamplerDescriptor::default());
        let placeholder = image::RgbaImage::from_fn(4, 256, |_, y| {
            let k = y as f32 / 255.0;
            image::Rgba([(20.0 + 200.0 * k) as u8, (16.0 + 110.0 * k) as u8, (48.0 + 60.0 * k) as u8, 255])
        });
        let pictures = [Some(picture(&device, &queue, &placeholder)), None, None, None];
        let motion = upload(&device, &queue, &image::RgbaImage::new(1, 1));
        let sway = upload_rg8(&device, &queue, &[128, 128], 1, 1);

        let mut gpu = Self {
            instance, device, queue, layout, blit_layout, widget_layout,
            main_pipe, gust_pipe, part_pipe, blit_pipe, widget_pipe, scale: 1.0,
            sampler, nearest, pictures, motion, sway, overlays: Vec::new(),
            img_size: [16.0, 9.0], format, info: adapter.get_info(), screens: Vec::new(),
        };
        // a screen the adapter can't present to is an error, not a panic: the caller can then
        // try the software renderer
        gpu.device.push_error_scope(wgpu::ErrorFilter::Validation);
        gpu.device.push_error_scope(wgpu::ErrorFilter::Internal);
        for ((window, surface), (width, height)) in handles.into_iter().zip(surfaces).zip(sizes) {
            let config = wgpu::SurfaceConfiguration {
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                format,
                width: width.max(1),
                height: height.max(1),
                present_mode: wgpu::PresentMode::AutoVsync,
                desired_maximum_frame_latency: 1,
                alpha_mode: alpha,
                view_formats: vec![],
            };
            surface.configure(&gpu.device, &config);
            let ubuf = gpu.device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: std::mem::size_of::<Uniforms>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let bind = gpu.make_bind(&ubuf);
            gpu.screens.push(Screen { window, surface, config, ubuf, bind, low: None });
        }
        for scope in ["internal", "validation"] {
            if let Some(e) = gpu.device.pop_error_scope().await {
                return Err(format!("screen setup ({scope}): {e}"));
            }
        }
        gpu.make_lows();
        let _ = &gpu.instance;
        Ok(gpu)
    }

    /// Picture for slot `i`, or the nearest stand-in: dawn/dusk -> day -> night.
    fn slot(&self, i: usize) -> &Picture {
        let order: &[usize] = match i {
            0 => &[0, 2, 1, 3],
            2 => &[2, 0, 1, 3],
            _ => &[i, 2, 0, 1, 3],
        };
        order.iter().find_map(|&j| self.pictures[j].as_ref()).expect("at least one picture")
    }

    fn make_bind(&self, ubuf: &wgpu::Buffer) -> wgpu::BindGroup {
        let (night, dawn, day, dusk) = (self.slot(0), self.slot(1), self.slot(2), self.slot(3));
        let view = |v| wgpu::BindingResource::TextureView(v);
        self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: ubuf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: view(&night.view) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&self.sampler) },
                wgpu::BindGroupEntry { binding: 3, resource: view(&night.glow) },
                wgpu::BindGroupEntry { binding: 6, resource: view(&day.view) },
                wgpu::BindGroupEntry { binding: 7, resource: view(&day.glow) },
                wgpu::BindGroupEntry { binding: 11, resource: view(&dawn.view) },
                wgpu::BindGroupEntry { binding: 12, resource: view(&dawn.glow) },
                wgpu::BindGroupEntry { binding: 13, resource: view(&dusk.view) },
                wgpu::BindGroupEntry { binding: 14, resource: view(&dusk.glow) },
                wgpu::BindGroupEntry { binding: 15, resource: view(&self.motion.1) },
                wgpu::BindGroupEntry { binding: 16, resource: view(&self.sway.1) },
            ],
        })
    }

    /// Upload the night/dawn/day/dusk pictures (all the same size; at least one present).
    /// `motion`: water / leaves mask (motion::mask), any size.
    pub fn set_images(&mut self, imgs: [Option<&image::RgbaImage>; 4], motion: &image::RgbaImage) {
        let Some(base) = imgs.iter().flatten().next() else { return };
        self.img_size = [base.width() as f32, base.height() as f32];
        self.pictures = imgs.map(|i| i.map(|i| picture(&self.device, &self.queue, i)));
        self.motion = upload(&self.device, &self.queue, motion);
        for i in 0..self.screens.len() {
            self.screens[i].bind = self.make_bind(&self.screens[i].ubuf);
        }
    }

    /// This pose of the leaves (sway::Sway::map), or None when the scene has none.
    pub fn set_sway(&mut self, map: Option<&image::GrayAlphaImage>) {
        const NONE: [u8; 2] = [128, 128];
        let (w, h, data) = match map {
            Some(m) => (m.width(), m.height(), m.as_raw().as_slice()),
            None => (1, 1, &NONE[..]),
        };
        if self.sway.0.size() == (wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 }) {
            write_rg8(&self.queue, &self.sway.0, data, w, h);
            return;
        }
        self.sway = upload_rg8(&self.device, &self.queue, data, w, h);
        for i in 0..self.screens.len() {
            self.screens[i].bind = self.make_bind(&self.screens[i].ubuf);
        }
    }

    /// New frame for picture slot `i` (a video), same size as when it was set, plus its
    /// bloom when the decoder rebuilt it (now and then, off this thread).
    pub fn update_picture(&mut self, i: usize, img: &image::RgbaImage, glow: Option<&image::RgbaImage>) {
        let Some(p) = self.pictures.get(i).and_then(|p| p.as_ref()) else { return };
        write(&self.queue, &p.tex, img);
        if let Some(g) = glow {
            write(&self.queue, &p.glow_tex, g);
        }
    }

    /// Show `img` (premultiplied RGBA) in overlay `slot` at pixel position (x, y) on screen `screen`.
    pub fn set_overlay(&mut self, slot: usize, screen: usize, img: &image::RgbaImage, x: f32, y: f32) {
        let Some(s) = self.screens.get(screen) else { return };
        let u = WidgetUniforms {
            rect: [x.round(), y.round(), img.width() as f32, img.height() as f32],
            screen: [s.config.width as f32, s.config.height as f32, 0.0, 0.0],
        };
        let ubuf = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: std::mem::size_of::<WidgetUniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        self.queue.write_buffer(&ubuf, 0, bytemuck::bytes_of(&u));
        let (_, view) = upload(&self.device, &self.queue, img);
        let bind = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.widget_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 8, resource: ubuf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 9, resource: wgpu::BindingResource::TextureView(&view) },
                wgpu::BindGroupEntry { binding: 10, resource: wgpu::BindingResource::Sampler(&self.nearest) },
            ],
        });
        if self.overlays.len() <= slot {
            self.overlays.resize_with(slot + 1, || None);
        }
        self.overlays[slot] = Some(Overlay { screen, bind });
    }

    pub fn clear_overlay(&mut self, slot: usize) {
        if let Some(o) = self.overlays.get_mut(slot) {
            *o = None;
        }
    }

    pub fn max_texture(&self) -> u32 {
        self.device.limits().max_texture_dimension_2d
    }

    pub fn largest_screen(&self) -> u32 {
        self.screens.iter().map(|s| s.config.width.max(s.config.height)).max().unwrap_or(1920)
    }

    pub fn backend(&self) -> wgpu::Backend {
        self.info.backend
    }

    /// Drawing with a software renderer on the processor (asked for, or the only adapter there is).
    pub fn on_cpu(&self) -> bool {
        self.info.device_type == wgpu::DeviceType::Cpu
    }

    /// The adapter's name, e.g. "AMD Radeon(TM) Graphics" or "Microsoft Basic Render Driver".
    pub fn adapter_name(&self) -> &str {
        &self.info.name
    }

    /// Resize the first screen whose handle matches.
    pub fn resize(&mut self, is: impl Fn(&W) -> bool, w: u32, h: u32) {
        if let Some(i) = self.screens.iter().position(|s| is(&s.window)) {
            let s = &mut self.screens[i];
            s.config.width = w.max(1);
            s.config.height = h.max(1);
            s.surface.configure(&self.device, &s.config);
            self.make_lows();
        }
    }

    /// Fraction of screen resolution to render at (0.25..=1). 1 = native, no upscale pass.
    /// On the processor at most 0.5: a full-size frame there costs ~4× as much and can take the
    /// whole processor at 15 fps.
    pub fn set_scale(&mut self, scale: f32) {
        let scale = scale.clamp(0.25, if self.on_cpu() { 0.5 } else { 1.0 });
        if scale == self.scale {
            return;
        }
        self.scale = scale;
        self.make_lows();
    }

    /// The first screen as big as screen `i`: they show the same scene, kept in that one's `low`.
    fn same_as(&self, i: usize) -> usize {
        let size = |s: &Screen<W>| (s.config.width, s.config.height);
        self.screens.iter().position(|s| size(s) == size(&self.screens[i])).unwrap_or(i)
    }

    fn make_lows(&mut self) {
        for i in 0..self.screens.len() {
            self.screens[i].low = self.make_low(i);
        }
    }

    fn make_low(&self, i: usize) -> Option<LowRes> {
        let shared = (0..self.screens.len()).any(|j| j != i && self.same_as(j) == i);
        if self.same_as(i) != i || (self.scale >= 0.999 && !shared) {
            return None;
        }
        let c = &self.screens[i].config;
        let size = [((c.width as f32 * self.scale) as u32).max(1), ((c.height as f32 * self.scale) as u32).max(1)];
        let tex = self.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = tex.create_view(&Default::default());
        let blit = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.blit_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::TextureView(&view) },
                wgpu::BindGroupEntry { binding: 5, resource: wgpu::BindingResource::Sampler(&self.sampler) },
            ],
        });
        Some(LowRes { view, blit, size })
    }

    /// Draw every screen except those marked in `skip` (covered by windows).
    /// Returns `false` if any active surface failed to acquire a frame.
    pub fn render(&mut self, mut u: Uniforms, skip: &[bool]) -> bool {
        let mut ok = true;
        let count = particle_count(&u);
        let begin = |enc: &'_ mut wgpu::CommandEncoder, view: &'_ wgpu::TextureView, load: wgpu::LoadOp<wgpu::Color>| {
            enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    resolve_target: None,
                    ops: wgpu::Operations { load, store: wgpu::StoreOp::Store },
                })],
                ..Default::default()
            })
            .forget_lifetime()
        };
        let clear = wgpu::LoadOp::Clear(wgpu::Color::BLACK);
        let hidden = |i: usize| skip.get(i).copied().unwrap_or(false);
        // per group of same-sized screens: is this frame's scene in the shared target yet?
        let mut drawn = vec![false; self.screens.len()];
        for (i, s) in self.screens.iter().enumerate() {
            if hidden(i) {
                continue;
            }
            let group = self.same_as(i);
            // at full resolution a screen with nobody to share with is drawn to directly
            let alone = !(0..self.screens.len()).any(|j| j != i && !hidden(j) && self.same_as(j) == group);
            let low = self.screens[group].low.as_ref().filter(|_| self.scale < 0.999 || !alone);
            u.res = match low {
                Some(l) => [l.size[0] as f32, l.size[1] as f32],
                None => [s.config.width as f32, s.config.height as f32],
            };
            self.queue.write_buffer(&s.ubuf, 0, bytemuck::bytes_of(&u));
            let frame = match s.surface.get_current_texture() {
                Ok(f) => f,
                Err(_) => {
                    ok = false;
                    s.surface.configure(&self.device, &s.config);
                    continue;
                }
            };
            let view = frame.texture.create_view(&Default::default());
            let mut enc = self.device.create_command_encoder(&Default::default());
            if low.is_none() || !drawn[group] {
                // scene -> its own target if scaling or sharing, else straight to the screen
                let mut pass = begin(&mut enc, low.map_or(&view, |l| &l.view), clear);
                pass.set_bind_group(0, &s.bind, &[]);
                pass.set_pipeline(&self.main_pipe);
                pass.draw(0..3, 0..1);
                let gusts = gust_count(&u);
                if gusts > 0 {
                    pass.set_pipeline(&self.gust_pipe);
                    pass.draw(0..6, 0..gusts);
                }
                if count > 0 {
                    pass.set_pipeline(&self.part_pipe);
                    pass.draw(0..6, 0..count);
                }
            }
            drawn[group] = true;
            if let Some(l) = low {
                let mut pass = begin(&mut enc, &view, clear);
                pass.set_bind_group(0, &l.blit, &[]);
                pass.set_pipeline(&self.blit_pipe);
                pass.draw(0..3, 0..1);
            }
            // widgets always at native resolution, on top
            let mine: Vec<&Overlay> = self.overlays.iter().flatten().filter(|o| o.screen == i).collect();
            if !mine.is_empty() {
                let mut pass = begin(&mut enc, &view, wgpu::LoadOp::Load);
                pass.set_pipeline(&self.widget_pipe);
                for o in mine {
                    pass.set_bind_group(0, &o.bind, &[]);
                    pass.draw(0..6, 0..1);
                }
            }
            self.queue.submit(Some(enc.finish()));
            frame.present();
        }
        ok
    }

    /// Draw one frame at `w`×`h` into memory, without a window (`--record`).
    pub fn render_offscreen(&mut self, mut u: Uniforms, w: u32, h: u32) -> image::RgbaImage {
        u.res = [w as f32, h as f32];
        let ubuf = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None, size: std::mem::size_of::<Uniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false,
        });
        self.queue.write_buffer(&ubuf, 0, bytemuck::bytes_of(&u));
        let bind = self.make_bind(&ubuf);
        let size = wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 };
        let tex = self.device.create_texture(&wgpu::TextureDescriptor {
            label: None, size, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2,
            format: self.format, usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC, view_formats: &[],
        });
        let view = tex.create_view(&Default::default());
        let row = (4 * w).div_ceil(256) * 256;
        let out = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None, size: (row * h) as u64, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false,
        });
        let mut enc = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view, resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
                })],
                ..Default::default()
            });
            pass.set_bind_group(0, &bind, &[]);
            pass.set_pipeline(&self.main_pipe);
            pass.draw(0..3, 0..1);
            let gusts = gust_count(&u);
            if gusts > 0 {
                pass.set_pipeline(&self.gust_pipe);
                pass.draw(0..6, 0..gusts);
            }
            let count = particle_count(&u);
            if count > 0 {
                pass.set_pipeline(&self.part_pipe);
                pass.draw(0..6, 0..count);
            }
        }
        enc.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo { texture: &tex, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            wgpu::TexelCopyBufferInfo { buffer: &out, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(h) } },
            size,
        );
        self.queue.submit(Some(enc.finish()));
        out.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        self.device.poll(wgpu::Maintain::Wait);
        let data = out.slice(..).get_mapped_range();
        let mut img = image::RgbaImage::new(w, h);
        for y in 0..h {
            let src = &data[(y * row) as usize..(y * row + 4 * w) as usize];
            img.as_mut()[(y * 4 * w) as usize..((y + 1) * 4 * w) as usize].copy_from_slice(src);
        }
        img
    }
}

fn picture(device: &wgpu::Device, queue: &wgpu::Queue, img: &image::RgbaImage) -> Picture {
    let (tex, view) = upload(device, queue, img);
    let (glow_tex, glow) = upload(device, queue, &bloom(img));
    Picture { tex, view, glow_tex, glow }
}

fn write_raw(queue: &wgpu::Queue, tex: &wgpu::Texture, bpp: u32, data: &[u8], width: u32, height: u32) {
    let size = wgpu::Extent3d { width, height, depth_or_array_layers: 1 };
    if size != tex.size() {
        return;
    }
    queue.write_texture(
        wgpu::TexelCopyTextureInfo { texture: tex, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
        data,
        wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(bpp * width), rows_per_image: Some(height) },
        size,
    );
}

fn write(queue: &wgpu::Queue, tex: &wgpu::Texture, img: &image::RgbaImage) {
    write_raw(queue, tex, 4, img, img.width(), img.height());
}

fn write_rg8(queue: &wgpu::Queue, tex: &wgpu::Texture, data: &[u8], width: u32, height: u32) {
    write_raw(queue, tex, 2, data, width, height);
}

/// Small, blurred copy of only the bright parts of the image (computed once per image).
/// Its alpha holds the brightness of each spot's surroundings, for Shadows / Highlights.
pub fn bloom(img: &image::RgbaImage) -> image::RgbaImage {
    let w = (img.width() / 8).clamp(1, 320);
    let h = (w as u64 * img.height() as u64 / img.width().max(1) as u64).max(1) as u32;
    let small = image::imageops::resize(img, w, h, image::imageops::FilterType::Triangle);
    let luma = image::GrayImage::from_fn(w, h, |x, y| {
        let p = small.get_pixel(x, y);
        image::Luma([(0.299 * p[0] as f32 + 0.587 * p[1] as f32 + 0.114 * p[2] as f32) as u8])
    });
    // ~2.5 % of the picture's width around each spot
    let around = image::imageops::blur(&luma, w as f32 / 40.0);
    let mut bright = small;
    for p in bright.pixels_mut() {
        for c in 0..3 {
            let v = p[c] as f32 / 255.0;
            p[c] = (((v - 0.55).max(0.0) / 0.45) * 255.0) as u8; // keep headroom, scaled back in shader
        }
    }
    let mut out = image::imageops::blur(&bright, w as f32 / 100.0);
    for (p, l) in out.pixels_mut().zip(around.pixels()) {
        p[3] = l[0];
    }
    out
}

fn upload_raw(device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat, bpp: u32, data: &[u8], width: u32, height: u32) -> (wgpu::Texture, wgpu::TextureView) {
    let size = wgpu::Extent3d { width, height, depth_or_array_layers: 1 };
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    write_raw(queue, &tex, bpp, data, width, height);
    let view = tex.create_view(&Default::default());
    (tex, view)
}

fn upload(device: &wgpu::Device, queue: &wgpu::Queue, img: &image::RgbaImage) -> (wgpu::Texture, wgpu::TextureView) {
    upload_raw(device, queue, wgpu::TextureFormat::Rgba8Unorm, 4, img, img.width(), img.height())
}

fn upload_rg8(device: &wgpu::Device, queue: &wgpu::Queue, data: &[u8], width: u32, height: u32) -> (wgpu::Texture, wgpu::TextureView) {
    upload_raw(device, queue, wgpu::TextureFormat::Rg8Unorm, 2, data, width, height)
}

#[cfg(test)]
mod tests {
    /// The shader is only compiled when the wallpaper starts; catch mistakes here instead.
    #[test]
    fn shader_compiles() {
        let module = naga::front::wgsl::parse_str(include_str!("shader.wgsl")).expect("parse");
        naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::empty())
            .validate(&module)
            .expect("validate");
    }

    #[test]
    fn uniforms_match_shader() {
        assert_eq!(std::mem::size_of::<super::Uniforms>(), 56 * 4);
    }

    #[test]
    fn fireflies_skip_full_daylight() {
        let fx = crate::config::Effects { particles: "fireflies".into(), amount: 120, ..Default::default() };
        let u = |e: &crate::config::Effects, w: [f32; 4]| super::Uniforms::new(e, [1920.0, 1080.0], 0.0, w, &crate::grade::Grade::NEUTRAL);
        assert_eq!(super::particle_count(&u(&fx, [0.0, 0.0, 1.0, 0.0])), 0);
        assert_eq!(super::particle_count(&u(&fx, [1.0, 0.0, 0.0, 0.0])), 120);
        assert_eq!(super::particle_count(&u(&fx, [0.0, 1.0, 0.0, 0.0])), 120);
        assert_eq!(super::particle_count(&u(&fx, [0.0, 0.0, 0.0, 1.0])), 120);
        assert_eq!(super::particle_count(&u(&fx, [0.0, 0.0, 0.5, 0.5])), 120);
        let rain = crate::config::Effects { particles: "rain".into(), amount: 300, ..Default::default() };
        assert_eq!(super::particle_count(&u(&rain, [0.0, 0.0, 1.0, 0.0])), 300);
    }

    #[test]
    fn wind_gusts_flag_in_uniforms() {
        let on = crate::config::Effects::default();
        assert!(on.wind_gusts);
        let u_on = super::Uniforms::new(&on, [1920.0, 1080.0], 0.0, [0.0, 0.0, 1.0, 0.0], &crate::grade::Grade::NEUTRAL);
        assert_eq!(u_on.opt[1], 1.0);

        let off = crate::config::Effects { wind_gusts: false, ..Default::default() };
        let u_off = super::Uniforms::new(&off, [1920.0, 1080.0], 0.0, [0.0, 0.0, 1.0, 0.0], &crate::grade::Grade::NEUTRAL);
        assert_eq!(u_off.opt[1], 0.0);
    }
}
