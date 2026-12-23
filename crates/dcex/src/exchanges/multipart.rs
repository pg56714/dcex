//! multipart/form-data bodies for the exchange routes that take a file.
use crate::{DcexError, Result};

/// The boundary of Bybit's official request example. A file that contains it gets a numbered one.
const BOUNDARY: &str = "boundary-for-file";

/// Chat uploads take jpg, jpeg, png, pdf and mp4 files; the part type follows the extension.
pub(crate) fn chat_file_type(field: &str, file_name: &str) -> Result<&'static str> {
    let extension = file_name
        .rsplit_once('.')
        .map(|(_, extension)| extension.to_ascii_lowercase());
    match extension.as_deref() {
        Some("jpg" | "jpeg") => Ok("image/jpeg"),
        Some("png") => Ok("image/png"),
        Some("pdf") => Ok("application/pdf"),
        Some("mp4") => Ok("video/mp4"),
        _ => Err(DcexError::InvalidInput(format!(
            "{field} must be a jpg, jpeg, png, pdf or mp4 file"
        ))),
    }
}

/// A body with the text `fields` followed by one chat file part, and its boundary.
pub(crate) fn chat_file_body(
    fields: &[(&str, &str)],
    field: &str,
    file_name: &str,
    content: &[u8],
) -> Result<(String, Vec<u8>)> {
    if file_name.trim().is_empty()
        || file_name
            .chars()
            .any(|character| matches!(character, '"' | '/' | '\\') || character.is_control())
    {
        return Err(DcexError::InvalidInput(
            "filename must be a file name without quotes, slashes or control characters".into(),
        ));
    }
    if content.is_empty() {
        return Err(DcexError::InvalidInput(format!(
            "{field} must not be empty"
        )));
    }
    let content_type = chat_file_type(field, file_name)?;
    let mut boundary = BOUNDARY.to_string();
    let mut suffix = 0;
    while contains(content, format!("--{boundary}").as_bytes()) {
        suffix += 1;
        boundary = format!("{BOUNDARY}-{suffix}");
    }
    let mut body = Vec::with_capacity(content.len() + 512);
    for (name, value) in fields {
        body.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n"
            )
            .as_bytes(),
        );
    }
    body.extend_from_slice(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"{field}\"; \
             filename=\"{file_name}\"\r\nContent-Type: {content_type}\r\n\r\n"
        )
        .as_bytes(),
    );
    body.extend_from_slice(content);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    Ok((boundary, body))
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}
