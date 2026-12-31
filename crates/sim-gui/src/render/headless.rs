//! Headless GPU rendering for producing screenshots.
//!
//! Uses the same wgpu shader pipeline as the iced GUI but drives it
//! without a window. Produces pixel-identical output to the live renderer.

use std::any::Any;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::{Receiver, TryRecvError};

use iced::widget::shader::{Pipeline, Primitive};
use image::RgbaImage;

use super::shader::primitive::{LoadedTexture, load_texture_prefer_bc};
use super::shader::{GpuBcTextureData, GpuTextureData, QuadBatch, WowUiPrimitive};
use wow_ui_sim::texture::TextureManager;

const BYTES_PER_PIXEL: u32 = 4;
const READ_BACK_ROW_ALIGNMENT: u32 = 256;

/// Load unique textures for all batch texture requests.
fn load_batch_textures(
    batch: &QuadBatch,
    tex_mgr: &mut TextureManager,
) -> (Vec<GpuTextureData>, Vec<GpuBcTextureData>) {
    load_batches_textures(&[batch], tex_mgr)
}

fn load_batches_textures(
    batches: &[&QuadBatch],
    tex_mgr: &mut TextureManager,
) -> (Vec<GpuTextureData>, Vec<GpuBcTextureData>) {
    let mut textures = Vec::new();
    let mut bc_textures = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for request in batches.iter().flat_map(|batch| {
        batch
            .texture_requests
            .iter()
            .chain(&batch.mask_texture_requests)
    }) {
        if seen.contains(&request.path) {
            continue;
        }
        if let Some(loaded) = load_texture_prefer_bc(tex_mgr, &request.path) {
            seen.insert(request.path.clone());
            match loaded {
                LoadedTexture::Rgba(data) => textures.push(data),
                LoadedTexture::Bc(data) => bc_textures.push(data),
            }
        }
    }
    (textures, bc_textures)
}

static GPU_DEVICE_LIFETIME: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Serializes headless and test wgpu instance/device lifetimes within one process.
///
/// Workaround: on the NVIDIA 615 Vulkan driver, concurrent instance/device
/// teardown on one thread and command encoding on another deadlock inside
/// libvulkan/libnvidia-eglcore (the parallel lib test run hung for hours).
/// Parallel test adapter probes also crash in Vulkan extension enumeration
/// while another thread initializes/unloads an ICD. Test-created devices must
/// use this same lock, not a separate test-local mutex.
/// Hold the guard from before the instance is created until after all device
/// resources are dropped. Tests that override BC support also hold this lock:
/// atlas initialization writes the same flag. Reassess the device-lifetime
/// lock when parallel GPU lifetimes no longer crash or deadlock.
pub fn lock_gpu_device_lifetime() -> std::sync::MutexGuard<'static, ()> {
    GPU_DEVICE_LIFETIME
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Create a headless wgpu device and queue.
fn create_headless_device() -> Result<(wgpu::Device, wgpu::Queue), String> {
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
        backends: wgpu::Backends::all(),
        ..Default::default()
    });

    pollster::block_on(async {
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::default(),
                compatible_surface: None,
                force_fallback_adapter: std::env::var("WOW_SIM_SOFTWARE_RENDER")
                    .is_ok_and(|v| v == "1" || v == "true"),
            })
            .await
            .map_err(|error| format!("Failed to find GPU adapter: {error}"))?;
        request_headless_device(&adapter).await
    })
}

async fn request_headless_device(
    adapter: &wgpu::Adapter,
) -> Result<(wgpu::Device, wgpu::Queue), String> {
    // Request BC texture compression if available (for direct BLP upload)
    let features = if adapter
        .features()
        .contains(wgpu::Features::TEXTURE_COMPRESSION_BC)
    {
        wgpu::Features::TEXTURE_COMPRESSION_BC
    } else {
        wgpu::Features::empty()
    };
    adapter
        .request_device(&wgpu::DeviceDescriptor {
            required_features: features,
            ..Default::default()
        })
        .await
        .map_err(|error| format!("Failed to create GPU device: {error}"))
}

/// Create a render target texture and its view.
fn create_render_target(
    device: &wgpu::Device,
    width: u32,
    height: u32,
    format: wgpu::TextureFormat,
) -> (wgpu::Texture, wgpu::TextureView) {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("Screenshot Render Target"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    (texture, view)
}

struct ReadBackBufferLayout {
    bytes_per_row: u32,
    size_bytes: u64,
}

fn read_back_buffer_layout(width: u32, height: u32) -> ReadBackBufferLayout {
    let row_bytes = width * BYTES_PER_PIXEL;
    let bytes_per_row = (row_bytes + READ_BACK_ROW_ALIGNMENT - 1) & !(READ_BACK_ROW_ALIGNMENT - 1);
    ReadBackBufferLayout {
        bytes_per_row,
        size_bytes: (bytes_per_row * height) as u64,
    }
}

fn create_read_back_buffer(device: &wgpu::Device, layout: &ReadBackBufferLayout) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("Screenshot Output Buffer"),
        size: layout.size_bytes,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    })
}

fn copy_render_texture_to_read_back_buffer(
    encoder: &mut wgpu::CommandEncoder,
    render_texture: &wgpu::Texture,
    output_buffer: &wgpu::Buffer,
    width: u32,
    height: u32,
    bytes_per_row: u32,
) {
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: render_texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: output_buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bytes_per_row),
                rows_per_image: Some(height),
            },
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
}

fn map_read_back_buffer(
    device: &wgpu::Device,
    output_buffer: &wgpu::Buffer,
) -> Result<wgpu::BufferView, String> {
    let buffer_slice = output_buffer.slice(..);
    let (sender, receiver) = std::sync::mpsc::channel();
    buffer_slice.map_async(wgpu::MapMode::Read, move |result| {
        // The receiver is gone only after the wait reported an error.
        let _ = sender.send(result);
    });
    wait_for_mapping(
        || device.poll(wgpu::PollType::wait_indefinitely()),
        &receiver,
    )?;
    Ok(buffer_slice.get_mapped_range())
}

/// Polls until the map callback reports. A wait that times out is not a failure:
/// the GPU still works, and wgpu's GL backend ends an unlimited wait after 4.3 s.
/// wgpu panics in `poll` when the device fails, so the panic becomes the error.
fn wait_for_mapping(
    mut poll: impl FnMut() -> Result<wgpu::PollStatus, wgpu::PollError>,
    mapping: &Receiver<Result<(), wgpu::BufferAsyncError>>,
) -> Result<(), String> {
    loop {
        let waited =
            catch_unwind(AssertUnwindSafe(&mut poll)).map_err(|panic| device_failure(&*panic))?;
        match (mapping.try_recv(), waited) {
            (Ok(mapped), _) => {
                return mapped.map_err(|error| format!("Failed to map the picture: {error}"));
            }
            (Err(TryRecvError::Empty), Err(wgpu::PollError::Timeout)) => {}
            (Err(_), Err(error)) => return Err(format!("GPU wait failed: {error}")),
            (Err(_), Ok(status)) => {
                return Err(format!("GPU work ended ({status:?}) without a picture"));
            }
        }
    }
}

fn device_failure(panic: &(dyn Any + Send)) -> String {
    let cause = panic.downcast_ref::<String>();
    let cause = cause.map_or("unknown cause", String::as_str);
    format!("GPU device failed: {cause}")
}

fn image_from_read_back_buffer(
    data: &[u8],
    width: u32,
    height: u32,
    bytes_per_row: u32,
) -> RgbaImage {
    let mut image = RgbaImage::new(width, height);
    for y in 0..height {
        let src_offset = (y * bytes_per_row) as usize;
        let row = &data[src_offset..src_offset + (width * BYTES_PER_PIXEL) as usize];
        for x in 0..width {
            let i = (x * BYTES_PER_PIXEL) as usize;
            image.put_pixel(
                x,
                y,
                image::Rgba([row[i], row[i + 1], row[i + 2], row[i + 3]]),
            );
        }
    }
    image
}

/// Copy render target to a readable buffer and read back pixels into an image.
fn read_back_pixels(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    encoder: wgpu::CommandEncoder,
    render_texture: &wgpu::Texture,
    width: u32,
    height: u32,
) -> Result<RgbaImage, String> {
    let layout = read_back_buffer_layout(width, height);
    let output_buffer = create_read_back_buffer(device, &layout);
    queue_read_back_copy(
        queue,
        encoder,
        render_texture,
        &output_buffer,
        width,
        height,
        layout.bytes_per_row,
    );
    read_back_image(device, &output_buffer, width, height, layout.bytes_per_row)
}

fn queue_read_back_copy(
    queue: &wgpu::Queue,
    encoder: wgpu::CommandEncoder,
    render_texture: &wgpu::Texture,
    output_buffer: &wgpu::Buffer,
    width: u32,
    height: u32,
    bytes_per_row: u32,
) {
    let mut encoder = encoder;
    copy_render_texture_to_read_back_buffer(
        &mut encoder,
        render_texture,
        output_buffer,
        width,
        height,
        bytes_per_row,
    );
    queue.submit(std::iter::once(encoder.finish()));
}

fn read_back_image(
    device: &wgpu::Device,
    output_buffer: &wgpu::Buffer,
    width: u32,
    height: u32,
    bytes_per_row: u32,
) -> Result<RgbaImage, String> {
    let data = map_read_back_buffer(device, output_buffer)?;
    Ok(image_from_read_back_buffer(
        &data,
        width,
        height,
        bytes_per_row,
    ))
}

fn build_headless_primitive(
    batch: &QuadBatch,
    tex_mgr: &mut TextureManager,
    glyph_atlas_data: Option<(&[u8], u32)>,
) -> WowUiPrimitive {
    let (textures, bc_textures) = load_batch_textures(batch, tex_mgr);
    let mut primitive = WowUiPrimitive::new_merged_with_textures(
        std::sync::Arc::new(batch.clone()),
        textures,
        bc_textures,
    );
    install_glyph_atlas_data(&mut primitive, glyph_atlas_data);
    primitive
}

fn install_glyph_atlas_data(
    primitive: &mut WowUiPrimitive,
    glyph_atlas_data: Option<(&[u8], u32)>,
) {
    let Some((data, size)) = glyph_atlas_data else {
        return;
    };
    primitive.glyph_atlas_data = Some(data.to_vec());
    primitive.glyph_atlas_size = size;
}

fn create_headless_pipeline_and_target(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    width: u32,
    height: u32,
) -> (
    super::shader::WowUiPipeline,
    wgpu::Texture,
    wgpu::TextureView,
) {
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let pipeline = super::shader::WowUiPipeline::new(device, queue, format);
    let (render_texture, render_view) = create_render_target(device, width, height, format);
    (pipeline, render_texture, render_view)
}

fn prepare_headless_primitive(
    primitive: &mut WowUiPrimitive,
    pipeline: &mut super::shader::WowUiPipeline,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    width: u32,
    height: u32,
) {
    let bounds = iced::Rectangle::new(
        iced::Point::ORIGIN,
        iced::Size::new(width as f32, height as f32),
    );
    let viewport =
        iced::widget::shader::Viewport::with_physical_size(iced::Size::new(width, height), 1.0);
    primitive.prepare(pipeline, device, queue, &bounds, &viewport);
}

fn clear_headless_render_target(
    device: &wgpu::Device,
    pipeline: &mut super::shader::WowUiPipeline,
    render_view: &wgpu::TextureView,
    clip_bounds: iced::Rectangle<u32>,
) -> wgpu::CommandEncoder {
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("Screenshot Encoder"),
    });
    pipeline.render_clear(
        &mut encoder,
        render_view,
        &clip_bounds,
        [0.05, 0.05, 0.08, 1.0],
    );
    encoder
}

/// Render a QuadBatch to an RGBA image using headless wgpu.
///
/// Creates a headless GPU device, sets up the same WowUiPipeline used by
/// the iced GUI, and renders to an offscreen texture. The result is read
/// back to CPU memory as an RgbaImage.
///
/// When `glyph_atlas_data` is provided, text glyphs are rendered using the
/// glyph atlas texture.
pub fn render_to_image(
    batch: &QuadBatch,
    tex_mgr: &mut TextureManager,
    width: u32,
    height: u32,
    glyph_atlas_data: Option<(&[u8], u32)>,
) -> Result<RgbaImage, String> {
    render_scene_to_image(batch, tex_mgr, width, height, glyph_atlas_data, None)
}

pub fn render_scene_to_image(
    batch: &QuadBatch,
    tex_mgr: &mut TextureManager,
    width: u32,
    height: u32,
    glyph_atlas_data: Option<(&[u8], u32)>,
    scene_size: Option<iced::Size>,
) -> Result<RgbaImage, String> {
    // The context finds out whether the device takes BC data, which the texture
    // loader reads.
    let mut context = HeadlessRenderContext::new(width, height)?;
    let mut primitive = build_headless_primitive(batch, tex_mgr, glyph_atlas_data);
    primitive.scene_size = scene_size;
    context.render(&mut primitive)
}

pub fn scene_viewport(
    width: u32,
    height: u32,
    scene_size: Option<iced::Size>,
) -> iced::Rectangle<u32> {
    let (view_width, view_height) = scene_size.map_or((width, height), |size| {
        let scale = (width as f32 / size.width).min(height as f32 / size.height);
        (
            ((size.width * scale).round() as u32).clamp(1, width),
            ((size.height * scale).round() as u32).clamp(1, height),
        )
    });
    iced::Rectangle {
        x: (width - view_width) / 2,
        y: (height - view_height) / 2,
        width: view_width,
        height: view_height,
    }
}

/// Render multiple batches with one stable GPU texture atlas.
pub fn render_batches_to_images(
    batches: &[&QuadBatch],
    tex_mgr: &mut TextureManager,
    width: u32,
    height: u32,
    glyph_atlas_data: Option<(&[u8], u32)>,
) -> Result<Vec<RgbaImage>, String> {
    let mut context = HeadlessRenderContext::new(width, height)?;
    let mut preload = build_headless_texture_preload(batches, tex_mgr, glyph_atlas_data);
    context.prepare(&mut preload);

    batches
        .iter()
        .map(|batch| {
            let mut primitive = WowUiPrimitive::new_merged(std::sync::Arc::new((*batch).clone()));
            context.render(&mut primitive)
        })
        .collect()
}

fn build_headless_texture_preload(
    batches: &[&QuadBatch],
    tex_mgr: &mut TextureManager,
    glyph_atlas_data: Option<(&[u8], u32)>,
) -> WowUiPrimitive {
    let (textures, bc_textures) = load_batches_textures(batches, tex_mgr);
    let mut primitive = WowUiPrimitive::empty();
    primitive.textures = textures;
    primitive.bc_textures = bc_textures;
    install_glyph_atlas_data(&mut primitive, glyph_atlas_data);
    primitive
}

struct HeadlessRenderContext {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: super::shader::WowUiPipeline,
    render_texture: wgpu::Texture,
    render_view: wgpu::TextureView,
    width: u32,
    height: u32,
    // Declared last so it drops after the device, queue and pipeline.
    _gpu_lifetime: std::sync::MutexGuard<'static, ()>,
}

impl HeadlessRenderContext {
    fn new(width: u32, height: u32) -> Result<Self, String> {
        let gpu_lifetime = lock_gpu_device_lifetime();
        let (device, queue) = create_headless_device()?;
        let (pipeline, render_texture, render_view) =
            create_headless_pipeline_and_target(&device, &queue, width, height);
        Ok(Self {
            device,
            queue,
            pipeline,
            render_texture,
            render_view,
            width,
            height,
            _gpu_lifetime: gpu_lifetime,
        })
    }

    fn prepare(&mut self, primitive: &mut WowUiPrimitive) {
        prepare_headless_primitive(
            primitive,
            &mut self.pipeline,
            &self.device,
            &self.queue,
            self.width,
            self.height,
        );
    }

    fn render(&mut self, primitive: &mut WowUiPrimitive) -> Result<RgbaImage, String> {
        self.prepare(primitive);
        let encoder = clear_headless_render_target(
            &self.device,
            &mut self.pipeline,
            &self.render_view,
            scene_viewport(self.width, self.height, primitive.scene_size),
        );
        read_back_pixels(
            &self.device,
            &self.queue,
            encoder,
            &self.render_texture,
            self.width,
            self.height,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{image_from_read_back_buffer, install_glyph_atlas_data, read_back_buffer_layout};
    use crate::render::shader::WowUiPrimitive;

    fn gpu_adapter_available() -> bool {
        let _gpu = super::lock_gpu_device_lifetime();
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::default());
        pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
            .is_ok()
    }

    #[test]
    fn fixed_display_screenshot_projects_into_centered_viewport() {
        if !gpu_adapter_available() {
            eprintln!("Skipping fixed display screenshot test: no GPU adapter available");
            return;
        }

        let scene = iced::Size::new(16.0, 8.0);
        let mut batch = crate::render::QuadBatch::new();
        batch.push_solid(
            iced::Rectangle::new(iced::Point::ORIGIN, scene),
            [1.0, 0.0, 0.0, 1.0],
        );
        let mut primitive = WowUiPrimitive::new_merged(std::sync::Arc::new(batch));
        primitive.scene_size = Some(scene);

        let image = super::HeadlessRenderContext::new(40, 40)
            .expect("headless GPU")
            .render(&mut primitive)
            .expect("read back");
        assert_eq!(image.dimensions(), (40, 40));
        assert_eq!(image.get_pixel(0, 10).0, [255, 0, 0, 255]);
        assert_eq!(image.get_pixel(39, 29).0, [255, 0, 0, 255]);
        assert_ne!(image.get_pixel(20, 9).0, [255, 0, 0, 255]);
        assert_ne!(image.get_pixel(20, 30).0, [255, 0, 0, 255]);
    }

    /// The client magnifies UI art bilinearly; a nearest sampler turns every
    /// upscaled icon and frame into stair-stepped pixel blocks. A 2x2 checker
    /// drawn at 16x16 has a smooth ramp through the middle only when the
    /// sampler interpolates: nearest yields nothing but 0 and 255.
    #[test]
    fn atlas_sampler_interpolates_between_texels() {
        if !gpu_adapter_available() {
            eprintln!("Skipping atlas sampler test: no GPU adapter available");
            return;
        }

        let path = r"Interface\Test\Checker2x2";
        let mut batch = crate::render::QuadBatch::default();
        batch.push_textured_path(
            iced::Rectangle::new(iced::Point::ORIGIN, iced::Size::new(16.0, 16.0)),
            path,
            [1.0, 1.0, 1.0, 1.0],
            wow_ui_sim::BlendMode::Alpha,
        );
        // black / white / white / black
        let rgba: Vec<u8> = [
            [0u8, 0, 0, 255],
            [255, 255, 255, 255],
            [255, 255, 255, 255],
            [0, 0, 0, 255],
        ]
        .concat();
        let texture = crate::render::shader::GpuTextureData {
            path: path.to_string(),
            width: 2,
            height: 2,
            rgba: rgba.into(),
        };
        let mut primitive = WowUiPrimitive::new_merged_with_textures(
            std::sync::Arc::new(batch),
            vec![texture],
            Vec::new(),
        );
        let image = super::HeadlessRenderContext::new(16, 16)
            .expect("headless GPU")
            .render(&mut primitive)
            .expect("read back");

        let row: Vec<u8> = (0..16).map(|x| image.get_pixel(x, 4).0[0]).collect();
        let intermediate = row.iter().filter(|&&v| v > 24 && v < 231).count();
        assert!(
            intermediate >= 3,
            "a magnified checker should ramp between its texels with a bilinear sampler; row 4 = {row:?}"
        );
    }

    /// A 1-texel-wide atlas strip stretched across a quad must sample its
    /// texel centre everywhere. Atlas slots are allocated in upload order, so
    /// uploading a white texture first puts its replicated right edge in the
    /// column directly left of the strip's single texel; a UV span that runs
    /// edge to edge lets the bilinear sampler blend that white into the left
    /// half of the quad, and the row reads back as a ramp instead of a
    /// constant.
    #[test]
    fn single_texel_strip_stretched_wide_reads_back_constant_row() {
        if !gpu_adapter_available() {
            eprintln!("Skipping single-texel strip test: no GPU adapter available");
            return;
        }

        let neighbour_path = r"Interface\Test\StripNeighbourWhite";
        let strip_path = r"Interface\Test\Strip1x8Blue";
        let width = 64;
        let height = 8;
        let mut batch = crate::render::QuadBatch::default();
        batch.push_textured_path(
            iced::Rectangle::new(
                iced::Point::ORIGIN,
                iced::Size::new(width as f32, height as f32),
            ),
            strip_path,
            [1.0, 1.0, 1.0, 1.0],
            wow_ui_sim::BlendMode::Alpha,
        );
        let neighbour = crate::render::shader::GpuTextureData {
            path: neighbour_path.to_string(),
            width: 2,
            height: 2,
            rgba: vec![255u8; 2 * 2 * 4].into(),
        };
        let strip = crate::render::shader::GpuTextureData {
            path: strip_path.to_string(),
            width: 1,
            height: height,
            rgba: [[0u8, 0, 255, 255]; 8].concat().into(),
        };
        // Upload order decides slot order: the white texture takes slot 0,
        // the strip slot 1, so the strip's texel is bordered on the left by
        // the white texture's replicated edge.
        let mut primitive = WowUiPrimitive::new_merged_with_textures(
            std::sync::Arc::new(batch),
            vec![neighbour, strip],
            Vec::new(),
        );
        let image = super::HeadlessRenderContext::new(width, height)
            .expect("headless GPU")
            .render(&mut primitive)
            .expect("read back");

        let row: Vec<[u8; 4]> = (0..width).map(|x| image.get_pixel(x, 4).0).collect();
        let red_max = row.iter().map(|p| p[0]).max().unwrap();
        let blue_min = row.iter().map(|p| p[2]).min().unwrap();
        assert!(
            blue_min >= 253,
            "the blue strip must cover the whole row (blue min = {blue_min}); row = {row:?}"
        );
        assert!(
            red_max <= 2,
            "a stretched 1-texel strip must not blend with the neighbouring atlas cell (red max = {red_max}); row = {row:?}"
        );
    }

    /// Parallel test threads each own a headless device. Their creation,
    /// rendering and teardown must not deadlock in the Vulkan driver.
    #[test]
    fn concurrent_headless_renders_all_complete() {
        if !gpu_adapter_available() {
            eprintln!("Skipping concurrent render test: no GPU adapter available");
            return;
        }
        let (done_tx, done_rx) = std::sync::mpsc::channel();
        for index in 0..8u8 {
            let done_tx = done_tx.clone();
            std::thread::spawn(move || {
                for _ in 0..4 {
                    let path = format!("Interface\\Test\\Concurrent{index}");
                    let mut batch = crate::render::QuadBatch::default();
                    batch.push_textured_path(
                        iced::Rectangle::new(iced::Point::ORIGIN, iced::Size::new(8.0, 8.0)),
                        &path,
                        [1.0, 1.0, 1.0, 1.0],
                        wow_ui_sim::BlendMode::Alpha,
                    );
                    let texture = crate::render::shader::GpuTextureData {
                        path,
                        width: 1,
                        height: 1,
                        rgba: vec![index, 0, 255, 255].into(),
                    };
                    let mut primitive = WowUiPrimitive::new_merged_with_textures(
                        std::sync::Arc::new(batch),
                        vec![texture],
                        Vec::new(),
                    );
                    let image = super::HeadlessRenderContext::new(8, 8)
                        .expect("headless GPU")
                        .render(&mut primitive)
                        .expect("read back");
                    assert_eq!(image.get_pixel(4, 4).0[2], 255);
                }
                done_tx.send(index).unwrap();
            });
        }
        drop(done_tx);
        let mut finished = Vec::new();
        while let Ok(index) = done_rx.recv_timeout(std::time::Duration::from_secs(120)) {
            finished.push(index);
        }
        finished.sort_unstable();
        assert_eq!(
            finished,
            (0..8).collect::<Vec<u8>>(),
            "every render thread must finish"
        );
    }

    #[test]
    fn read_back_buffer_layout_aligns_rows_to_256_bytes() {
        let layout = read_back_buffer_layout(3, 2);
        assert_eq!(layout.bytes_per_row, 256);
        assert_eq!(layout.size_bytes, 512);
    }

    #[test]
    fn image_from_read_back_buffer_ignores_row_padding() {
        let data = vec![
            1, 2, 3, 4, 5, 6, 7, 8, 99, 99, 99, 99, 9, 10, 11, 12, 13, 14, 15, 16, 88, 88, 88, 88,
        ];
        let image = image_from_read_back_buffer(&data, 2, 2, 12);

        assert_eq!(image.get_pixel(0, 0).0, [1, 2, 3, 4]);
        assert_eq!(image.get_pixel(1, 0).0, [5, 6, 7, 8]);
        assert_eq!(image.get_pixel(0, 1).0, [9, 10, 11, 12]);
        assert_eq!(image.get_pixel(1, 1).0, [13, 14, 15, 16]);
    }

    #[test]
    fn install_glyph_atlas_data_copies_pixels_and_size() {
        let mut primitive = WowUiPrimitive::empty();
        install_glyph_atlas_data(&mut primitive, Some((&[1, 2, 3, 4], 64)));

        assert_eq!(primitive.glyph_atlas_data, Some(vec![1, 2, 3, 4]));
        assert_eq!(primitive.glyph_atlas_size, 64);
    }
}

#[cfg(all(test, feature = "optional-tests"))]
#[path = "headless_colour_tests.rs"]
mod colour_tests;

#[cfg(test)]
#[path = "headless_sampler_tests.rs"]
mod sampler_tests;

#[cfg(test)]
#[path = "headless_mip_level_tests.rs"]
pub(super) mod mip_level_tests;

#[cfg(test)]
#[path = "headless_atlas_edge_tests.rs"]
mod atlas_edge_tests;

#[cfg(test)]
#[path = "headless_read_back_tests.rs"]
mod read_back_tests;
