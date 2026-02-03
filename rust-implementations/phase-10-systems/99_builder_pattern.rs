/// Builder Pattern - Fluent API design
#[derive(Debug, Default)]
struct Request {
    url: String,
    method: String,
    headers: Vec<(String, String)>,
    body: Option<String>,
}

struct RequestBuilder {
    request: Request,
}

impl RequestBuilder {
    fn new() -> Self {
        RequestBuilder {
            request: Request::default(),
        }
    }

    fn url(mut self, url: &str) -> Self {
        self.request.url = url.to_string();
        self
    }

    fn method(mut self, method: &str) -> Self {
        self.request.method = method.to_string();
        self
    }

    fn header(mut self, key: &str, val: &str) -> Self {
        self.request
            .headers
            .push((key.to_string(), val.to_string()));
        self
    }

    fn body(mut self, body: &str) -> Self {
        self.request.body = Some(body.to_string());
        self
    }

    fn build(self) -> Request {
        self.request
    }
}

fn main() {
    let request = RequestBuilder::new()
        .url("https://api.example.com")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(r#"{"key": "value"}"#)
        .build();

    println!("{:?}", request);
}
