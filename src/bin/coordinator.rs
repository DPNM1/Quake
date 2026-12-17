use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
fn main() {
    let mut stream = TcpStream::connect("192.168.43.148:8080").unwrap();
    println!("Connected to Dell!");
    stream.write_all(b"ADD 10 20\n").unwrap();
    let mut reader = BufReader::new(&mut stream);
    let mut message = String::new();
    reader.read_line(&mut message).unwrap();
    println!("Message : {}", message.trim());
}
