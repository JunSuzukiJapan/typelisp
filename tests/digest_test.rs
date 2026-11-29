//! `std::hash`'s digests (SHA-256, SHA-1, MD5) and `std::encoding`'s
//! `hex-encode`. Every case runs interpreted and compiled; one more runs as
//! an executable. The expected digests are the published test vectors and,
//! for the lengths around a block's end, what `shasum`/`md5` print.

mod common;
use common::{both, compile_only, output};

const USES: &str = "(use std::hash::sha256 std::hash::sha1 std::hash::md5 std::encoding::hex-encode std::string::string->utf8)";

/// The three digests of `text`, as hex, space-separated.
fn digests(text: &str) -> String {
    format!(
        "(let ((b (string->utf8 {:?}))) (format false \"~a ~a ~a\" (hex-encode (sha256 b)) (hex-encode (sha1 b)) (hex-encode (md5 b))))",
        text
    )
}

fn check(cases: &[(&str, &str)]) {
    let body = cases.iter().map(|(t, _)| digests(t)).collect::<Vec<_>>().join(" ");
    let wanted = cases.iter().map(|(_, w)| *w).collect::<Vec<_>>().join("|");
    both(USES, &format!("(format false \"~{{~a~^|~}}\" (list {}))", body), &wanted);
}

#[test]
fn the_published_vectors() {
    check(&[
        ("", "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855 da39a3ee5e6b4b0d3255bfef95601890afd80709 d41d8cd98f00b204e9800998ecf8427e"),
        ("abc", "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad a9993e364706816aba3e25717850c26c9cd0d89d 900150983cd24fb0d6963f7d28e17f72"),
        (
            "abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq",
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1 84983e441c3bd26ebaae4aa1f95129e5e54670f1 8215ef0796a20bcaaae116d3876c664a",
        ),
        (
            "The quick brown fox jumps over the lazy dog",
            "d7a8fbb307d7809469ca9abcb0082e4f8d5651e46d3cdb762d02d0bf37c9e592 2fd4e1c67a2d28fced849ee1bb76e7391b93eb12 9e107d9d372bb6826bd81d3542a419d6",
        ),
    ]);
}

/// The padding moves to a second block at 56 bytes; 64 fills one exactly.
#[test]
fn lengths_around_a_block_end() {
    let a = |n: usize| "a".repeat(n);
    let (a55, a56, a63, a64, a65, a1000) = (a(55), a(56), a(63), a(64), a(65), a(1000));
    check(&[
        (&a55, "9f4390f8d30c2dd92ec9f095b65e2b9ae9b0a925a5258e241c9f1e910f734318 c1c8bbdc22796e28c0e15163d20899b65621d65a ef1772b6dff9a122358552954ad0df65"),
        (&a56, "b35439a4ac6f0948b6d6f9e3c6af0f5f590ce20f1bde7090ef7970686ec6738a c2db330f6083854c99d4b5bfb6e8f29f201be699 3b0c8ac703f828b04c6c197006d17218"),
        (&a63, "7d3e74a05d7db15bce4ad9ec0658ea98e3f06eeecf16b4c6fff2da457ddc2f34 03f09f5b158a7a8cdad920bddc29b81c18a551f5 b06521f39153d618550606be297466d5"),
        (&a64, "ffe054fe7ae0cb6dc65c3af9b61d5209f439851db43d0ba5997337df154668eb 0098ba824b5c16427bd7a1122a5a442a25ec644d 014842d480b571495a4a0363793f7367"),
        (&a65, "635361c48bb9eab14198e76ea8ab7f1a41685d6ad62aa9146d301d4f17eb0ae0 11655326c708d70319be2610e8a57d9a5b959d3b c743a45e0d2e6a95cb859adae0248435"),
        (&a1000, "41edece42d63e8d9bf515a9ba6932e1c20cbc9f5a5d134645adb5db1b9737ea3 291e9a6c66994949b57ba5e650361e98fc36b1ba cabe45dcc9ae5b66ba86600cca6b8ba8"),
    ]);
}

#[test]
fn hex_encode_writes_two_lowercase_digits_a_byte() {
    both(
        USES,
        r#"(let ((v (the Vector<int> (Vector::new)))) (push v 0) (push v 1) (push v 171) (push v 255) (format false "~a ~a ~a" (hex-encode v) (len (sha256 v)) (len (md5 v))))"#,
        "0001abff 32 16",
    );
}

#[test]
fn a_value_that_is_no_byte_panics() {
    let e = common::eval_err(&format!("{}\n(let ((v (the Vector<int> (Vector::new)))) (push v -1) (sha256 v))", USES));
    assert!(e.contains("sha256: -1 is not a byte"), "{}", e);
}

#[test]
fn an_executable_digests() {
    let exe = compile_only(
        "digest_exe",
        &format!("{}\n(defun main () int (println \"~a\" (hex-encode (sha256 (string->utf8 \"abc\")))) 0)", USES),
    );
    let (code, stdout, stderr) = output(&mut std::process::Command::new(&exe));
    assert_eq!(code, 0, "stderr: {}", stderr);
    assert_eq!(stdout, "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad\n");
}
