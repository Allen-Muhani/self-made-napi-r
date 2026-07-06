use std::{
  collections::HashMap,
  io::{BufRead, BufReader, Read, Result},
  net::TcpStream,
};

use napi_derive::napi;

use crate::{http_method::HttpMethod, http_response::HttpHeader};

#[napi]
pub struct HttpRequest {
  method: HttpMethod,
  url: String,
  headers: Vec<HttpHeader>,
  path_params: HashMap<String, String>,
  query_params: HashMap<String, String>,
  body: String,
}

#[napi]
impl HttpRequest {
  #[napi(constructor)]
  pub fn new(
    method: HttpMethod,
    url: String,
    headers: Vec<HttpHeader>,
    path_params: HashMap<String, String>,
    query_params: HashMap<String, String>,
    body: String,
  ) -> Self {
    Self {
      method,
      url,
      headers,
      path_params,
      query_params,
      body,
    }
  }

  #[napi(getter)]
  pub fn method(&self) -> HttpMethod {
    self.method.clone()
  }

  #[napi(getter)]
  pub fn url(&self) -> String {
    self.url.clone()
  }

  #[napi(getter)]
  pub fn headers(&self) -> Vec<HttpHeader> {
    self.headers.clone()
  }

  #[napi(getter)]
  pub fn path_params(&self) -> HashMap<String, String> {
    self.path_params.clone()
  }

  #[napi(getter)]
  pub fn query_params(&self) -> HashMap<String, String> {
    self.query_params.clone()
  }

  #[napi(getter)]
  pub fn body(&self) -> String {
    self.body.clone()
  }

  #[napi(setter)]
  pub fn set_body(&mut self, body: String) {
    self.body = body;
  }

  #[napi(setter)]
  pub fn set_headers(&mut self, headers: Vec<HttpHeader>) {
    self.headers = headers;
  }

  #[napi(setter)]
  pub fn set_path_params(&mut self, path_params: HashMap<String, String>) {
    self.path_params = path_params;
  }

  #[napi(setter)]
  pub fn set_query_params(&mut self, query_params: HashMap<String, String>) {
    self.query_params = query_params;
  }
}

impl HttpRequest {
  pub fn from_stream(stream: &TcpStream) -> Result<Option<HttpRequest>> {
    let mut reader = BufReader::new(stream);

    let mut lines = reader.by_ref().lines();

    let request_line = match lines.next() {
      Some(Ok(line)) => line,
      None => return Ok(None),
      Some(Err(e)) => return Err(e),
    };

    if request_line.is_empty() {
      return Ok(None);
    }

    let mut parts = request_line.split_whitespace();

    let method = match HttpMethod::parse(parts.next().unwrap_or("")) {
      Ok(m) => m,
      Err(e) => return Err(e),
    };

    let url = parts.next().unwrap_or("").to_string();

    let (path, query_params) = if let Some(pos) = url.find('?') {
      let path = &url[..pos];
      let query_string = &url[pos + 1..];
      let query_params = parse_query_params(query_string);
      (path.to_string(), query_params)
    } else {
      (url.clone(), HashMap::new())
    };

    let (headers, content_length) = match parse_headers(&mut lines) {
      Ok((h, cl)) => (h, cl),
      Err(e) => return Err(e),
    };

    let body = match read_body(&mut reader, content_length) {
      Ok(b) => b,
      Err(e) => return Err(e),
    };

    Ok(Some(HttpRequest {
      method,
      url: path,
      headers,
      path_params: HashMap::new(),
      query_params,
      body,
    }))
  }
}

fn read_body(reader: &mut BufReader<&TcpStream>, content_length: usize) -> Result<String> {
  if content_length > 0 {
    let mut body_buffer = vec![0; content_length];
    match reader.read_exact(&mut body_buffer) {
      Ok(()) => Ok(String::from_utf8_lossy(&body_buffer).to_string()),
      Err(e) => Err(e),
    }
  } else {
    Ok(String::new())
  }
}

fn parse_headers<T: BufRead>(lines: &mut std::io::Lines<T>) -> Result<(Vec<HttpHeader>, usize)> {
  let mut headers = Vec::new();
  let mut content_length = 0;

  for line in lines {
    let line = match line {
      Ok(l) => l,
      Err(e) => {
        println!("Error reading header line: {}", e);
        return Err(e);
      }
    };
    if line.is_empty() {
      break;
    }

    if let Some((name, value)) = line.split_once(':') {
      let header = HttpHeader {
        name: name.trim().to_string(),
        value: value.trim().to_string(),
      };
      if header.name.eq_ignore_ascii_case("Content-Length") {
        content_length = header.value.trim().parse().unwrap_or(0);
      }
      headers.push(header);
    }
  }

  Ok((headers, content_length))
}

fn parse_query_params(query_string: &str) -> HashMap<String, String> {
  let mut query_params = HashMap::new();
  for pair in query_string.split('&') {
    let mut parts = pair.splitn(2, '=');
    if let (Some(key), Some(value)) = (parts.next(), parts.next()) {
      query_params.insert(key.to_string(), value.to_string());
    }
  }
  query_params
}
