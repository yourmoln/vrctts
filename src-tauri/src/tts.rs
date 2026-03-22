use reqwest::Client;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::Utc;
use futures_util::{StreamExt, SinkExt};
use reqwest_websocket::{RequestBuilderExt, Message};
use std::error::Error;
use sha2::{Sha256, Digest};
use std::sync::atomic::{AtomicI64, Ordering};

const TRUSTED_CLIENT_TOKEN: &str = "6A5AA1D4EAFF4E9FB37E23D68491D6F4";
const MS_BASE_URL: &str = "speech.platform.bing.com/consumer/speech/synthesize/readaloud";
const CHROMIUM_MAJOR_VERSION: &str = "143";
const SEC_MS_GEC_VERSION: &str = "1-143.0.3650.75";
const CHROME_EXTENSION_ORIGIN: &str = "chrome-extension://jdiccldimpdaibmpdkjnbmckianbfold";
const USER_AGENT_STR: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/143.0.0.0 Safari/537.36 Edg/143.0.0.0";

static CLOCK_SKEW_SECONDS: AtomicI64 = AtomicI64::new(0);

fn get_sec_ms_gec() -> String {
    let now_secs = Utc::now().timestamp();
    let skew = CLOCK_SKEW_SECONDS.load(Ordering::Relaxed);
    let corrected_secs = now_secs + skew;
    
    let ticks = (corrected_secs as u64 * 10_000_000) + 116_444_736_000_000_000;
    let ticks_down = (ticks / 3_000_000_000) * 3_000_000_000;
    let string_to_hash = format!("{}6A5AA1D4EAFF4E9FB37E23D68491D6F4", ticks_down);
    
    let mut hasher = Sha256::new();
    hasher.update(string_to_hash.as_bytes());
    let result = hasher.finalize();
    hex::encode(result).to_uppercase()
}

fn generate_muid() -> String {
    uuid::Uuid::new_v4().as_simple().to_string().to_uppercase()
}

fn update_clock_skew(date_str: &str) {
    if let Ok(server_time) = chrono::DateTime::parse_from_rfc2822(date_str) {
        let server_secs = server_time.timestamp();
        let local_secs = Utc::now().timestamp();
        CLOCK_SKEW_SECONDS.store(server_secs - local_secs, Ordering::Relaxed);
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "PascalCase")]
pub struct Voice {
    pub name: String,
    pub short_name: String,
    pub gender: String,
    pub locale: String,
}

pub async fn list_voices() -> Result<Vec<Voice>, Box<dyn Error>> {
    let url = format!("https://{}/voices/list?trustedclienttoken={}", MS_BASE_URL, TRUSTED_CLIENT_TOKEN);
    let client = Client::new();
    
    let mut res = client.get(&url)
        .header("User-Agent", USER_AGENT_STR)
        .header("Accept-Encoding", "gzip, deflate, br, zstd")
        .header("Accept-Language", "en-US,en;q=0.9")
        .header("Authority", "speech.platform.bing.com")
        .header("Sec-CH-UA", format!("\" Not;A Brand\";v=\"99\", \"Microsoft Edge\";v=\"{}\", \"Chromium\";v=\"{}\"", CHROMIUM_MAJOR_VERSION, CHROMIUM_MAJOR_VERSION))
        .header("Sec-CH-UA-Mobile", "?0")
        .header("Accept", "*/*")
        .header("Sec-Fetch-Site", "none")
        .header("Sec-Fetch-Mode", "cors")
        .header("Sec-Fetch-Dest", "empty")
        .header("Cookie", format!("muid={}", generate_muid()))
        .header("Sec-MS-GEC", get_sec_ms_gec())
        .header("Sec-MS-GEC-Version", SEC_MS_GEC_VERSION)
        .send().await?;

    if let Some(date_header) = res.headers().get("Date") {
        if let Ok(date_str) = date_header.to_str() {
            update_clock_skew(date_str);
        }
    }

    if res.status().as_u16() == 403 {
        // Retry once with new clock skew
        res = client.get(&url)
            .header("User-Agent", USER_AGENT_STR)
            .header("Accept-Encoding", "gzip, deflate, br, zstd")
            .header("Accept-Language", "en-US,en;q=0.9")
            .header("Authority", "speech.platform.bing.com")
            .header("Sec-CH-UA", format!("\" Not;A Brand\";v=\"99\", \"Microsoft Edge\";v=\"{}\", \"Chromium\";v=\"{}\"", CHROMIUM_MAJOR_VERSION, CHROMIUM_MAJOR_VERSION))
            .header("Sec-CH-UA-Mobile", "?0")
            .header("Accept", "*/*")
            .header("Sec-Fetch-Site", "none")
            .header("Sec-Fetch-Mode", "cors")
            .header("Sec-Fetch-Dest", "empty")
            .header("Cookie", format!("muid={}", generate_muid()))
            .header("Sec-MS-GEC", get_sec_ms_gec())
            .header("Sec-MS-GEC-Version", SEC_MS_GEC_VERSION)
            .send().await?;
    }

    if !res.status().is_success() {
        return Err(format!("Bad HTTP status on list_voices: {}", res.status()).into());
    }

    let voices = res.json::<Vec<Voice>>().await?;
    Ok(voices)
}

fn build_ws_req(client: &Client, ws_url: &str) -> reqwest::RequestBuilder {
    client.get(ws_url)
        .header("Pragma", "no-cache")
        .header("Cache-Control", "no-cache")
        .header("Origin", CHROME_EXTENSION_ORIGIN)
        .header("User-Agent", USER_AGENT_STR)
        .header("Accept-Encoding", "gzip, deflate, br, zstd")
        .header("Accept-Language", "en-US,en;q=0.9")
        .header("Cookie", format!("muid={}", generate_muid()))
}

pub async fn synthesize(text: &str, voice: &str, rate: &str, pitch: &str, volume: &str) -> Result<Vec<u8>, Box<dyn Error>> {
    let req_id = Uuid::new_v4().as_simple().to_string();
    
    // THE BREAKTHROUGH: Sec-MS-GEC MUST BE IN THE WSS QUERY PARAMS, NOT HEADERS!
    let ws_url = format!(
        "wss://{}/edge/v1?TrustedClientToken={}&ConnectionId={}&Sec-MS-GEC={}&Sec-MS-GEC-Version={}", 
        MS_BASE_URL, TRUSTED_CLIENT_TOKEN, req_id, get_sec_ms_gec(), SEC_MS_GEC_VERSION
    );
    
    let client = Client::new();
    let mut response: reqwest_websocket::UpgradeResponse = build_ws_req(&client, &ws_url).upgrade().send().await?;

    if response.status() == reqwest::StatusCode::FORBIDDEN {
        if let Some(date_header) = response.headers().get("Date") {
            if let Ok(date_str) = date_header.to_str() {
                update_clock_skew(date_str);
            }
        }
        // Retry once with new clock skew
        response = build_ws_req(&client, &ws_url).upgrade().send().await?;
    }

    if !response.status().is_success() && response.status() != reqwest::StatusCode::SWITCHING_PROTOCOLS {
        return Err(format!("Failed to upgrade to WebSocket: {}", response.status()).into());
    }

    let mut ws_stream: reqwest_websocket::WebSocket = response.into_websocket().await?;

    let timestamp = Utc::now().format("%a %b %d %Y %H:%M:%S GMT+0000 (Coordinated Universal Time)").to_string();

    let config_msg = format!(
        "X-Timestamp:{}\r\nContent-Type:application/json; charset=utf-8\r\nPath:speech.config\r\n\r\n{{\"context\":{{\"synthesis\":{{\"audio\":{{\"metadataoptions\":{{\"sentenceBoundaryEnabled\":false,\"wordBoundaryEnabled\":false}},\"outputFormat\":\"audio-24khz-48kbitrate-mono-mp3\"}}}}}}}}",
        timestamp
    );
    ws_stream.send(Message::Text(config_msg)).await?;

    let ssml = format!(
        "<speak version='1.0' xmlns='http://www.w3.org/2001/10/synthesis' xml:lang='en-US'>\
            <voice name='{}'>\
                <prosody rate='{}' pitch='{}' volume='{}'>{}</prosody>\
            </voice>\
         </speak>",
        voice, rate, pitch, volume, text
    );

    let ssml_msg = format!(
        "X-RequestId:{}\r\nContent-Type:application/ssml+xml\r\nX-Timestamp:{}\r\nPath:ssml\r\n\r\n{}",
        req_id, timestamp, ssml
    );
    ws_stream.send(Message::Text(ssml_msg)).await?;

    let mut audio_data = Vec::new();

    while let Some(msg) = ws_stream.next().await {
        let msg = msg?;
        match msg {
            Message::Binary(data) => {
                if data.len() > 2 {
                    let header_len = u16::from_be_bytes([data[0], data[1]]) as usize;
                    if data.len() >= 2 + header_len {
                        let header = String::from_utf8_lossy(&data[2..2 + header_len]);
                        if header.contains("Path:audio") {
                            audio_data.extend_from_slice(&data[2 + header_len..]);
                        }
                    }
                }
            }
            Message::Text(text) => {
                if text.contains("Path:turn.end") {
                    break;
                }
            }
            // `reqwest-websocket` might yield `Close`?
            _ => {}
        }
    }

    // Close the connection explicitly? Not strictly necessary.
    Ok(audio_data)
}
