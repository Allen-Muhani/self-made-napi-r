#![deny(clippy::all)]

use napi::{self, Result};
use std::{
  mem::take,
  net::{TcpListener, TcpStream},
  sync::Arc,
  thread,
};

use napi_derive::napi;

use crate::{
  http_method::HttpMethod::{GET, POST, PUT},
  http_request::HttpRequest,
  http_response::HttpResponse,
  http_route::{find_route, Route, RouteHandler},
};

mod http_method;
mod http_request;
mod http_response;
mod http_route;

#[napi]
struct Application {
  routes: Vec<Route>,
}

#[napi]
impl Application {
  #[napi(constructor)]
  pub fn new() -> Self {
    Application { routes: Vec::new() }
  }

  #[napi]
  pub fn get(&mut self, pattern: String, handler: RouteHandler) -> &Self {
    self.routes.push(Route::new(GET, pattern, handler));
    self
  }

  #[napi]
  pub fn post(&mut self, pattern: String, handler: RouteHandler) -> &Self {
    self.routes.push(Route::new(POST, pattern, handler));
    self
  }

  #[napi]
  pub fn put(&mut self, pattern: String, handler: RouteHandler) -> &Self {
    self.routes.push(Route::new(PUT, pattern, handler));
    self
  }

  #[napi]
  pub fn start(&mut self, port: u16) -> Result<()> {
    let routes = Arc::new(take(&mut self.routes));

    let address = format!("127.0.0.1:{}", port);

    thread::spawn(move || {
      let listener = match TcpListener::bind(&address) {
        Ok(listener) => listener,
        Err(error) => {
          eprintln!("Failed to bind to listener on {}: {}", &address, error);
          return;
        }
      };

      println!("Application started on: {}", &address);

      for incoming in listener.incoming() {
        let stream = match incoming {
          Ok(stream) => stream,
          Err(error) => {
            eprintln!("Failed to accept connection: {}", error);
            continue;
          }
        };

        let routes = Arc::clone(&routes);
        thread::spawn(move || handle_connection(stream, &routes));
      }
    });

    Ok(())
  }
}

fn handle_connection(stream: TcpStream, routes: &[Route]) {
  let request = match HttpRequest::from_stream(&stream) {
    Ok(Some(req)) => req,
    Ok(None) => {
      let mut response = HttpResponse {
        status_code: 400,
        body: String::new(),
        headers: Vec::new(),
      };
      response.send("Empty request");
      return write_response(&response, &stream);
    }
    Err(e) => {
      eprintln!("Failed to read request from connection: {e}");
      let mut response = HttpResponse {
        status_code: 400,
        body: String::new(),
        headers: Vec::new(),
      };

      response.send(format!(
        "Bad request the server could not read your request! : {e}"
      ));
      return write_response(&response, &stream);
    }
  };

  write_response(&dispatch(routes, request), &stream);
}

pub fn dispatch(routes: &[Route], mut request: HttpRequest) -> HttpResponse {
  match find_route(routes, &request.method(), &request.url()) {
    Ok((route, params)) => {
      request.set_path_params(params);
      match route.excecute_handler(request, HttpResponse::default()) {
        Ok(handled_rsp) => handled_rsp,
        Err(e) => {
          let mut resp = HttpResponse::default();
          resp.status_code = 500;
          resp.body = format!("Handler error: {e}");
          resp
        }
      }
    }
    Err(e) => {
      let mut resp = HttpResponse::default();
      resp.status_code = 404;
      resp.body = format!("Error: {e}");
      resp
    }
  }
}

fn write_response(response: &HttpResponse, stream: &TcpStream) {
  if let Err(e) = response.write_to_stream(stream) {
    eprintln!("Failed to write to reponse to connection: {e}");
  }
}
