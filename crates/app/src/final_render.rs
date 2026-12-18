//! Final Rendering on the card: the path tracer (`powerwhittle_final_render::SHADER`) run on
//! the window's device, a tile at a time, in short batches of samples, on a thread of its
//! own so the window stays smooth. Each tile warms up until its grain is under the quality's
//! target (or the most samples are taken); then its sums come back, and once every tile is in,
//! the clean-up and the background make the picture.
//!
//! Each batch is waited for before the next is sent, and sized from the last one's time to
//! keep the card a few tens of milliseconds: Windows resets a card whose work runs over about
//! two seconds.

use eframe::egui_wgpu::wgpu;
use powerwhittle_final_render::grid::{Grid, Pyramid};
use powerwhittle_final_render::look::Background;
use powerwhittle_final_render::picture::Picture;
use powerwhittle_final_render::scene::{Batch, MEASURE_GROUP, Scene, TRACE_GROUP};
use powerwhittle_final_render::tiles::{Assembly, Sums, TILE, Tile, tiles};
use powerwhittle_final_render::warm_up::{LEAST_SAMPLES, Quality, Warm, WarmUp};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// The longest the card is waited on for one batch: it takes tens of milliseconds, so a card
/// silent this long is lost or hung.
const WAIT_MOST: Duration = Duration::from_secs(30);
/// Storage buffers the shader binds at once.
const STORAGE_BUFFERS: u32 = 7;

/// The window's card: its device and queue, shared with the 3D view.
#[derive(Clone)]
pub struct Card {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
}

impl Card {
    /// The card the window draws with.
    pub fn of(rs: &eframe::egui_wgpu::RenderState) -> Self {
        Self {
            device: rs.device.clone(),
            queue: rs.queue.clone(),
        }
    }
}

/// One picture to make.
#[derive(Clone)]
pub struct Job {
    pub grid: Arc<Grid>,
    /// What the card holds for the grid, kept from one picture to the next: the shader is
    /// built and the grid sent once, not on every turn of the sun.
    pub kept: Arc<Kept>,
    pub scene: Scene,
    pub width: u32,
    pub height: u32,
    pub quality: Quality,
    pub background: Background,
    pub exposure: f32,
}

/// Why a picture could not be made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The card cannot run the shader (too few storage buffers: an old card on OpenGL).
    CardTooSmall,
    /// The grid is bigger than the card takes in one buffer.
    TooBig,
    /// The card stopped answering, or a buffer could not be read back.
    Lost(String),
}

/// Where a picture being made is.
#[derive(Clone, Debug, Default)]
pub struct State {
    /// How far it has come, 0 to 1.
    pub done: f32,
    /// The finished picture, once there is one.
    pub picture: Option<Arc<Picture>>,
    pub failed: Option<Failure>,
    /// It is over: finished, stopped, cancelled or failed.
    pub over: bool,
}

/// A picture being made on its own thread.
pub struct Render {
    state: Arc<Mutex<State>>,
    /// Stop now and keep what there is (marked not finished).
    stop: Arc<AtomicBool>,
    /// Stop now and keep nothing: the settings changed.
    cancel: Arc<AtomicBool>,
}

impl Render {
    /// A picture that never starts: for tests of the window round it, with no card.
    #[cfg(test)]
    pub fn waiting() -> Self {
        Self {
            state: Arc::new(Mutex::new(State::default())),
            stop: Arc::new(AtomicBool::new(false)),
            cancel: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Starts making `job` on `card`. A picture to save is logged as a job (`logged`); the
    /// window's own, made again at every change of a setting, only at Debug.
    pub fn start(card: Card, job: Job, logged: bool) -> Self {
        let state = Arc::new(Mutex::new(State::default()));
        let (stop, cancel) = (
            Arc::new(AtomicBool::new(false)),
            Arc::new(AtomicBool::new(false)),
        );
        let (told, stopping, cancelling) =
            (Arc::clone(&state), Arc::clone(&stop), Arc::clone(&cancel));
        let thread = powerwhittle_core::work::background("final rendering", move || {
            let what = format!(
                "Final Rendering {} x {}, {:?}, {:?}",
                job.width, job.height, job.quality, job.scene.stock
            );
            let doing = logged.then(|| powerwhittle_bug_report::logs::doing(&what));
            let started = Instant::now();
            let report = |done: f32| {
                if let Ok(mut s) = told.lock() {
                    s.done = done;
                }
            };
            let out = run(&card, &job, &stopping, &cancelling, report);
            let mut s = told
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            match out {
                Ok(Some(picture)) => {
                    let how = if picture.unfinished {
                        "not finished"
                    } else {
                        "clean"
                    };
                    match doing {
                        Some(d) => d.finished(how),
                        None => {
                            log::debug!(
                                "{what}: {how} in {:.2} s",
                                started.elapsed().as_secs_f64()
                            );
                        }
                    }
                    (s.picture, s.done) = (Some(Arc::new(picture)), 1.0);
                }
                // cancelled: `doing` logs it stopped as it goes
                Ok(None) => {}
                Err(failure) => {
                    log::error!("{what} failed: {failure:?}");
                    if let Some(d) = doing {
                        d.failed(&format!("{failure:?}"));
                    }
                    s.failed = Some(failure);
                }
            }
            s.over = true;
        });
        if let Err(e) = thread {
            log::error!("Final Rendering could not start: {e}");
            let mut s = state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            (s.failed, s.over) = (Some(Failure::Lost(e.to_string())), true);
        }
        Self {
            state,
            stop,
            cancel,
        }
    }

    /// Where it is now.
    pub fn state(&self) -> State {
        self.state
            .lock()
            .map_or_else(|e| e.into_inner().clone(), |s| s.clone())
    }

    /// Stops it, keeping the best picture so far.
    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }

    /// Stops it, keeping nothing.
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

impl Drop for Render {
    fn drop(&mut self) {
        self.cancel();
    }
}

/// Whether `limits` let the shader run on `grid`'s pyramid.
pub fn fits(limits: &wgpu::Limits, pyramid: &Pyramid) -> Result<(), Failure> {
    if limits.max_storage_buffers_per_shader_stage < STORAGE_BUFFERS {
        return Err(Failure::CardTooSmall);
    }
    let most = limits
        .max_buffer_size
        .min(limits.max_storage_buffer_binding_size);
    let biggest = (pyramid.top.len() * 4) as u64;
    let tile = u64::from(TILE * TILE) * 32;
    if biggest > most || tile > most {
        return Err(Failure::TooBig);
    }
    Ok(())
}

/// What the card holds for the grid last drawn, built on the picture's own thread the
/// first time it is drawn. One picture is made at a time: a new one waits for the last to
/// let go (a cancelled one does within a batch).
#[derive(Default)]
pub struct Kept(Mutex<Option<(Arc<Grid>, Arc<Prepared>)>>);

/// A grid on the card: its pyramid, and the shader and buffers to draw it.
pub struct Prepared {
    pyramid: Pyramid,
    bench: Mutex<Bench>,
}

impl Kept {
    /// What the card holds for `grid`: kept, or built now.
    fn for_grid(&self, card: &Card, grid: &Arc<Grid>) -> Result<Arc<Prepared>, Failure> {
        let mut kept = self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some((g, p)) = kept.as_ref()
            && Arc::ptr_eq(g, grid)
        {
            return Ok(Arc::clone(p));
        }
        // the last grid's buffers go before the next one's are made
        *kept = None;
        let pyramid = grid.pyramid();
        fits(&card.device.limits(), &pyramid)?;
        let bench = Mutex::new(Bench::new(card, &pyramid, &grid.paint));
        let prepared = Arc::new(Prepared { pyramid, bench });
        *kept = Some((Arc::clone(grid), Arc::clone(&prepared)));
        Ok(prepared)
    }
}

/// What the card holds for one picture: the shader, the grid, and one tile's sums.
struct Bench {
    trace: wgpu::ComputePipeline,
    measure: wgpu::ComputePipeline,
    bind_group: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    light: wgpu::Buffer,
    moments: wgpu::Buffer,
    surface: wgpu::Buffer,
    sums: wgpu::Buffer,
}

fn storage(device: &wgpu::Device, label: &str, size: u64) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: size.max(16),
        usage: wgpu::BufferUsages::STORAGE
            | wgpu::BufferUsages::COPY_SRC
            | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

impl Bench {
    fn new(card: &Card, pyramid: &Pyramid, paint: &[u32]) -> Self {
        use wgpu::util::DeviceExt;
        let device = &card.device;
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("final rendering"),
            source: wgpu::ShaderSource::Wgsl(powerwhittle_final_render::SHADER.into()),
        });
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Buffer {
                ty,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let read = wgpu::BufferBindingType::Storage { read_only: true };
        let write = wgpu::BufferBindingType::Storage { read_only: false };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("final rendering"),
            entries: &[
                entry(0, wgpu::BufferBindingType::Uniform),
                entry(1, read),
                entry(2, read),
                entry(3, read),
                entry(4, write),
                entry(5, write),
                entry(6, write),
                entry(7, write),
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("final rendering"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = |entry_point: &str| {
            device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some(entry_point),
                layout: Some(&pipeline_layout),
                module: &module,
                entry_point: Some(entry_point),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                cache: None,
            })
        };
        let init = |label, contents: &[u8], usage| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(label),
                contents,
                usage,
            })
        };
        let paint: Vec<u8> = if paint.is_empty() {
            vec![0; 4]
        } else {
            paint.iter().flat_map(|p| p.to_ne_bytes()).collect()
        };
        let read_only = wgpu::BufferUsages::STORAGE;
        let tops = init("final rendering tops", &pyramid.top_bytes(), read_only);
        let unders = init("final rendering unders", &pyramid.under_bytes(), read_only);
        let paint = init("final rendering paint", &paint, read_only);
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("final rendering scene"),
            size: powerwhittle_final_render::scene::SCENE_BYTES as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let pixels = u64::from(TILE * TILE);
        let light = storage(device, "final rendering light", pixels * 16);
        let moments = storage(device, "final rendering moments", pixels * 8);
        let surface = storage(device, "final rendering surface", pixels * 32);
        let groups = u64::from((TILE * TILE).div_ceil(MEASURE_GROUP));
        let sums = storage(device, "final rendering sums", groups * 8);
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("final rendering"),
            layout: &layout,
            entries: &[
                bind(0, &uniform),
                bind(1, &tops),
                bind(2, &unders),
                bind(3, &paint),
                bind(4, &light),
                bind(5, &moments),
                bind(6, &surface),
                bind(7, &sums),
            ],
        });
        Self {
            trace: pipeline("trace"),
            measure: pipeline("measure"),
            bind_group,
            uniform,
            light,
            moments,
            surface,
            sums,
        }
    }

    /// One batch of samples over `tile`, then its grain: the variance of each pixel's mean
    /// averaged over those showing material.
    fn batch(&self, card: &Card, uniform: &[u8], tile: Tile) -> Result<f64, Failure> {
        card.queue.write_buffer(&self.uniform, 0, uniform);
        let mut encoder = card
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("final rendering"),
            });
        let groups = (tile.width * tile.height).div_ceil(MEASURE_GROUP);
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("final rendering"),
                timestamp_writes: None,
            });
            pass.set_bind_group(0, &self.bind_group, &[]);
            pass.set_pipeline(&self.trace);
            pass.dispatch_workgroups(
                tile.width.div_ceil(TRACE_GROUP),
                tile.height.div_ceil(TRACE_GROUP),
                1,
            );
            pass.set_pipeline(&self.measure);
            pass.dispatch_workgroups(groups, 1, 1);
        }
        card.queue.submit([encoder.finish()]);
        // read straight after: the copy waits on the batch, and the wait times both
        let sums = read(card, &self.sums, u64::from(groups) * 8)?;
        let (mut grain, mut count) = (0.0, 0.0);
        for [sum, n] in sums.as_chunks::<2>().0 {
            grain += f64::from(*sum);
            count += f64::from(*n);
        }
        Ok(if count > 0.0 { grain / count } else { 0.0 })
    }

    /// `tile`'s sums after `samples` samples a pixel.
    fn sums(&self, card: &Card, tile: Tile, samples: u32) -> Result<Sums, Failure> {
        let pixels = u64::from(tile.width * tile.height);
        let light = read(card, &self.light, pixels * 16)?;
        let moments = read(card, &self.moments, pixels * 8)?;
        let surface = read(card, &self.surface, pixels * 32)?;
        Ok(Sums {
            samples,
            light: light
                .as_chunks::<4>()
                .0
                .iter()
                .map(|c| [c[0], c[1], c[2], c[3]])
                .collect(),
            moments: moments.as_chunks::<2>().0.to_vec(),
            surface: surface.as_chunks::<8>().0.to_vec(),
        })
    }
}

fn bind(binding: u32, buffer: &wgpu::Buffer) -> wgpu::BindGroupEntry<'_> {
    wgpu::BindGroupEntry {
        binding,
        resource: buffer.as_entire_binding(),
    }
}

/// Waits for `sent` to be done on the card (not the window's own drawing, sent meanwhile).
fn wait(card: &Card, sent: wgpu::SubmissionIndex) -> Result<(), Failure> {
    card.device
        .poll(wgpu::PollType::Wait {
            submission_index: Some(sent),
            timeout: Some(WAIT_MOST),
        })
        .map(|_| ())
        .map_err(|e| Failure::Lost(e.to_string()))
}

/// The first `size` bytes of `source`, as f32s, read back from the card.
fn read(card: &Card, source: &wgpu::Buffer, size: u64) -> Result<Vec<f32>, Failure> {
    let staging = card.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("final rendering read"),
        size,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut encoder = card
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("final rendering read"),
        });
    encoder.copy_buffer_to_buffer(source, 0, &staging, 0, size);
    let sent = card.queue.submit([encoder.finish()]);
    let mapped = Arc::new(AtomicBool::new(false));
    let told = Arc::clone(&mapped);
    staging
        .slice(..)
        .map_async(wgpu::MapMode::Read, move |result| {
            told.store(result.is_ok(), Ordering::Relaxed);
        });
    wait(card, sent)?;
    if !mapped.load(Ordering::Relaxed) {
        return Err(Failure::Lost("a result could not be read back".into()));
    }
    let out = {
        let view = staging.get_mapped_range(..).expect("mapped");
        view.as_chunks::<4>()
            .0
            .iter()
            .map(|b| f32::from_ne_bytes(*b))
            .collect()
    };
    staging.unmap();
    Ok(out)
}

/// Makes `job`'s picture on `card`, telling `report` how far it has come. `None` when
/// cancelled; a stopped picture is kept, marked not finished.
#[expect(clippy::cast_precision_loss, reason = "tile counts")]
pub fn run(
    card: &Card,
    job: &Job,
    stop: &AtomicBool,
    cancel: &AtomicBool,
    report: impl Fn(f32),
) -> Result<Option<Picture>, Failure> {
    let prepared = job.kept.for_grid(card, &job.grid)?;
    let pyramid = &prepared.pyramid;
    let bench = prepared
        .bench
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let all = tiles(job.width, job.height);
    let mut assembly = Assembly::new(job.width, job.height);
    let mut unfinished = false;
    for (n, &tile) in all.iter().enumerate() {
        let mut warm = WarmUp::new(job.quality);
        let mut size = 1;
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Ok(None);
            }
            // once stopped, the tiles left get just enough samples to fill the picture
            let stopping = stop.load(Ordering::Relaxed);
            if stopping && warm.samples >= LEAST_SAMPLES {
                unfinished = true;
                break;
            }
            // batches end on the warm-up's check points, so the picture stops after the same
            // samples whatever the card's pace: the same job comes out the same
            let samples = if stopping {
                LEAST_SAMPLES - warm.samples
            } else {
                size.min(warm.next_check() - warm.samples).max(1)
            };
            let batch = Batch {
                width: job.width,
                height: job.height,
                left: tile.left,
                top: tile.top,
                tile_width: tile.width,
                tile_height: tile.height,
                first: warm.samples,
                samples,
            };
            let started = Instant::now();
            let grain = bench.batch(card, &job.scene.uniform(pyramid, batch), tile)?;
            size = WarmUp::next_batch(samples, started.elapsed().as_secs_f64());
            if !stopping && warm.samples + samples < warm.next_check() {
                warm.taken(samples);
                continue;
            }
            match warm.add(samples, grain) {
                Warm::Ready => break,
                Warm::Capped => {
                    unfinished = true;
                    break;
                }
                Warm::Warming(part) => report((n as f32 + part) / all.len() as f32),
            }
        }
        assembly.put(tile, &bench.sums(card, tile, warm.samples)?);
        report((n + 1) as f32 / all.len() as f32);
    }
    let mut picture = assembly.finish(job.background, job.exposure);
    picture.unfinished = unfinished;
    Ok(Some(picture))
}

/// Waits for a wgpu future: on native they are ready as soon as they are polled.
#[cfg(test)]
fn block_on<F: Future>(f: F) -> F::Output {
    let mut f = std::pin::pin!(f);
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    loop {
        if let std::task::Poll::Ready(out) = f.as_mut().poll(&mut cx) {
            return out;
        }
        std::thread::yield_now();
    }
}

/// A card to test on, or none: headless, the tests then pass without testing. Windows CI
/// runs them on WARP, so every grid they draw is tiny.
#[cfg(test)]
pub(crate) fn test_card() -> Option<Card> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter =
        block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).ok()?;
    let (device, queue) =
        block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).ok()?;
    eprintln!("testing on {}", adapter.get_info().name);
    Some(Card { device, queue })
}

#[cfg(test)]
mod tests;
