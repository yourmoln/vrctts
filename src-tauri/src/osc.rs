use rosc::{OscPacket, OscMessage, OscType};
use rosc::encoder;
use std::net::UdpSocket;

pub fn send_chatbox(text: &str) {
    let addr = "127.0.0.1:9000";
    if let Ok(socket) = UdpSocket::bind("0.0.0.0:0") {
        let msg = OscMessage {
            addr: "/chatbox/input".to_string(),
            args: vec![
                OscType::String(text.to_string()),
                OscType::Bool(true),
            ],
        };
        let packet = OscPacket::Message(msg);
        if let Ok(buf) = encoder::encode(&packet) {
            let _ = socket.send_to(&buf, addr);
        }
    }
}
