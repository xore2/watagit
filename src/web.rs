// it was ai assisted lol ,main wasnt and i wrote a lot lol dont think it as slop :sob:
use tiny_http::{Header, Response, Server};
use crate::tree::list_tree;

pub fn run_web(port: u16) {
    let server = Server::http(format!("0.0.0.0:{port}")).expect("failed to bind");
    println!("web on {port}");

    for request in server.incoming_requests() {
        let url = request.url().to_string();

        if let Some(name) = url
            .strip_prefix("/repo/")
            .and_then(|s| s.strip_suffix("/tree"))
        {
            match list_tree(name) {
                Ok(json) => {
                    let header =
                        Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..])
                            .unwrap();
                    let _ = request.respond(Response::from_string(json).with_header(header));
                }
                Err(e) => {
                    let _ = request.respond(
                        Response::from_string(format!("error: {e}")).with_status_code(500),
                    );
                }
            }
        } else {
            let _ = request.respond(Response::from_string("not found").with_status_code(404));
        }
    }
}