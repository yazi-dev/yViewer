use jpeg_encoder::{ColorType, Encoder};
use std::sync::{Arc, atomic::{AtomicI32, AtomicU64, Ordering}};
use tokio::sync::watch;
use windows_capture::{
    capture::{CaptureControl, Context, GraphicsCaptureApiHandler},
    frame::Frame,
    graphics_capture_api::InternalCaptureControl,
    monitor::Monitor,
    settings::{ColorFormat, CursorCaptureSettings, DirtyRegionSettings, DrawBorderSettings,
        MinimumUpdateIntervalSettings, SecondaryWindowSettings, Settings},
};

type Flags = (watch::Sender<Vec<u8>>, Arc<AtomicI32>, Arc<AtomicU64>);

struct Handler {
    sender: watch::Sender<Vec<u8>>,
    quality: Arc<AtomicI32>,
    elapsed: Arc<AtomicU64>,
    scratch: Vec<u8>,
}

impl GraphicsCaptureApiHandler for Handler {
    type Flags = Flags;
    type Error = String;

    fn new(ctx: Context<Self::Flags>) -> Result<Self, Self::Error> {
        Ok(Self { sender: ctx.flags.0, quality: ctx.flags.1, elapsed: ctx.flags.2, scratch: Vec::new() })
    }

    fn on_frame_arrived(&mut self, frame: &mut Frame<'_>, _: InternalCaptureControl) -> Result<(), Self::Error> {
        let started = std::time::Instant::now();
        let buffer = frame.buffer().map_err(|error| error.to_string())?;
        let width = buffer.width() as usize;
        let height = buffer.height() as usize;
        let data = buffer.as_nopadding_buffer(&mut self.scratch);
        let mut jpeg = Vec::new();
        Encoder::new(&mut jpeg, self.quality.load(Ordering::Relaxed) as u8)
            .encode(data, width as u16, height as u16, ColorType::Rgba).map_err(|error| error.to_string())?;
        self.elapsed.store(started.elapsed().as_millis() as u64, Ordering::Relaxed);
        self.sender.send_replace(jpeg);
        Ok(())
    }
}

pub struct GpuCapture {
    pub frames: watch::Receiver<Vec<u8>>,
    pub quality: Arc<AtomicI32>,
    control: Option<CaptureControl<Handler, String>>,
}

impl GpuCapture {
    pub fn start(display: usize, elapsed: Arc<AtomicU64>) -> Result<Self, String> {
        let monitor = Monitor::from_index(display + 1).map_err(|error| error.to_string())?;
        let (sender, frames) = watch::channel(Vec::new());
        let quality = Arc::new(AtomicI32::new(75));
        let settings = Settings::new(monitor, CursorCaptureSettings::WithCursor, DrawBorderSettings::WithoutBorder,
            SecondaryWindowSettings::Default, MinimumUpdateIntervalSettings::Default,
            DirtyRegionSettings::Default, ColorFormat::Rgba8, (sender, quality.clone(), elapsed));
        let control = Handler::start_free_threaded(settings).map_err(|error| error.to_string())?;
        Ok(Self { frames, quality, control: Some(control) })
    }

    pub fn stop(&mut self) {
        if let Some(control) = self.control.take() { let _ = control.stop(); }
    }
}

impl Drop for GpuCapture { fn drop(&mut self) { self.stop(); } }
