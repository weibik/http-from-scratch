use crate::parser::{Request, Response};

pub type Handler = fn(&Request) -> Response;

fn home(_request: &Request) -> Response {
    Response {
        status: 200,
        headers: vec![],
        body: b"hello".to_vec(),
    }
}

fn echo(request: &Request) -> Response {
    Response {
        status: 200,
        headers: vec![],
        body: request.body.to_vec(),
    }
}
