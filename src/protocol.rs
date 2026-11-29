//! HTTP routing, strict request validation, and response construction.

use crate::http_transport::{HttpResponse, IncomingRequest, TransportError};
use crate::speech::SpeechService;

const MAX_BODY_BYTES: usize = 64 * 1024;
const TEXT_CONTENT_TYPE: &str = "text/plain; charset=utf-8";
const JSON_CONTENT_TYPE: &str = "application/json; charset=utf-8";

/// Validate and dispatch one request, then write its response.
///
/// This function is called by the sequential server loop, so the mutable
/// speech service remains on the application thread.
pub fn dispatch<S: SpeechService>(
    mut request: Box<dyn IncomingRequest>,
    speech: &mut S,
) -> Result<u16, TransportError> {
    let response = handle(&mut *request, speech);
    let status = response.status;
    request.respond(response)?;
    Ok(status)
}

fn handle<S: SpeechService>(request: &mut dyn IncomingRequest, speech: &mut S) -> HttpResponse {
    let (path, query) = split_target(request.target());

    match path {
        "/speak" => {
            if request.method() != "POST" {
                return text_response(405, "method not allowed\n").with_header("Allow", "POST");
            }

            let interrupt = match parse_speak_query(query) {
                Ok(value) => value,
                Err(message) => return text_response(400, message),
            };

            let body = match read_text_body(request) {
                Ok(body) => body,
                Err(BodyError::TooLarge) => return text_response(413, "request body too large\n"),
                Err(BodyError::Invalid(message)) => return text_response(400, message),
            };

            match speech.speak(&body, interrupt) {
                Ok(()) => text_response(200, ""),
                Err(crate::speech::SpeechError::BackendUnavailable) => {
                    text_response(503, "no speech backend is available\n")
                }
                Err(crate::speech::SpeechError::OperationFailed(_))
                | Err(crate::speech::SpeechError::RefreshFailed(_)) => {
                    text_response(500, "speech operation failed\n")
                }
            }
        }
        "/refresh" => {
            if request.method() != "POST" {
                return text_response(405, "method not allowed\n").with_header("Allow", "POST");
            }
            if !query.is_empty() {
                return text_response(400, "query parameters are not allowed on /refresh\n");
            }

            match speech.refresh() {
                Ok(backend) => json_response(
                    200,
                    format!("{{\"backend\":\"{}\"}}", json_escape(&backend)),
                ),
                Err(_) => json_response(503, "{\"error\":\"no_backend_available\"}".to_owned()),
            }
        }
        _ => text_response(404, "not found\n"),
    }
}

fn split_target(target: &str) -> (&str, &str) {
    match target.split_once('?') {
        Some((path, query)) => (path, query),
        None => (target, ""),
    }
}

fn parse_speak_query(query: &str) -> Result<bool, &'static str> {
    if query.is_empty() {
        return Ok(false);
    }

    let mut interrupt = None;
    for pair in query.split('&') {
        let Some((key, value)) = pair.split_once('=') else {
            return Err("invalid query parameter\n");
        };
        if key != "interrupt" {
            return Err("unknown query parameter\n");
        }
        if interrupt.is_some() {
            return Err("duplicate query parameter\n");
        }
        interrupt = Some(match value {
            "true" => true,
            "false" => false,
            _ => return Err("interrupt must be lowercase true or false\n"),
        });
    }

    interrupt.ok_or("invalid query parameter\n")
}

#[derive(Debug, PartialEq, Eq)]
enum BodyError {
    TooLarge,
    Invalid(&'static str),
}

fn read_text_body(request: &mut dyn IncomingRequest) -> Result<String, BodyError> {
    let mut content_lengths = request
        .headers()
        .iter()
        .filter(|header| header.name.eq_ignore_ascii_case("content-length"));
    let Some(header) = content_lengths.next() else {
        return Err(BodyError::Invalid("Content-Length is required\n"));
    };
    if content_lengths.next().is_some() {
        return Err(BodyError::Invalid("duplicate Content-Length header\n"));
    }

    let value = header.value.as_str();
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(BodyError::Invalid("invalid Content-Length header\n"));
    }
    let declared_length = value
        .parse::<usize>()
        .map_err(|_| BodyError::Invalid("invalid Content-Length header\n"))?;

    if declared_length > MAX_BODY_BYTES {
        return Err(BodyError::TooLarge);
    }
    if request
        .body_length()
        .is_some_and(|actual| actual != declared_length)
    {
        return Err(BodyError::Invalid(
            "Content-Length does not match request body\n",
        ));
    }

    let mut bytes = vec![0_u8; declared_length];
    let mut offset = 0;
    while offset < declared_length {
        match request.read_body(&mut bytes[offset..]) {
            Ok(0) => return Err(BodyError::Invalid("incomplete request body\n")),
            Ok(read) => {
                offset += read;
                if offset > declared_length {
                    return Err(BodyError::Invalid("request body exceeds Content-Length\n"));
                }
            }
            Err(_) => return Err(BodyError::Invalid("could not read request body\n")),
        }
    }

    let text = String::from_utf8(bytes)
        .map_err(|_| BodyError::Invalid("request body must be valid UTF-8\n"))?;
    if text.is_empty() {
        return Err(BodyError::Invalid("request body must not be empty\n"));
    }
    Ok(text)
}

fn text_response(status: u16, body: &str) -> HttpResponse {
    HttpResponse::new(status, body.as_bytes().to_vec())
        .with_header("Content-Type", TEXT_CONTENT_TYPE)
}

fn json_response(status: u16, body: String) -> HttpResponse {
    HttpResponse::new(status, body.into_bytes()).with_header("Content-Type", JSON_CONTENT_TYPE)
}

fn json_escape(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\u{08}' => escaped.push_str("\\b"),
            '\u{0C}' => escaped.push_str("\\f"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            character if character.is_control() => {
                use std::fmt::Write as _;
                let _ = write!(escaped, "\\u{:04x}", u32::from(character));
            }
            character => escaped.push(character),
        }
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::{
        BodyError, MAX_BODY_BYTES, json_escape, parse_speak_query, read_text_body, split_target,
    };
    use crate::http_transport::{HttpHeader, HttpResponse, IncomingRequest, TransportError};
    use crate::speech::SpeechService;
    use crate::speech::fake::FakeSpeechService;

    struct TestRequest {
        method: String,
        target: String,
        headers: Vec<HttpHeader>,
        body: Vec<u8>,
        offset: usize,
        body_length: Option<usize>,
    }

    impl TestRequest {
        fn with_body(body: Vec<u8>, content_length: Option<&str>) -> Self {
            let headers = content_length
                .map(|value| HttpHeader {
                    name: "Content-Length".to_owned(),
                    value: value.to_owned(),
                })
                .into_iter()
                .collect();
            let body_length = Some(body.len());
            Self {
                method: "POST".to_owned(),
                target: "/speak".to_owned(),
                headers,
                body,
                offset: 0,
                body_length,
            }
        }
    }

    impl IncomingRequest for TestRequest {
        fn method(&self) -> &str {
            &self.method
        }
        fn target(&self) -> &str {
            &self.target
        }
        fn headers(&self) -> &[HttpHeader] {
            &self.headers
        }
        fn body_length(&self) -> Option<usize> {
            self.body_length
        }
        fn read_body(&mut self, buffer: &mut [u8]) -> Result<usize, TransportError> {
            let remaining = &self.body[self.offset..];
            let count = remaining.len().min(buffer.len());
            buffer[..count].copy_from_slice(&remaining[..count]);
            self.offset += count;
            Ok(count)
        }
        fn respond(
            self: Box<Self>,
            _response: crate::http_transport::HttpResponse,
        ) -> Result<(), TransportError> {
            Ok(())
        }
    }

    #[test]
    fn target_splits_path_and_query() {
        assert_eq!(
            split_target("/speak?interrupt=true"),
            ("/speak", "interrupt=true")
        );
        assert_eq!(split_target("/refresh"), ("/refresh", ""));
    }

    #[test]
    fn interrupt_defaults_and_accepts_only_lowercase_booleans() {
        assert_eq!(parse_speak_query(""), Ok(false));
        assert_eq!(parse_speak_query("interrupt=true"), Ok(true));
        assert_eq!(parse_speak_query("interrupt=false"), Ok(false));
        assert!(parse_speak_query("interrupt=True").is_err());
        assert!(parse_speak_query("interrupt=1").is_err());
    }

    #[test]
    fn query_rejects_unknown_duplicate_and_malformed_parameters() {
        assert!(parse_speak_query("other=true").is_err());
        assert!(parse_speak_query("interrupt=true&interrupt=false").is_err());
        assert!(parse_speak_query("interrupt").is_err());
        assert!(parse_speak_query("interrupt=true&").is_err());
    }

    #[test]
    fn body_requires_content_length_and_rejects_invalid_values() {
        assert_eq!(
            read_text_body(&mut TestRequest::with_body(b"x".to_vec(), None)),
            Err(BodyError::Invalid("Content-Length is required\n"))
        );
        assert!(read_text_body(&mut TestRequest::with_body(b"x".to_vec(), Some("+1"))).is_err());
        assert!(read_text_body(&mut TestRequest::with_body(b"x".to_vec(), Some("1 "))).is_err());
    }

    #[test]
    fn body_rejects_duplicate_content_length() {
        let mut request = TestRequest::with_body(b"x".to_vec(), Some("1"));
        request.headers.push(HttpHeader {
            name: "content-length".to_owned(),
            value: "1".to_owned(),
        });
        assert_eq!(
            read_text_body(&mut request),
            Err(BodyError::Invalid("duplicate Content-Length header\n"))
        );
    }

    #[test]
    fn body_requires_declared_length_to_match_transport_length() {
        assert!(read_text_body(&mut TestRequest::with_body(b"xy".to_vec(), Some("1"))).is_err());
    }

    #[test]
    fn body_detects_incomplete_body() {
        let mut request = TestRequest::with_body(b"x".to_vec(), Some("2"));
        request.body_length = None;
        assert_eq!(
            read_text_body(&mut request),
            Err(BodyError::Invalid("incomplete request body\n"))
        );
    }

    #[test]
    fn body_rejects_invalid_utf8_and_empty_text() {
        assert!(read_text_body(&mut TestRequest::with_body(vec![0xff], Some("1"))).is_err());
        assert!(read_text_body(&mut TestRequest::with_body(Vec::new(), Some("0"))).is_err());
    }

    #[test]
    fn body_accepts_exact_size_limit_and_rejects_larger_body() {
        let exact = vec![b'a'; MAX_BODY_BYTES];
        assert_eq!(
            read_text_body(&mut TestRequest::with_body(exact, Some("65536")))
                .map(|text| text.len()),
            Ok(MAX_BODY_BYTES)
        );
        assert_eq!(
            read_text_body(&mut TestRequest::with_body(Vec::new(), Some("65537"))),
            Err(BodyError::TooLarge)
        );
    }

    #[test]
    fn json_string_escaping_handles_quotes_slashes_and_controls() {
        assert_eq!(json_escape("a\"b\\c\n"), "a\\\"b\\\\c\\n");
    }
    #[test]
    fn speak_route_forwards_text_and_interrupt_and_returns_empty_200() {
        let mut request = TestRequest::with_body(b"hello".to_vec(), Some("5"));
        request.target = "/speak?interrupt=true".to_owned();
        let mut speech = FakeSpeechService {
            backend: Some("fake".to_owned()),
            ..FakeSpeechService::default()
        };

        let response = super::handle(&mut request, &mut speech);
        assert_eq!(response.status, 200);
        assert!(response.body.is_empty());
        assert_eq!(speech.last_speech, Some(("hello".to_owned(), true)));
    }

    #[test]
    fn refresh_route_returns_backend_json_and_failure_code() {
        let mut request = TestRequest::with_body(Vec::new(), Some("0"));
        request.target = "/refresh".to_owned();
        let mut speech = FakeSpeechService {
            backend: Some("old".to_owned()),
            next_backend: Some("NVDA".to_owned()),
            ..FakeSpeechService::default()
        };

        let response = super::handle(&mut request, &mut speech);
        assert_eq!(response.status, 200);
        assert_eq!(response.body.as_slice(), br#"{"backend":"NVDA"}"#);

        speech.fail_refresh = true;
        let response = super::handle(&mut request, &mut speech);
        assert_eq!(response.status, 503);
        assert_eq!(
            response.body.as_slice(),
            br#"{"error":"no_backend_available"}"#
        );
        assert_eq!(speech.selected_backend(), None);
    }

    #[test]
    fn known_route_method_error_has_allow_header_and_unknown_route_is_404() {
        let mut request = TestRequest::with_body(Vec::new(), Some("0"));
        request.method = "GET".to_owned();
        let mut speech = FakeSpeechService::default();
        let response: HttpResponse = super::handle(&mut request, &mut speech);
        assert_eq!(response.status, 405);
        assert_eq!(response.headers[0].name, "Content-Type");
        assert_eq!(response.headers[1].name, "Allow");

        request.method = "POST".to_owned();
        request.target = "/missing".to_owned();
        assert_eq!(super::handle(&mut request, &mut speech).status, 404);
    }

    #[test]
    fn refresh_rejects_query_parameters() {
        let mut request = TestRequest::with_body(Vec::new(), Some("0"));
        request.target = "/refresh?force=true".to_owned();
        let mut speech = FakeSpeechService::default();
        assert_eq!(super::handle(&mut request, &mut speech).status, 400);
        assert_eq!(speech.selected_backend(), None);
    }

    #[test]
    fn speech_errors_map_to_500_and_missing_backend_to_503() {
        let mut request = TestRequest::with_body(b"hello".to_vec(), Some("5"));
        let mut speech = FakeSpeechService {
            backend: Some("fake".to_owned()),
            fail_speech: true,
            ..FakeSpeechService::default()
        };
        assert_eq!(super::handle(&mut request, &mut speech).status, 500);

        request.offset = 0;
        speech.backend = None;
        speech.fail_speech = false;
        assert_eq!(super::handle(&mut request, &mut speech).status, 503);
    }

    #[test]
    fn speak_without_interrupt_query_forwards_false() {
        let mut request = TestRequest::with_body(b"hello".to_vec(), Some("5"));
        let mut speech = FakeSpeechService {
            backend: Some("fake".to_owned()),
            ..FakeSpeechService::default()
        };
        let response = super::handle(&mut request, &mut speech);
        assert_eq!(response.status, 200);
        assert_eq!(speech.last_speech, Some(("hello".to_owned(), false)));
    }

    #[test]
    fn speak_response_has_text_content_type() {
        let mut request = TestRequest::with_body(b"hello".to_vec(), Some("5"));
        let mut speech = FakeSpeechService {
            backend: Some("fake".to_owned()),
            ..FakeSpeechService::default()
        };
        let response = super::handle(&mut request, &mut speech);
        assert_eq!(response.headers[0].name, "Content-Type");
        assert_eq!(response.headers[0].value, "text/plain; charset=utf-8");
    }

    #[test]
    fn refresh_response_has_json_content_type_and_escapes_backend_name() {
        let mut request = TestRequest::with_body(Vec::new(), Some("0"));
        request.target = "/refresh".to_owned();
        let mut speech = FakeSpeechService {
            next_backend: Some("NVDA\\\"test".to_owned()),
            ..FakeSpeechService::default()
        };
        let response = super::handle(&mut request, &mut speech);
        assert_eq!(response.status, 200);
        assert_eq!(response.headers[0].value, "application/json; charset=utf-8");
        assert_eq!(response.body, br#"{"backend":"NVDA\\\"test"}"#.to_vec());
    }

    #[test]
    fn refresh_method_error_has_allow_header() {
        let mut request = TestRequest::with_body(Vec::new(), Some("0"));
        request.method = "GET".to_owned();
        request.target = "/refresh".to_owned();
        let mut speech = FakeSpeechService::default();
        let response = super::handle(&mut request, &mut speech);
        assert_eq!(response.status, 405);
        assert!(
            response
                .headers
                .iter()
                .any(|header| { header.name == "Allow" && header.value == "POST" })
        );
    }

    #[test]
    fn malformed_and_overflowing_content_lengths_are_rejected() {
        for value in ["", "-1", "1.0", "184467440737095516160"] {
            let mut request = TestRequest::with_body(b"x".to_vec(), Some(value));
            assert!(matches!(
                read_text_body(&mut request),
                Err(BodyError::Invalid(_))
            ));
        }
    }

    #[test]
    fn content_length_header_name_is_case_insensitive() {
        let mut request = TestRequest::with_body(b"hello".to_vec(), Some("5"));
        request.headers[0].name = "cOnTeNt-LeNgTh".to_owned();
        assert_eq!(read_text_body(&mut request), Ok("hello".to_owned()));
    }

    #[test]
    fn refresh_failure_response_uses_stable_json_content_type() {
        let mut request = TestRequest::with_body(Vec::new(), Some("0"));
        request.target = "/refresh".to_owned();
        let mut speech = FakeSpeechService {
            fail_refresh: true,
            ..FakeSpeechService::default()
        };
        let response = super::handle(&mut request, &mut speech);
        assert_eq!(response.status, 503);
        assert_eq!(response.headers[0].value, "application/json; charset=utf-8");
        assert_eq!(
            response.body,
            br#"{"error":"no_backend_available"}"#.to_vec()
        );
    }
}
