use std::collections::HashMap;
use cpal::traits::{DeviceTrait, HostTrait};
use rodio::{Decoder, OutputStream, Sink};
use std::io::Cursor;
use std::thread;

pub fn get_audio_devices() -> HashMap<usize, String> {
    let host = cpal::default_host();
    let mut devices = HashMap::new();
    if let Ok(output_devices) = host.output_devices() {
        for (i, device) in output_devices.enumerate() {
            if let Ok(name) = device.name() {
                devices.insert(i, name);
            }
        }
    }
    devices
}

pub fn get_default_device_index() -> Option<usize> {
    let host = cpal::default_host();
    if let Some(default_device) = host.default_output_device() {
        if let Ok(default_name) = default_device.name() {
            if let Ok(output_devices) = host.output_devices() {
                for (i, device) in output_devices.enumerate() {
                    if let Ok(name) = device.name() {
                        if name == default_name {
                            return Some(i);
                        }
                    }
                }
            }
        }
    }
    None
}

pub fn play_audio(mp3_data: Vec<u8>, device1_idx: Option<usize>, device2_idx: Option<usize>) {
    let host = cpal::default_host();
    let devices: Vec<_> = match host.output_devices() {
        Ok(d) => d.collect(),
        Err(_) => return,
    };
    
    let mut handles = vec![];
    
    if let Some(idx) = device1_idx {
        if let Some(device) = devices.get(idx) {
            let data = mp3_data.clone();
            let dev = device.clone();
            handles.push(thread::spawn(move || {
                if let Ok((_stream, handle)) = OutputStream::try_from_device(&dev) {
                    if let Ok(sink) = Sink::try_new(&handle) {
                        if let Ok(decoder) = Decoder::new_mp3(Cursor::new(data)) {
                            sink.append(decoder);
                            sink.sleep_until_end();
                        }
                    }
                }
            }));
        }
    }
    
    if let Some(idx) = device2_idx {
        if let Some(device) = devices.get(idx) {
            let data = mp3_data.clone();
            let dev = device.clone();
            handles.push(thread::spawn(move || {
                if let Ok((_stream, handle)) = OutputStream::try_from_device(&dev) {
                    if let Ok(sink) = Sink::try_new(&handle) {
                        if let Ok(decoder) = Decoder::new_mp3(Cursor::new(data)) {
                            sink.append(decoder);
                            sink.sleep_until_end();
                        }
                    }
                }
            }));
        }
    }
    
    for h in handles {
        let _ = h.join();
    }
}
