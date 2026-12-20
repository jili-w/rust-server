use std::net::{TcpListener, TcpStream};
use std::io::{Write,Read};


fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").expect("Port 7878 is already in use");
    println!("Listening on http://127.0.0.1:7878");

    for connection in listener.incoming() {
        let mut stream = connection.expect("The connection failed");
        println!("Somebody knocked: {:?}", stream.peer_addr());

        let request = read_request(&mut stream);
        let path = request.split(' ').nth(1).unwrap_or("/");
        let answer = answer_for(path);
        

        stream.write_all(answer.as_bytes()).ok();
    }
}

fn read_request(stream: &mut TcpStream) -> String {
    let mut buffer = [0; 1024];
    let mut received = Vec::new(); 
    loop {
        let size = stream.read(&mut buffer).unwrap_or(0);
        if size == 0 {break;}
        received.extend_from_slice(&buffer[..size]);
        if received.windows(4).any(|part| part == b"\r\n\r\n"){break;}

    }
    String::from_utf8_lossy(&received).to_string()
}

fn answer_for(path: &str) -> String{
    let (status,body) = match path {
            "/" =>("200 OK", "Welcome to my server"),
            "/about" =>("200 OK", "This is whats the sites about"),
            _ => ("404 Not Found" , "There is nothing here")
        };

    format!("HTTP/1.1 {}\r\nContent-Length:{}\r\n\r\n{}", status, body.len(), body)
}