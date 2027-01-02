use crate::parser::{Request, Response};

pub type Handler = fn(&Request) -> Response;
pub type Middleware = Box<dyn Fn(&Request)>;

pub fn home(_request: &Request) -> Response {
    Response {
        status: 200,
        headers: vec![],
        body: b"hello".to_vec(),
    }
}

pub fn echo(request: &Request) -> Response {
    Response {
        status: 200,
        headers: vec![],
        body: request.body.to_vec(),
    }
}

pub struct Route {
    method: String,
    path: String,
    handler: Handler,
}

pub struct Router {
    routes: Vec<Route>,
    middleware: Vec<Middleware>,
}

impl Router {
    pub fn new() -> Self {
        Router {
            routes: vec![],
            middleware: vec![],
        }
    }

    pub fn add_route(&mut self, method: &str, path: &str, handler: Handler) {
        let route = Route {
            method: method.to_string(),
            path: path.to_string(),
            handler,
        };
        self.routes.push(route);
    }

    pub fn add_middleware(&mut self, middleware: Middleware) {
        self.middleware.push(middleware)
    }

    pub fn handle(&self, request: &Request) -> Response {
        let mut path_found = false;

        for item in &self.middleware {
            item(request);
        }

        for route in &self.routes {
            if route.path == request.path {
                if route.method == request.method {
                    return (route.handler)(request);
                }
                path_found = true;
            };
        }

        let status = if path_found { 405 } else { 404 };
        Response {
            status,
            headers: vec![],
            body: vec![],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn router() -> Router {
        let mut router = Router::new();
        router.add_route("GET", "/", home);
        router.add_route("POST", "/echo", echo);
        router
    }

    fn request(method: &str, path: &str) -> Request {
        Request {
            method: method.to_string(),
            path: path.to_string(),
            version: "HTTP/1.1".to_string(),
            headers: vec![],
            body: vec![],
        }
    }

    #[test]
    fn wrong_method_gives_405() {
        assert_eq!(router().handle(&request("PUT", "/")).status, 405);
    }

    #[test]
    fn unknown_path_gives_404() {
        assert_eq!(router().handle(&request("PUT", "/random")).status, 404);
    }
}
