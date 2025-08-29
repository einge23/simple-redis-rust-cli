use std::{io::{self, Read, Write}, net::TcpStream};

fn main() {
    let mut stream = match TcpStream::connect("127.0.0.1:6379") {
        Ok(s) => {
            println!("Connected to the server!");
            s
        }
        Err(e) => {
            eprintln!("Couldn't connect to server: {}", e);
            return;
        }
    };

    loop {
        print_new_command();

        let mut user_input = String::new();

        io::stdin()
            .read_line(&mut user_input)
            .expect("Failed to read line");

        let trimmed = user_input.trim();
        if trimmed.is_empty() {
            continue;
        }

        if trimmed.eq_ignore_ascii_case("exit") {
            break;
        }

        let encoded_input = encode_message_to_resp(&user_input.trim());

        if let Err(e) = stream.write_all(encoded_input.as_bytes()) {
            eprintln!("Failed to write to stream: {}", e);
            break;
        }

        let mut resp_buf = [0u8; 4096];
        match stream.read(&mut resp_buf) {
            Ok(0) => {
                eprintln!("Server closed connection");
                break;
            }
            Ok(n) => {
                print!("{}", String::from_utf8_lossy(&resp_buf[..n]));
            }
            Err(e) => {
                eprintln!("Failed to read from stream: {}", e);
                break;
            }
        }
    }
}

fn print_new_command() {
    print!("rusdis> ");
    io::stdout().flush().expect("msg")
}

fn encode_message_to_resp(message: &str) -> String {
    let parts: Vec<&str> = message.split_whitespace().collect();
    if parts.is_empty() {
        return String::new();
    }
    let mut encoded = String::new();
    encoded.push_str(&format!("*{}\r\n", parts.len()));
    for p in parts {
        encoded.push_str(&format!("${}\r\n{}\r\n", p.len(), p));
    }
    encoded
}