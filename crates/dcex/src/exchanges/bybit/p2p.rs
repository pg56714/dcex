//! Bybit P2P Upload Chat File, the one P2P route that takes multipart/form-data.
use super::client::BybitClient;
use crate::Result;
use crate::exchange::ValidatedResponse;

const UPLOAD_CHAT_FILE: &str = "/v5/p2p/oss/upload_file";

/// A multipart/form-data body with the single `upload_file` part, and its boundary.
fn chat_file_body(file_name: &str, content: &[u8]) -> Result<(String, Vec<u8>)> {
    crate::exchanges::multipart::chat_file_body(&[], "upload_file", file_name, content)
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
