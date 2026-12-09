use std::{process::Command, sync::{Arc, Mutex}, time::Duration};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use enigo::{Enigo, Keyboard, Key, Settings};
use tauri::State;

struct Recording {
    stream: cpal::Stream,
    samples: Arc<Mutex<Vec<f32>>>,
    sample_rate: u32,
}
struct AppState(Mutex<Option<Recording>>);

#[tauri::command]
fn start_recording(state: State<'_, AppState>) -> Result<(), String> {
    let mut guard = state.0.lock().map_err(|e| e.to_string())?;
    if guard.is_some() { return Err("Already recording".into()); }
    let device = cpal::default_host().default_input_device().ok_or("No microphone available")?;
    let config = device.default_input_config().map_err(|e| e.to_string())?;
    let rate = config.sample_rate().0;
    let channels = config.channels() as usize;
    let samples = Arc::new(Mutex::new(Vec::new()));
    let captured = samples.clone();
    let err = |e| eprintln!("Microphone error: {e}");
    let stream = match config.sample_format() {
        cpal::SampleFormat::F32 => device.build_input_stream(&config.into(), move |data: &[f32], _| {
            if let Ok(mut out) = captured.lock() { out.extend(data.chunks(channels).map(|s| s.iter().sum::<f32>() / channels as f32)); }
        }, err, None),
        _ => return Err("This prototype requires an f32 microphone input format. Select a compatible input device.".into()),
    }.map_err(|e| e.to_string())?;
    stream.play().map_err(|e| e.to_string())?;
    *guard = Some(Recording { stream, samples, sample_rate: rate });
    Ok(())
}

#[tauri::command]
fn stop_and_insert(state: State<'_, AppState>) -> Result<String, String> {
    let recording = state.0.lock().map_err(|e| e.to_string())?.take().ok_or("Not recording")?;
    drop(recording.stream);
    let samples = recording.samples.lock().map_err(|e| e.to_string())?;
    if samples.is_empty() { return Ok(String::new()); }
    let temp = tempfile::tempdir().map_err(|e| e.to_string())?;
    let wav = temp.path().join("speech.wav");
    let spec = hound::WavSpec { channels: 1, sample_rate: recording.sample_rate, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
    let mut writer = hound::WavWriter::create(&wav, spec).map_err(|e| e.to_string())?;
    for sample in samples.iter() { writer.write_sample((sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16).map_err(|e| e.to_string())?; }
    writer.finalize().map_err(|e| e.to_string())?;
    // Requires whisper-cli installed and VOICETYPE_MODEL pointing to a downloaded ggml model.
    let model = std::env::var("VOICETYPE_MODEL").map_err(|_| "Set VOICETYPE_MODEL to a local whisper.cpp ggml model path".to_string())?;
    let output_base = temp.path().join("transcript");
    let result = Command::new("whisper-cli")
        .args(["-m", &model, "-f", &wav.to_string_lossy(), "-otxt", "-of", &output_base.to_string_lossy(), "-nt"])
        .output().map_err(|e| format!("whisper-cli unavailable: {e}"))?;
    if !result.status.success() { return Err(String::from_utf8_lossy(&result.stderr).to_string()); }
    let text = std::fs::read_to_string(output_base.with_extension("txt")).map_err(|e| e.to_string())?.trim().to_string();
    if text.is_empty() { return Ok(text); }
    // Clipboard paste targets the previously focused input if the floating window did not take focus.
    let mut clipboard = arboard::Clipboard::new().map_err(|e| e.to_string())?;
    let previous = clipboard.get_text().ok();
    clipboard.set_text(text.clone()).map_err(|e| e.to_string())?;
    std::thread::sleep(Duration::from_millis(150));
    let mut enigo = Enigo::new(&Settings::default()).map_err(|e| e.to_string())?;
    #[cfg(target_os = "macos")]
    let modifier = Key::Meta;
    #[cfg(not(target_os = "macos"))]
    let modifier = Key::Control;
    enigo.key(modifier, enigo::Direction::Press).map_err(|e| e.to_string())?;
    let paste = enigo.key(Key::Unicode('v'), enigo::Direction::Click).map_err(|e| e.to_string());
    enigo.key(modifier, enigo::Direction::Release).map_err(|e| e.to_string())?;
    paste?;
    // Leave text on clipboard; restoring immediately can race asynchronous paste operations.
    let _ = previous;
    Ok(text)
}

pub fn run() {
    tauri::Builder::default()
        .manage(AppState(Mutex::new(None)))
        .invoke_handler(tauri::generate_handler![start_recording, stop_and_insert])
        .run(tauri::generate_context!())
        .expect("failed to run VoiceType");
}
