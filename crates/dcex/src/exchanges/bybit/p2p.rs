//! Bybit P2P Upload Chat File, the one P2P route that takes multipart/form-data.
use super::client::BybitClient;
use super::params::invalid;
use crate::Result;
use crate::exchange::ValidatedResponse;

const UPLOAD_CHAT_FILE: &str = "/v5/p2p/oss/upload_file";
/// The boundary of the official request example. A file that contains it gets a numbered one.
const BOUNDARY: &str = "boundary-for-file";

/// Upload Chat File takes jpg, jpeg, png, pdf and mp4 files; the part type follows the extension.
fn file_content_type(file_name: &str) -> Result<&'static str> {
    let extension = file_name
        .rsplit_once('.')
        .map(|(_, extension)| extension.to_ascii_lowercase());
    match extension.as_deref() {
        Some("jpg" | "jpeg") => Ok("image/jpeg"),
        Some("png") => Ok("image/png"),
        Some("pdf") => Ok("application/pdf"),
        Some("mp4") => Ok("video/mp4"),
        _ => Err(invalid(
            "upload_file must be a jpg, jpeg, png, pdf or mp4 file",
        )),
    }
}

/// A multipart/form-data body with the single `upload_file` part, and its boundary.
pub(super) fn chat_file_body(file_name: &str, content: &[u8]) -> Result<(String, Vec<u8>)> {
    if file_name.trim().is_empty()
        || file_name
            .chars()
            .any(|character| matches!(character, '"' | '/' | '\\') || character.is_control())
    {
        return Err(invalid(
            "filename must be a file name without quotes, slashes or control characters",
        ));
    }
    if content.is_empty() {
        return Err(invalid("upload_file must not be empty"));
    }
    let content_type = file_content_type(file_name)?;
    let mut boundary = BOUNDARY.to_string();
    let mut suffix = 0;
    while contains(content, format!("--{boundary}").as_bytes()) {
        suffix += 1;
        boundary = format!("{BOUNDARY}-{suffix}");
    }
    let mut body = format!(
        "--{boundary}\r\nContent-Disposition: form-data; name=\"upload_file\"; \
         filename=\"{file_name}\"\r\nContent-Type: {content_type}\r\n\r\n"
    )
    .into_bytes();
    body.extend_from_slice(content);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    Ok((boundary, body))
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}

impl BybitClient {
    /// Upload Chat File (POST /v5/p2p/oss/upload_file): sends a jpg, jpeg, png, pdf or mp4 file
    /// as multipart/form-data. Pass the returned `url` as the message of
    /// `send_p2p_chat_message` with the matching contentType.
    pub async fn upload_p2p_chat_file(
        &self,
        file_name: &str,
        content: &[u8],
    ) -> Result<ValidatedResponse> {
        let (boundary, body) = chat_file_body(file_name, content)?;
        self.request_with_content_type(
            UPLOAD_CHAT_FILE,
            &format!("multipart/form-data; boundary={boundary}"),
            body,
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chat_files_follow_the_official_multipart_example() {
        let (boundary, body) = chat_file_body("grub.png", b"\x89PNG\r\n").expect("body");
        assert_eq!(boundary, "boundary-for-file");
        assert_eq!(
            body,
            b"--boundary-for-file\r\nContent-Disposition: form-data; name=\"upload_file\"; \
              filename=\"grub.png\"\r\nContent-Type: image/png\r\n\r\n\x89PNG\r\n\
              \r\n--boundary-for-file--\r\n"
        );
        for (name, content_type) in [
            ("a.JPG", "image/jpeg"),
            ("a.jpeg", "image/jpeg"),
            ("a.pdf", "application/pdf"),
            ("a.mp4", "video/mp4"),
        ] {
            let (_, body) = chat_file_body(name, b"x").expect(name);
            let text = String::from_utf8(body).expect("utf-8");
            assert!(
                text.contains(&format!("Content-Type: {content_type}\r\n")),
                "{name}"
            );
        }
    }

    #[test]
    fn chat_files_avoid_a_boundary_inside_the_file() {
        let (boundary, body) = chat_file_body(
            "a.pdf",
            b"x\r\n--boundary-for-file\r\n--boundary-for-file-1",
        )
        .expect("body");
        assert_eq!(boundary, "boundary-for-file-2");
        assert!(body.starts_with(b"--boundary-for-file-2\r\n"));
        assert!(body.ends_with(b"\r\n--boundary-for-file-2--\r\n"));
    }

    #[test]
    fn chat_files_reject_other_types_names_and_empty_files() {
        let cases: [(&str, &[u8], &str); 7] = [
            ("a.gif", b"x", "jpg, jpeg, png, pdf or mp4"),
            ("png", b"x", "jpg, jpeg, png, pdf or mp4"),
            ("a\".png", b"x", "without quotes"),
            ("dir/a.png", b"x", "without quotes"),
            ("a\r\n.png", b"x", "without quotes"),
            (" ", b"x", "without quotes"),
            ("a.png", b"", "must not be empty"),
        ];
        for (name, content, message) in cases {
            let error = chat_file_body(name, content).expect_err(name);
            assert!(error.to_string().contains(message), "{name}: {error}");
        }
    }
}
