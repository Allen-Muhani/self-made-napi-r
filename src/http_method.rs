use std::io::{Error, ErrorKind};

use napi_derive::napi;

#[napi]
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum HttpMethod {
  GET,
  POST,
  PUT,
  DELETE,
  PATCH,
  HEAD,
  OPTIONS,
}

impl HttpMethod {
  pub fn parse(method: &str) -> Result<HttpMethod, Error> {
    match method.to_uppercase().as_str() {
      "GET" => Ok(HttpMethod::GET),
      "POST" => Ok(HttpMethod::POST),
      "PUT" => Ok(HttpMethod::PUT),
      "DELETE" => Ok(HttpMethod::DELETE),
      "PATCH" => Ok(HttpMethod::PATCH),
      "HEAD" => Ok(HttpMethod::HEAD),
      "OPTIONS" => Ok(HttpMethod::OPTIONS),
      _ => Err(Error::new(ErrorKind::InvalidInput, "Invalid HTTP method")),
    }
  }
}
