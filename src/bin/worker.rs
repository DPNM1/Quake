use std::net::TcpListener;
fn main() {
    let listener = TcpListener::bind("0.0.0.0:8080").unwrap();
    println!("Worker listening ");
    let (stream, addr) = listener.accept().unwrap();
    println!("Connected to {}", addr);
}
