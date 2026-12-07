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
    ((equal r::target "/auth") (add-header (Response::new 302 "") "Location" "/whoami"))
    ((equal r::target "/whoami") (Response::new 200 (format false "~a ~a" (header r "Authorization") (header r "Cookie"))))
    ((equal r::target "/inject")
     (add-header (Response::new 200 "x") "X-Echo" (format false "a~c~cSet-Cookie: injected=1" (int->char 13) (int->char 10))))
    ((equal r::target "/bad-name") (add-header (Response::new 200 "x") "X Echo" "a"))
    ((equal r::target "/bad-reason") (make-instance 'Response :status 200 :reason (format false "OK~c~cX: y" (int->char 13) (int->char 10))
                                                    :headers (the Vector<#{string string}> (Vector::new)) :body (the Vector<int> (Vector::new))))
    (:else (Response::new 404 "none"))))
(defun port-of ((l socket-listener)) string
  (let ((a (local-address l))) (substring a (+ 1 (unwrap (search a ":"))) (length a))))
(defun refused ((r Result<Response, std::http::HttpError>) (why string)) string
  (match r
    ((Ok x) (format false "sent: ~a" x::status))
    ((Err e) (if (is-some (search (message e) why)) "refused" (message e)))))
;; The status line the server answers `raw` with, sent as it is.
(defun status-of ((l socket-listener) (raw string)) string
  (let ((c (unwrap (tcp-connect "127.0.0.1" (unwrap (std::num::parse-int (port-of l)))))))
    (write-string c raw)
    (let ((line (match (read-line c) ((Some s) (std::string::trim s)) ((None) "closed"))))
      (close c)
      line)))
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

/// A certificate authority and a server certificate for `localhost` it
/// issued, written as PEM files under `name`: the CA's, the server's, and the
/// server's key.
fn tls_files(name: &str) -> (String, String, String) {
    use rcgen::{BasicConstraints, CertificateParams, IsCa, KeyPair};
    let dir = std::env::temp_dir().join(format!("typelisp-http-{}-{}", name, std::process::id()));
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
    (write("ca.pem", ca_cert.pem()), write("cert.pem", server_cert.pem()), write("key.pem", server_key.serialize_pem()))
}

#[test]
fn https_with_a_certificate_of_ones_own() {
    let (ca, cert, key) = tls_files("tls");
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

// ----------------------------------------------------------------------
// what may be written
// ----------------------------------------------------------------------

/// A response whose header value, header name or reason the handler built
/// with a control character in it is not sent: the client is answered
/// `500`, and nothing the handler wrote reaches it.
#[test]
fn a_response_that_cannot_be_written_is_answered_500() {
    both(
        DEFS,
        &served(
            r#"(format false "~a|~a|~a|~a"
                 (match (http-get (append base "/inject")) ((Ok r) (format false "~a ~a ~s" r::status r::reason (header r "Set-Cookie"))) ((Err e) (message e)))
                 (show (http-get (append base "/bad-name")))
                 (show (http-get (append base "/bad-reason")))
                 (show (http-get (append base "/"))))"#,
        ),
        r#"500 Internal Server Error None|500 Internal Server Error (Some "Internal Server Error\n")|500 Internal Server Error (Some "Internal Server Error\n")|200 OK (Some "こんにちは")"#,
    );
}

/// A request whose header value or target would end its line early, or
/// whose method is not a token, is an error, and nothing is sent.
#[test]
fn a_request_that_cannot_be_written_is_an_error() {
    both(
        DEFS,
        r#"(let ((hs (the Vector<#{string string}> (Vector::new))) (cr (int->char 13)) (lf (int->char 10)))
             (push hs (tuple "X-Test" (format false "a~c~cX-Injected: 1" cr lf)))
             (format false "~a|~a|~a|~a|~a"
               (refused (http-request "GET" "http://127.0.0.1:1/" :headers hs) "has a control character")
               (refused (http-get (format false "http://127.0.0.1:1/a~c~cX: y" cr lf)) "a space or a control character")
               (refused (http-get "http://127.0.0.1:1/a b") "a space or a control character")
               (refused (http-request "GE T" "http://127.0.0.1:1/") "not a token")
               (refused (http-get (format false "http://127.0.0.1~c~cX-Injected/" cr lf)) "has a control character")))"#,
        "refused|refused|refused|refused|refused",
    );
}

// ----------------------------------------------------------------------
// redirects and credentials
// ----------------------------------------------------------------------

/// A redirect on the same origin keeps the credentials the request carried.
#[test]
fn a_redirect_on_the_same_origin_keeps_the_credentials() {
    both(
        DEFS,
        &served(
            r#"(let ((hs (the Vector<#{string string}> (Vector::new))))
                 (push hs (tuple "Authorization" "Bearer s3cret"))
                 (push hs (tuple "Cookie" "id=1"))
                 (show (http-request "GET" (append base "/auth") :headers hs)))"#,
        ),
        r#"200 OK (Some "(Some Bearer s3cret) (Some id=1)")"#,
    );
}

/// A redirect to another origin -- here another port -- does not take
/// `Authorization` or `Cookie` there; other headers go along.
#[test]
fn a_redirect_to_another_origin_drops_the_credentials() {
    both(
        DEFS,
        r#"(let ((la (unwrap (tcp-listen "127.0.0.1" 0))) (lb (unwrap (tcp-listen "127.0.0.1" 0))))
             (task (http-serve-on lb (lambda ((r Request)) Response
                                       (Response::new 200 (format false "~a ~a ~a" (header r "Authorization") (header r "Cookie") (header r "X-Test"))))))
             (task (http-serve-on la (lambda ((r Request)) Response
                                       (add-header (Response::new 302 "") "Location" (format false "http://127.0.0.1:~a/" (port-of lb))))))
             (let ((hs (the Vector<#{string string}> (Vector::new))))
               (push hs (tuple "Authorization" "Bearer s3cret"))
               (push hs (tuple "cookie" "id=1"))
               (push hs (tuple "X-Test" "kept"))
               (let ((out (show (http-request "GET" (format false "http://127.0.0.1:~a/" (port-of la)) :headers hs))))
                 (close la)
                 (close lb)
                 out)))"#,
        r#"200 OK (Some "None None (Some kept)")"#,
    );
}

/// A redirect from `https` to `http` is an error: what went encrypted would
/// go in the clear.
#[test]
fn a_redirect_from_https_to_http_is_an_error() {
    let (ca, cert, key) = tls_files("downgrade");
    both(
        DEFS,
        &format!(
            r#"(let ((l (unwrap (tls-listen "127.0.0.1" 0 "{cert}" "{key}"))))
                 (task (http-serve-on l (lambda ((r Request)) Response (add-header (Response::new 302 "") "Location" "http://127.0.0.1:1/"))))
                 (let ((out (show (http-request "GET" (format false "https://localhost:~a/" (port-of l)) :ca-file "{ca}"))))
                   (close l)
                   out))"#
        ),
        "error: a redirect from https to http: http://127.0.0.1:1/",
    );
}

// ----------------------------------------------------------------------
// the server's limits
// ----------------------------------------------------------------------

/// `calls` with a server whose limits are small: a 1-second timeout, 200
/// bytes of head and 10 of body.
fn served_small(calls: &str) -> String {
    format!(
        "(let ((l (unwrap (tcp-listen \"127.0.0.1\" 0))))
           (task (http-serve-on l route :timeout 1.0 :max-header-bytes 200 :max-body-bytes 10))
           (let ((base (format false \"http://127.0.0.1:~a\" (port-of l))))
             (let ((out {}))
               (close l)
               out)))",
        calls
    )
}

/// Headers past the limit are answered `431`, a body past it `413` --
/// at once when `Content-Length` says so, as it arrives when chunked -- and
/// a request within the limits is served as before.
#[test]
fn a_request_past_the_limits_is_refused() {
    let long = "a".repeat(300);
    both(
        DEFS,
        &served_small(&format!(
            r#"(format false "~a|~a|~a|~a"
                 (status-of l "GET / HTTP/1.1
X-Long: {long}

")
                 (status-of l "POST /echo HTTP/1.1
Content-Length: 100

")
                 (status-of l "POST /echo HTTP/1.1
Transfer-Encoding: chunked

14
01234567890123456789
0

")
                 (show (http-post (append base "/rel/b") "short")))"#
        )),
        r#"HTTP/1.1 431 Request Header Fields Too Large|HTTP/1.1 413 Content Too Large|HTTP/1.1 413 Content Too Large|200 OK (Some "b POST 5")"#,
    );
}

/// A request that does not arrive in time is answered `408`, and the
/// server goes on.
#[test]
fn a_request_that_does_not_arrive_in_time_is_answered_408() {
    both(
        DEFS,
        &served_small(
            r#"(format false "~a|~a"
                 (status-of l "GET / HTTP/1.1
")
                 (show (http-get (append base "/"))))"#,
        ),
        r#"HTTP/1.1 408 Request Timeout|200 OK (Some "こんにちは")"#,
    );
}
