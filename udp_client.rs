use std::io::{self, BufRead};
use std::net::UdpSocket;

fn main() -> io::Result<()> {
    let socket = UdpSocket::bind("127.0.0.1:0")?;
    socket.connect("127.0.0.1:7879")?;
    println!("UDP client ready, type messages (quit to exit)");

    let stdin = io::stdin();
    let mut buf = [0u8; 1024];
    for line in stdin.lock().lines() {
        let line = line?;
        if line.trim().eq_ignore_ascii_case("quit") {
            break;
        }
        socket.send(line.as_bytes())?;
        let len = socket.recv(&mut buf)?;
        println!("{}", String::from_utf8_lossy(&buf[..len]));
    }
    Ok(())
}
