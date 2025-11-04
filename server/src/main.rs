use protocol::{parse, Command};
use std::{
    collections::VecDeque,
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    sync::{Arc, Mutex},
    thread,
};

type Queue = Arc<Mutex<VecDeque<String>>>;

/// One client handler – runs in its own thread.
fn handle_client(mut stream: TcpStream, queue: Queue) -> Result<(), Box<dyn std::error::Error>> {
    let mut reader = BufReader::new(&mut stream);

    loop {
        let mut line = String::new();
        // Read until '\n' (or EOF)
        let n = reader.read_line(&mut line)?;
        if n == 0 {
            // client closed connection
            break;
        }

        // Remove trailing CRLF if present (netcat sometimes adds \r)
        let line = line.trim_end_matches('\r').trim_end_matches('\n');

        match parse(line) {
            Ok(Command::Publish(payload)) => {
                queue.lock().unwrap().push_back(payload);
                writeln!(stream, "OK")?;
            }
            Ok(Command::Retrieve) => {
                let msg = queue.lock().unwrap().pop_front();
                match msg {
                    Some(m) => writeln!(stream, "{}", m)?,
                    None => writeln!(stream, "EMPTY")?,
                }
            }
            Err(e) => {
                writeln!(stream, "ERR {}", e)?;
            }
        }
        stream.flush()?;
    }
    Ok(())
}

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:7878")?;
    println!("Server listening on 127.0.0.1:7878");

    let queue: Queue = Arc::new(Mutex::new(VecDeque::new()));

    for stream in listener.incoming() {
        let stream = stream?;
        let q = Arc::clone(&queue);
        thread::spawn(move || {
            if let Err(e) = handle_client(stream, q) {
                eprintln!("client error: {e}");
            }
        });
    }
    Ok(())
}