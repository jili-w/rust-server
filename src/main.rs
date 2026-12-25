use std::net::{TcpListener, TcpStream};
use std::io::{Write,Read};


struct Request{
    method: String,
    path: String,
    body: String
}

fn read_request(stream: &mut TcpStream) -> Request{
    let mut buffer = [0; 1024];
    let mut received = Vec::new();
    let head_end = loop {
        let size = stream.read(&mut buffer).unwrap_or(0);
        if size == 0 {
            break received.len();
        }
        received.extend_from_slice(&buffer[..size]);
        if let Some(index) = received.windows(4).position(|part| part == b"\r\n\r\n"){
            break index + 4;
        }
    };
    
    let text = String::from_utf8_lossy(&received[..head_end]).to_string();
    let csize = content_length(&text);
    while received.len() < csize + head_end {
        let size = stream.read(&mut buffer).unwrap_or(0);
        if size == 0 {
            break;
        }
        received.extend_from_slice(&buffer[..size]);
    }
    let body = String::from_utf8_lossy(&received[head_end..]).to_string();
    let mut words = text.split(' ');
    let method = words.next().unwrap_or("").to_string();
    let path = words.next().unwrap_or("/").to_string();
    Request {method, path, body}
}


fn answer_for(request: &Request, list:&mut Vec<String>) -> String {
    let (status, body) = match (request.method.as_str(),request.path.as_str()){
            ("GET","/") => ("200 OK", "Welcome to my Server".to_string()),
            ("GET","/about") => ("200 OK", "Waz good this the about page!".to_string()),
            ("POST", "/letters") => 
            if request.body.trim() == ""{ 
               ("400 Bad Request", "This is a bad request".to_string())
            }
            else {
                list.push(request.body.clone());
                ("201 Created", "Letters Kept".to_string())
            },
            ("GET", "/letters") => {
                let temp = list.join(", ");
                ("200 OK", temp)
            },
            _ => ("404 Not Found", "You got the wrong link bro".to_string()),
    };
    format!("HTTP/1.1 {}\r\nContent-Length: {}\r\n\r\n{}", status, body.len(),body)
}

fn content_length(header: &str) -> usize {
    for line in header.lines(){
        if let Some((head, content)) = line.split_once(':') {
            if head.eq_ignore_ascii_case("content-length"){
                return content.trim().parse().unwrap_or(0);
            }
        }
    }
    return 0
}

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").expect("Port 7878 is already in use");
    println!("Listening on http://127.0.0.1:7878");

    let mut list = Vec::new();
    for connection in listener.incoming() {
        let mut stream = connection.expect("The connection failed");
        println!("Somebody knocked: {:?}", stream.peer_addr());


        let request = read_request(&mut stream);
        let answer = answer_for(&request, &mut list);
        stream.write_all(answer.as_bytes()).ok();




        // Your work goes here. Dagny tells you what to write.
    }
}
