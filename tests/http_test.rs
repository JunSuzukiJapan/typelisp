//! `std::http`: a server on a listener of this machine and a client talking
//! to it, in one program. Every case runs interpreted and compiled; one more
//! runs as an executable. Nothing leaves the machine.

mod common;
use common::{both, compile_only, output};

const DEFS: &str = r#"
(use std::http::Request std::http::Response std::http::http-serve-on std::http::http-get std::http::http-post
     std::http::http-request std::net::tcp-listen std::net::tls-listen std::net::tcp-connect std::net::socket-listener std::json::Json)
(defun route ((r Request)) Response
  (cond
    ((equal r::target "/") (Response::new 200 "こんにちは"))
    ((equal r::target "/old") (add-header (Response::new 302 "") "Location" "/new?x=1"))
    ((equal r::target "/rel/a") (add-header (Response::new 307 "") "Location" "b"))
    ((equal r::target "/rel/b") (Response::new 200 (format false "b ~a ~a" r::method (len r::body))))
    ((equal r::target "/new?x=1") (Response::new 200 (format false "new ~a" r::method)))
    ((equal r::target "/loop") (add-header (Response::new 301 "") "Location" "/loop"))
    ((equal r::target "/echo")
     (Response::json 201 (match (body-json r) ((Ok j) j) ((Err e) (Json::Str (message e))))))
    ((equal r::target "/head") (Response::new 200 (format false "~a" (header r "X-Test"))))
    (:else (Response::new 404 "none"))))
(defun port-of ((l socket-listener)) string
  (let ((a (local-address l))) (substring a (+ 1 (unwrap (search a ":"))) (length a))))
(defun show ((r Result<Response, std::http::HttpError>)) string
  (match r
    ((Ok x) (format false "~a ~a ~s" x::status x::reason (text x)))
    ((Err e) (format false "error: ~a" (message e)))))
"#;

/// `calls` (a `string`-valued expression over `base`, the server's URL)
/// with the server running.
fn served(calls: &str) -> String {
    format!(
        "(let ((l (unwrap (tcp-listen \"127.0.0.1\" 0))))
           (task (http-serve-on l route))
           (let ((base (format false \"http://127.0.0.1:~a\" (port-of l))))
             (let ((out {}))
               (close l)
               out)))",
        calls
    )
}

/// The body is bytes: `Content-Length` counts them, and the text comes back
/// whole.
#[test]
fn a_text_body_is_sent_and_received() {
    both(
        DEFS,
        &served(r#"(match (http-get (append base "/")) ((Ok r) (format false "~a ~s ~s" (show (Result::Ok r)) (header r "content-length") (header r "Content-Type"))) ((Err e) (message e)))"#),
        r#"200 OK (Some "こんにちは") (Some "15") (Some "text/plain; charset=utf-8")"#,
    );
}

/// A redirect is followed; after a 302 a `POST` becomes a `GET`, after a
/// 307 it stays a `POST` with its body. A relative `Location` is resolved
/// against the request's path.
#[test]
fn redirects_are_followed() {
    both(
        DEFS,
        &served(
            r#"(format false "~a|~a|~a|~a"
                 (show (http-get (append base "/old")))
                 (show (http-post (append base "/old") "x"))
                 (show (http-post (append base "/rel/a") "abc"))
                 (show (http-get (append base "/loop"))))"#,
        ),
        r#"200 OK (Some "new GET")|200 OK (Some "new GET")|200 OK (Some "b POST 3")|error: more than 10 redirects"#,
    );
}

#[test]
fn json_goes_both_ways() {
    both(
        DEFS,
        &served(
            r#"(match (http-post (append base "/echo") "{\"a\": [1, \"é\"]}" :content-type "application/json")
                 ((Ok r) (format false "~a ~a ~a ~s" r::status r::reason (body-json r) (header r "content-type")))
                 ((Err e) (message e)))"#,
        ),
        r#"201 Created (Ok {"a":[1,"é"]}) (Some "application/json")"#,
    );
}

/// The headers a request gives reach the handler; any case finds them.
#[test]
fn request_headers_reach_the_handler() {
    both(
        DEFS,
        &served(
            r#"(let ((hs (the Vector<#{string string}> (Vector::new))))
                 (push hs (tuple "x-test" "yes"))
                 (format false "~a|~a" (show (http-request "GET" (append base "/head") :headers hs)) (show (http-get (append base "/missing")))))"#,
        ),
        r#"200 OK (Some "(Some yes)")|404 Not Found (Some "none")"#,
    );
}

/// A chunked body is put back together, its extensions and trailers
/// dropped.
#[test]
fn a_chunked_response_is_read() {
    both(
        DEFS,
        r#"(let ((l (unwrap (tcp-listen "127.0.0.1" 0))))
             (task ((lambda () ()
                      (let ((c (unwrap (accept l))))
                        (loop (match (read-line c) ((Some line) (when (equal line (char->string #\Return)) (return))) ((None) (return))))
                        (write-string c "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n4;ext=1\r\nwiki\r\n5\r\npedia\r\n0\r\nTrailer: x\r\n\r\n")
                        (close c)))))
             (let ((out (show (http-get (format false "http://127.0.0.1:~a/" (port-of l))))))
               (close l)
               out))"#,
        r#"200 OK (Some "wikipedia")"#,
    );
}

/// What is not an HTTP request is answered `400`, and the server goes on.
#[test]
fn a_request_that_is_not_http_is_answered_400() {
    both(
        DEFS,
        &served(
            r#"(let ((c (unwrap (tcp-connect "127.0.0.1" (unwrap (std::num::parse-int (port-of l)))))))
                 (write-string c "garbage\r\n\r\n")
                 (let ((line (unwrap (read-line c))))
                   (close c)
                   (format false "~a|~a" (substring line 0 24) (show (http-get (append base "/"))))))"#,
        ),
        r#"HTTP/1.1 400 Bad Request|200 OK (Some "こんにちは")"#,
    );
}

#[test]
fn a_url_that_is_not_http_is_an_error() {
    both(DEFS, r#"(format false "~a|~a" (show (http-get "ftp://x/")) (show (http-get "http:///x")))"#, r#"error: not an http:// or https:// URL: "ftp://x/"|error: a URL without a host: "http:///x""#);
}

#[test]
fn https_with_a_certificate_of_ones_own() {
    use rcgen::{BasicConstraints, CertificateParams, IsCa, KeyPair};
    let dir = std::env::temp_dir().join(format!("typelisp-http-tls-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut ca_params = CertificateParams::new(Vec::<String>::new()).unwrap();
    ca_params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    let ca_key = KeyPair::generate().unwrap();
    let ca_cert = ca_params.self_signed(&ca_key).unwrap();
    let issuer = rcgen::Issuer::from_params(&ca_params, &ca_key);
    let server = CertificateParams::new(vec!["localhost".to_string()]).unwrap();
    let server_key = KeyPair::generate().unwrap();
    let server_cert = server.signed_by(&server_key, &issuer).unwrap();
    let write = |name: &str, text: String| {
        let p = dir.join(name);
        std::fs::write(&p, text).unwrap();
        p.to_string_lossy().into_owned()
    };
    let (ca, cert, key) = (write("ca.pem", ca_cert.pem()), write("cert.pem", server_cert.pem()), write("key.pem", server_key.serialize_pem()));
    both(
        DEFS,
        &format!(
            r#"(let ((l (unwrap (tls-listen "127.0.0.1" 0 "{cert}" "{key}"))))
                 (task (http-serve-on l route))
                 (let ((out (show (http-request "GET" (format false "https://localhost:~a/" (port-of l)) :ca-file "{ca}"))))
                   (close l)
                   out))"#
        ),
        r#"200 OK (Some "こんにちは")"#,
    );
}

#[test]
fn an_executable_serves_and_fetches() {
    let exe = compile_only(
        "http_exe",
        &format!(
            "{}\n{}",
            DEFS,
            r#"(defun main () int
  (let ((l (unwrap (tcp-listen "127.0.0.1" 0))))
    (task (http-serve-on l route))
    (match (http-get (format false "http://127.0.0.1:~a/old" (port-of l)))
      ((Ok r) (println "~a" (unwrap (text r))) (close l) 0)
      ((Err e) (println "~a" (message e)) 1))))"#
        ),
    );
    let (code, stdout, stderr) = output(&mut std::process::Command::new(&exe));
    assert_eq!(code, 0, "stderr: {}", stderr);
    assert_eq!(stdout, "new GET\n");
}
