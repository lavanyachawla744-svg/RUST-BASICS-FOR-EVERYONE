use std::net::UdpSocket;

fn main() -> std::io::Result<()> {
    let socket = UdpSocket::bind("127.0.0.1:7879")?;
    println!("UDP server listening on 127.0.0.1:7879");

    let mut buf = [0u8; 1024];
    loop {
        let (len, src) = socket.recv_from(&mut buf)?;
        let msg = String::from_utf8_lossy(&buf[..len]).trim().to_string();
        println!("[{}] {}", src, msg);

        let reply = format!("echo: {}", msg.to_uppercase());
        socket.send_to(reply.as_bytes(), src)?;
    }
}
