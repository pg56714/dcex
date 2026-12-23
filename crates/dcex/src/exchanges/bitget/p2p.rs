//! Bitget P2P Upload Chat File, the one P2P route that takes multipart/form-data.
use super::client::BitgetClient;
use super::params::invalid;
use crate::Result;
use crate::exchange::ValidatedResponse;

const UPLOAD_CHAT_FILE: &str = "/api/v3/p2p/upload-file";
const MEGABYTE: usize = 1024 * 1024;

/// The documented body: `orderId`, then `file` (at most 5 MB, or 10 MB for an mp4 video).
fn upload_body(order_id: &str, file_name: &str, content: &[u8]) -> Result<(String, Vec<u8>)> {
    if order_id.is_empty() || !order_id.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
        return Err(invalid("orderId must be a P2P order ID"));
    }
    let video = crate::exchanges::multipart::chat_file_type("file", file_name)? == "video/mp4";
    let megabytes = if video { 10 } else { 5 };
    if content.len() > megabytes * MEGABYTE {
        return Err(invalid(&format!("file must not exceed {megabytes} MB")));
    }
    crate::exchanges::multipart::chat_file_body(
        &[("orderId", order_id)],
        "file",
        file_name,
        content,
    )
}

impl BitgetClient {
    /// Upload Chat File (POST /api/v3/p2p/upload-file): sends a jpg, jpeg, png, pdf or mp4 file
    /// as multipart/form-data. Pass the returned `fileType` and `filePath` as the msgType and
    /// content of `p2p_order_management_send_chat_message`.
    pub async fn p2p_order_management_upload_chat_file(
        &self,
        order_id: &str,
        file_name: &str,
        content: &[u8],
    ) -> Result<ValidatedResponse> {
        let (boundary, body) = upload_body(order_id, file_name, content)?;
        self.post_private_with_content_type(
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
    fn chat_files_carry_the_order_id_and_the_file() {
        let (boundary, body) = upload_body("1328765432109876543", "slip.png", b"\x89PNG").unwrap();
        assert_eq!(boundary, "boundary-for-file");
        assert_eq!(
            body,
            b"--boundary-for-file\r\nContent-Disposition: form-data; name=\"orderId\"\r\n\r\n\
              1328765432109876543\r\n--boundary-for-file\r\nContent-Disposition: form-data; \
              name=\"file\"; filename=\"slip.png\"\r\nContent-Type: image/png\r\n\r\n\x89PNG\
              \r\n--boundary-for-file--\r\n"
        );
    }

    #[test]
    fn chat_files_keep_the_documented_types_and_sizes() {
        let six = vec![1_u8; 6 * MEGABYTE];
        upload_body("1", "a.mp4", &six).expect("video under 10 MB");
        let eleven = vec![1_u8; 11 * MEGABYTE];
        for (order_id, name, content, message) in [
            ("1", "a.pdf", &six[..], "must not exceed 5 MB"),
            ("1", "a.mp4", &eleven[..], "must not exceed 10 MB"),
            ("1", "a.gif", b"x", "jpg, jpeg, png, pdf or mp4"),
            ("1", "a.png", b"", "must not be empty"),
            ("", "a.png", b"x", "P2P order ID"),
            ("1\r\n", "a.png", b"x", "P2P order ID"),
        ] {
            let error = upload_body(order_id, name, content).expect_err(name);
            assert!(error.to_string().contains(message), "{name}: {error}");
        }
    }

    #[test]
    fn signatures_cover_the_raw_body_bytes() {
        let sign = |body: &[u8]| {
            super::super::signing::sign(
                1,
                crate::http::HttpMethod::Post,
                UPLOAD_CHAT_FILE,
                "",
                body,
                "secret",
            )
            .expect("signature")
        };
        let mut payload = b"1POST/api/v3/p2p/upload-file".to_vec();
        payload.extend_from_slice(b"\xff\x00");
        assert_eq!(
            sign(b"\xff\x00"),
            crate::crypto::hmac_sha256_base64(b"secret", &payload).expect("hmac")
        );
        assert_ne!(sign(b"\xff"), sign(b"\xfe"));
    }
}
