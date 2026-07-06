use std::{
  collections::HashMap,
  io::{Error, ErrorKind, Result},
  sync::mpsc::{channel, Receiver, Sender},
};

use napi::{
  bindgen_prelude::FnArgs,
  threadsafe_function::{ThreadsafeFunction, ThreadsafeFunctionCallMode},
};
use napi_derive::napi;

use crate::{http_method::HttpMethod, http_request::HttpRequest, http_response::HttpResponse};

#[napi]
pub struct Route {
  pub method: HttpMethod,
  pub pattern: String,
  handler: RouteHandler,
}

#[napi]
pub type RouteHandler = ThreadsafeFunction<
  FnArgs<(HttpRequest, HttpResponse)>,
  HttpResponse,
  FnArgs<(HttpRequest, HttpResponse)>,
  napi::Status,
  false,
>;

#[napi]
impl Route {
  #[napi(constructor)]
  pub fn new(method: HttpMethod, pattern: String, handler: RouteHandler) -> Self {
    Route {
      method,
      pattern,
      handler,
    }
  }

  pub fn excecute_handler(
    &self,
    request: HttpRequest,
    response: HttpResponse,
  ) -> napi::Result<HttpResponse> {
    let (tx, rx): (
      Sender<napi::Result<HttpResponse>>,
      Receiver<napi::Result<HttpResponse>>,
    ) = channel();

    self.handler.call_with_return_value(
      FnArgs::from((request, response)),
      ThreadsafeFunctionCallMode::NonBlocking,
      move |result, _env| {
        let _ = tx.send(result);
        Ok(())
      },
    );

    rx.recv().unwrap_or_else(|_| {
      Err(napi::Error::from_reason(
        "halder channel closed before responding",
      ))
    })
  }

  pub fn match_path(&self, path: &str) -> Option<HashMap<String, String>> {
    let pattern_segments: Vec<&str> = self.pattern.split('/').filter(|s| !s.is_empty()).collect();
    let path_segments: Vec<&str> = path.split("/").filter(|s| !s.is_empty()).collect();

    if pattern_segments.len() != path_segments.len() {
      return None;
    }

    let mut params = HashMap::new();

    for (pattern, path) in pattern_segments.iter().zip(path_segments.iter()) {
      if pattern == path {
        continue;
      }

      match pattern.strip_prefix(':') {
        Some(name) => {
          params.insert(name.to_string(), path.to_string());
        }
        None => return None,
      }
    }

    return Some(params);
  }
}

pub fn find_route<'a>(
  routes: &'a [Route],
  method: &HttpMethod,
  path: &str,
) -> Result<(&'a Route, HashMap<String, String>)> {
  for route in routes {
    if route.method == *method {
      let prarams = match route.match_path(path) {
        Some(p) => p,
        None => {
          continue;
        }
      };

      return Ok((route, prarams));
    }
  }

  println!("=========>>========>");
  return Err(Error::new(
    ErrorKind::InvalidInput,
    "Path did not match any route!".to_string(),
  ));
}
