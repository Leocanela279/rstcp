use std::net::TcpListener;

fn main() {
    let result = TcpListener::bind("127.0.0.1:8000");

    match result {
        Ok(listener) => {
            println!("server running");
        }
        Err(error) => {
            println!("error: {}", error)
        }
    }
}
