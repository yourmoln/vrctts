use std::collections::HashMap;

mod tts;
mod audio;
mod osc;

#[tauri::command]
async fn fetch_voices() -> Result<Vec<tts::Voice>, String> {
    tts::list_voices().await.map_err(|e| e.to_string())
}

#[tauri::command]
fn fetch_audio_devices() -> HashMap<usize, String> {
    audio::get_audio_devices()
}

#[tauri::command]
fn get_default_device() -> Option<usize> {
    audio::get_default_device_index()
}

#[tauri::command]
async fn generate_and_play(
    text: String,
    voice: String,
    rate: i32,
    pitch: i32,
    volume: i32,
    speaker1: Option<usize>,
    speaker2: Option<usize>,
    send_osc: bool,
) -> Result<(), String> {
    let rate_str = format!("{:+}%", rate);
    let pitch_str = format!("{:+}Hz", pitch);
    let vol_str = format!("{:+}%", volume);
    
    let audio_data = tts::synthesize(&text, &voice, &rate_str, &pitch_str, &vol_str)
        .await
        .map_err(|e| e.to_string())?;
        
    if send_osc {
        osc::send_chatbox(&text);
    }
    
    tauri::async_runtime::spawn_blocking(move || {
        audio::play_audio(audio_data, speaker1, speaker2);
    });
    
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_log::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            fetch_voices, fetch_audio_devices, get_default_device, generate_and_play
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
    }
