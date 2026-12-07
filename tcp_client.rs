use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpStream;

fn main() -> io::Result<()> {
    let mut stream = TcpStream::connect("127.0.0.1:7878")?;
    let mut reader = BufReader::new(stream.try_clone()?);
    println!("connected, type messages (quit to exit)");

    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let line = line?;
        stream.write_all(format!("{}\n", line).as_bytes())?;

        let mut reply = String::new();
        if reader.read_line(&mut reply)? == 0 {
            break;
        }
        print!("{}", reply);

        if line.trim().eq_ignore_ascii_case("quit") {
            break;
        }
    }
    Ok(())
}
