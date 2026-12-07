use std::{collections::VecDeque, sync::{Arc, atomic::{AtomicBool, Ordering}}, time::Duration};
use tokio::sync::mpsc;
use wasapi::{DeviceEnumerator, Direction, SampleType, StreamMode, WaveFormat};

pub fn start() -> Result<(mpsc::Receiver<Vec<u8>>, Arc<AtomicBool>), String> {
    let (data_tx, data_rx) = mpsc::channel(8);
    let (ready_tx, ready_rx) = std::sync::mpsc::sync_channel(1);
    let running = Arc::new(AtomicBool::new(true));
    let thread_running = running.clone();
    std::thread::spawn(move || {
        let result = capture(data_tx, thread_running, ready_tx.clone());
        if let Err(error) = result { let _ = ready_tx.try_send(Err(error)); }
    });
    match ready_rx.recv_timeout(Duration::from_secs(5)) {
        Ok(Ok(())) => Ok((data_rx, running)),
        Ok(Err(error)) => Err(error),
        Err(error) => Err(error.to_string()),
    }
}

fn capture(sender: mpsc::Sender<Vec<u8>>, running: Arc<AtomicBool>, ready: std::sync::mpsc::SyncSender<Result<(), String>>) -> Result<(), String> {
    wasapi::initialize_mta().ok().map_err(|err| err.to_string())?;
    let enumerator = DeviceEnumerator::new().map_err(|err| err.to_string())?;
    let device = enumerator.get_default_device(Direction::Render).map_err(|err| err.to_string())?;
    let mut client = device.get_iaudioclient().map_err(|err| err.to_string())?;
    let format = WaveFormat::new(32, 32, SampleType::Float, 32000, 1, None);
    let (_, period) = client.get_device_period().map_err(|err| err.to_string())?;
    let mode = StreamMode::EventsShared { autoconvert: true, buffer_duration_hns: period };
    client.initialize_client(&format, Direction::Capture, mode, None).map_err(|err| err.to_string())?;
    let event = client.set_get_eventhandle().map_err(|err| err.to_string())?;
    let capturer = client.get_audiocaptureclient().map_err(|err| err.to_string())?;
    client.start_stream().map_err(|err| err.to_string())?;
    let _ = ready.send(Ok(()));
    let mut queue = VecDeque::new();
    while running.load(Ordering::Relaxed) && !sender.is_closed() {
        capturer.read_from_device_to_deque(&mut queue).map_err(|err| err.to_string())?;
        while queue.len() >= 512 * 4 {
            let mut pcm = Vec::with_capacity(512 * 2);
            for _ in 0..512 {
                let sample = f32::from_le_bytes([queue.pop_front().unwrap(), queue.pop_front().unwrap(), queue.pop_front().unwrap(), queue.pop_front().unwrap()]);
                let sample = (sample.clamp(-1.0, 1.0) * 32767.0) as i16;
                pcm.extend_from_slice(&sample.to_le_bytes());
            }
            let _ = sender.try_send(pcm);
        }
        let _ = event.wait_for_event(100);
    }
    client.stop_stream().map_err(|err| err.to_string())?;
    Ok(())
}
