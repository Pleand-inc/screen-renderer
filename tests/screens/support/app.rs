#![cfg(test)]

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct Asked {
    pub number: usize,
    pub times_before: usize,
    pub address: String,
    pub headers: String,
}

fn path_of(address: &str) -> &str {
    address.split('?').next().unwrap()
}

impl Asked {
    pub fn path(&self) -> &str {
        path_of(&self.address)
    }
}

#[derive(Clone, Debug)]
pub struct Answer {
    pub status: u32,
    pub kind: String,
    pub headers: String,
    pub body: Vec<u8>,
    pub late: Duration,
}

impl Answer {
    pub fn page(body: &str) -> Self {
        let style = "body { margin: 0; font: 16px/24px Arial, Helvetica, sans-serif } p, h1, h2, ul { margin: 0 }";
        let body = format!(
            "<!doctype html><html><head><meta charset=utf-8><title>A page</title><style>{style}</style></head><body>{body}</body></html>"
        );
        Self::of("text/html; charset=utf-8", body.into_bytes())
    }

    pub fn of(kind: &str, body: Vec<u8>) -> Self {
        Self {
            status: 200,
            kind: kind.to_string(),
            headers: String::new(),
            body,
            late: Duration::ZERO,
        }
    }

    pub fn text(body: &str) -> Self {
        Self::of("text/plain; charset=utf-8", body.as_bytes().to_vec())
    }

    pub fn with_status(self, status: u32) -> Self {
        Self { status, ..self }
    }

    pub fn after(self, milliseconds: u64) -> Self {
        Self {
            late: Duration::from_millis(milliseconds),
            ..self
        }
    }

    pub fn to_download() -> Self {
        Self {
            headers: "content-disposition: attachment; filename=list.csv\r\n".to_string(),
            ..Self::of("text/csv", b"a,b".to_vec())
        }
    }

    pub fn sent_on_to(address: &str) -> Self {
        Self {
            headers: format!("location: {address}\r\n"),
            ..Self::text("").with_status(307)
        }
    }
}

pub struct App {
    pub origin: String,
    asked: Receiver<String>,
}

struct Counted {
    number: usize,
    times_before: usize,
}

struct Asking {
    path: String,
    told: Sender<Counted>,
}

struct Counter {
    ask: Sender<Asking>,
}

impl Counter {
    fn started() -> Self {
        let (ask, asked) = channel::<Asking>();
        thread::spawn(move || {
            let mut times = HashMap::<String, usize>::new();
            for (number, asking) in asked.iter().enumerate() {
                let times_of_the_path = times.entry(asking.path).or_default();
                let counted = Counted {
                    number,
                    times_before: *times_of_the_path,
                };
                *times_of_the_path += 1;
                asking.told.send(counted).unwrap();
            }
        });
        Self { ask }
    }

    fn counted(&self, path: &str) -> Counted {
        let (told, counted) = channel();
        let path = path.to_string();
        self.ask.send(Asking { path, told }).unwrap();
        counted.recv().unwrap()
    }
}

struct Connection {
    stream: TcpStream,
    counter: Sender<Asking>,
}

impl Connection {
    fn asked(&self) -> Option<Asked> {
        let mut lines = BufReader::new(self.stream.try_clone().ok()?).lines();
        let first = lines.next()?.ok()?;
        let address = first.split(' ').nth(1)?.to_string();
        let headers = lines
            .map_while(Result::ok)
            .take_while(|line| !line.is_empty());
        let headers = headers.collect::<Vec<_>>().join("\n");
        let counter = Counter {
            ask: self.counter.clone(),
        };
        let Counted {
            number,
            times_before,
        } = counter.counted(path_of(&address));
        Some(Asked {
            number,
            times_before,
            address,
            headers,
        })
    }

    fn answer(mut self, answer: Answer) -> Option<()> {
        let Answer {
            status,
            kind,
            headers,
            body,
            late,
        } = answer;
        thread::sleep(late);
        let length = body.len();
        let heading = format!(
            "HTTP/1.1 {status} Any\r\ncontent-type: {kind}\r\ncontent-length: {length}\r\nconnection: close\r\ncache-control: no-store\r\naccess-control-allow-origin: *\r\n{headers}\r\n"
        );
        self.stream.write_all(heading.as_bytes()).ok()?;
        self.stream.write_all(&body).ok()
    }
}

fn serve(
    listener: &TcpListener,
    answer: impl Fn(&Asked) -> Answer + Clone + Send + 'static,
    noted: &Sender<String>,
) {
    let counter = Counter::started();
    for stream in listener.incoming().flatten() {
        let (answer, noted) = (answer.clone(), noted.clone());
        let connection = Connection {
            stream,
            counter: counter.ask.clone(),
        };
        thread::spawn(move || {
            let asked = connection.asked()?;
            noted.send(asked.address.clone()).ok()?;
            connection.answer(answer(&asked))
        });
    }
}

impl App {
    pub fn that_answers(answer: impl Fn(&Asked) -> Answer + Clone + Send + 'static) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        let (sender, asked) = channel();
        thread::spawn(move || serve(&listener, answer, &sender));
        Self { origin, asked }
    }

    pub fn of_pages(pages: &[(&str, &str)]) -> Self {
        let pages = pages
            .iter()
            .map(|(path, body)| (path.to_string(), body.to_string()))
            .collect::<Vec<_>>();
        Self::that_answers(move |asked| {
            let page = pages.iter().find(|(path, _)| path == asked.path());
            page.map_or_else(
                || Answer::page("<p>Not found").with_status(404),
                |(_, body)| Answer::page(body),
            )
        })
    }

    pub fn asked_for(&self) -> Vec<String> {
        self.asked
            .try_iter()
            .filter(|address| address != "/favicon.ico")
            .collect()
    }
}
