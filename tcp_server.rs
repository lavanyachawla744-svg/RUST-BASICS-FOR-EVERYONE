use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

fn handle_client(mut stream: TcpStream) {
    let peer = stream.peer_addr().map(|a| a.to_string()).unwrap_or_else(|_| "unknown".to_string());
    println!("client connected: {}", peer);

    let reader_stream = match stream.try_clone() {
        Ok(s) => s,
        Err(e) => {
            println!("clone error: {}", e);
            return;
        }
    };
    let reader = BufReader::new(reader_stream);

    for line in reader.lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => break,
        };
        let msg = line.trim();
        println!("[{}] {}", peer, msg);

        if msg.eq_ignore_ascii_case("quit") {
            let _ = stream.write_all(b"bye\n");
            break;
        }

        let reply = format!("echo: {}\n", msg.to_uppercase());
        if stream.write_all(reply.as_bytes()).is_err() {
            break;
        }
    }

    println!("client disconnected: {}", peer);
}

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:7878")?;
    println!("TCP server listening on 127.0.0.1:7878");

    for stream in listener.incoming() {
        match stream {
            Ok(s) => {
                thread::spawn(move || handle_client(s));
            }
            Err(e) => println!("connection failed: {}", e),
        }
    }
    Ok(())
}
