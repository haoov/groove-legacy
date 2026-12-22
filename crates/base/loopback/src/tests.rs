use hyper::body::Incoming;
use hyper::{Request, Response, StatusCode};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::{BODY_MAX, Bound, body, reply, serve};

/// A server whose route answers 200 with the session, or 413 when the body runs too long.
fn served() -> (tokio::runtime::Runtime, Bound) {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let route = |request: Request<Incoming>, session: String| async move {
        match body(request).await {
            Some(_) => Response::new(session),
            None => reply(StatusCode::PAYLOAD_TOO_LARGE),
        }
    };
    let bound = runtime.block_on(serve(route)).unwrap();
    (runtime, bound)
}

/// The status line and the body of one POST carrying `token`, if any.
fn posted(runtime: &tokio::runtime::Runtime, port: u16, token: Option<&str>, len: usize) -> String {
    runtime.block_on(async move {
        let mut stream = tokio::net::TcpStream::connect(("127.0.0.1", port))
            .await
            .unwrap();
        let auth = token.map_or(String::new(), |one| {
            format!("Authorization: Bearer {one}\r\n")
        });
        let head = format!(
            "POST / HTTP/1.1\r\nHost: x\r\n{auth}Content-Length: {len}\r\nConnection: close\r\n\r\n"
        );
        stream.write_all(head.as_bytes()).await.unwrap();
        let _ = stream.write_all(&vec![b'x'; len]).await;
        let mut out = String::new();
        let _ = stream.read_to_string(&mut out).await;
        out
    })
}

#[test]
fn a_request_without_its_session_s_token_is_refused() {
    let (runtime, bound) = served();
    let mine = bound.keys.of("a");
    assert!(posted(&runtime, bound.port, None, 0).contains("401"));
    assert!(posted(&runtime, bound.port, Some("wrong"), 0).contains("401"));
    let ok = posted(&runtime, bound.port, Some(&mine), 0);
    assert!(ok.contains("200") && ok.ends_with('a'), "{ok}");
}

#[test]
fn each_session_s_token_names_it_alone_and_a_forgotten_one_is_refused() {
    let (runtime, bound) = served();
    let (a, b) = (bound.keys.of("a"), bound.keys.of("b"));
    assert_ne!(a, b);
    assert_eq!(bound.keys.of("a"), a, "made once");
    assert!(posted(&runtime, bound.port, Some(&b), 0).ends_with('b'));
    bound.keys.forget("b");
    assert!(posted(&runtime, bound.port, Some(&b), 0).contains("401"));
    assert!(
        !format!("{:?}", bound.keys).contains(&a),
        "no token printed"
    );
}

#[test]
fn a_body_over_the_limit_is_not_read() {
    let (runtime, bound) = served();
    let mine = bound.keys.of("a");
    let over = posted(&runtime, bound.port, Some(&mine), BODY_MAX + 1);
    assert!(over.contains("413"), "{over}");
}
