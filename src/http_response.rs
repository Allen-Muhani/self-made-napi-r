use napi_derive::napi;
use std::io::{Result, Write};

#[napi(object)]
#[derive(Clone, Debug)]
pub struct HttpHeader {
  pub name: String,
  pub value: String,
}

#[napi(object)]
pub struct HttpResponse {
  pub status_code: u16,
  pub body: String,
  pub headers: Vec<HttpHeader>,
}

impl HttpResponse {
  pub fn default() -> Self {
    HttpResponse {
      status_code: 200,
      body: String::new(),
      headers: Vec::new(),
    }
  }

  pub fn write_to_stream(&self, mut stream: impl Write) -> Result<()> {
    let status_line = format!("HTTP/1.1 {} OK\r\n", self.status_code);
    stream.write_all(status_line.as_bytes())?;

    for header in &self.headers {
      let header_line = format!("{}: {}\r\n", header.name, header.value);
      stream.write_all(header_line.as_bytes())?;
    }

    stream.write_all(b"\r\n")?;
    stream.write_all(self.body.as_bytes())?;
    Ok(())
  }

  pub fn send(&mut self, body: impl Into<String>) {
    self.body = body.into()
  }
}
