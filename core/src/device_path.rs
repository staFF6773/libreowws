use alloc::string::{String, ToString};

const TYPE_END: u8 = 0x7f;
const SUBTYPE_END_ENTIRE: u8 = 0xff;
const TYPE_MEDIA: u8 = 0x04;
const SUBTYPE_FILE_PATH: u8 = 0x04;

pub fn is_valid(bytes: &[u8]) -> bool {
    if bytes.len() < 4 {
        return false;
    }

    let mut offset = 0usize;
    while offset + 4 <= bytes.len() {
        let node_type = bytes[offset];
        let sub_type = bytes[offset + 1];
        let node_len = u16::from_le_bytes([bytes[offset + 2], bytes[offset + 3]]) as usize;

        if node_len < 4 || offset + node_len > bytes.len() {
            return false;
        }
        if node_type == TYPE_END && sub_type == SUBTYPE_END_ENTIRE {
            return offset + node_len == bytes.len();
        }
        offset += node_len;
    }

    false
}

pub fn file_path(bytes: &[u8]) -> Option<String> {
    if bytes.len() < 4 {
        return None;
    }

    let mut offset = 0usize;
    while offset + 4 <= bytes.len() {
        let node_type = bytes[offset];
        let sub_type = bytes[offset + 1];
        let node_len = u16::from_le_bytes([bytes[offset + 2], bytes[offset + 3]]) as usize;

        if node_len < 4 || offset + node_len > bytes.len() {
            return None;
        }

        if node_type == TYPE_MEDIA && sub_type == SUBTYPE_FILE_PATH {
            let payload = &bytes[offset + 4..offset + node_len];
            return decode_ucs2(payload);
        }
        if node_type == TYPE_END {
            break;
        }
        offset += node_len;
    }

    None
}

pub fn paths_equal(left: &str, right: &str) -> bool {
    let mut left = left.chars();
    let mut right = right.chars();

    loop {
        match (left.next(), right.next()) {
            (None, None) => return true,
            (Some(a), Some(b)) => {
                let a = normalize_separator(a).to_ascii_lowercase();
                let b = normalize_separator(b).to_ascii_lowercase();
                if a != b {
                    return false;
                }
            }
            _ => return false,
        }
    }
}

fn normalize_separator(ch: char) -> char {
    if ch == '/' { '\\' } else { ch }
}

fn decode_ucs2(bytes: &[u8]) -> Option<String> {
    if !bytes.len().is_multiple_of(2) {
        return None;
    }

    let mut units = alloc::vec::Vec::with_capacity(bytes.len() / 2);
    for chunk in bytes.as_chunks::<2>().0 {
        let unit = u16::from_le_bytes(*chunk);
        if unit == 0 {
            break;
        }
        units.push(unit);
    }

    if units.is_empty() {
        return None;
    }

    Some(String::from_utf16_lossy(&units).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    fn file_path_node(path: &str) -> Vec<u8> {
        let utf16: Vec<u16> = path.encode_utf16().chain(core::iter::once(0)).collect();
        let len = 4 + utf16.len() * 2;
        let mut node = vec![TYPE_MEDIA, SUBTYPE_FILE_PATH, len as u8, (len >> 8) as u8];
        for unit in utf16 {
            node.extend_from_slice(&unit.to_le_bytes());
        }
        node
    }

    fn end_node() -> Vec<u8> {
        vec![TYPE_END, SUBTYPE_END_ENTIRE, 4, 0]
    }

    #[test]
    fn extracts_a_file_path() {
        let mut bytes = vec![0x01, 0x01, 6, 0, 0, 0];
        bytes.extend_from_slice(&file_path_node("\\EFI\\BOOT\\BOOTX64.EFI"));
        bytes.extend_from_slice(&end_node());
        assert!(is_valid(&bytes));
        assert_eq!(
            file_path(&bytes).as_deref(),
            Some("\\EFI\\BOOT\\BOOTX64.EFI")
        );
    }

    #[test]
    fn compares_paths_case_insensitively() {
        assert!(paths_equal(
            "\\EFI\\Microsoft\\Boot\\bootmgfw.efi",
            "/efi/microsoft/boot/BOOTMGFW.EFI"
        ));
        assert!(!paths_equal("\\EFI\\a.efi", "\\EFI\\b.efi"));
    }

    #[test]
    fn rejects_truncated_paths() {
        assert!(!is_valid(&[0x04, 0x04, 8, 0, 1, 2]));
    }

    #[test]
    fn ignores_device_paths_without_a_file() {
        let bytes = vec![
            0x05, 0x01, 0x09, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x7f, 0xff, 0x04, 0x00,
        ];
        assert!(is_valid(&bytes));
        assert_eq!(file_path(&bytes), None);
    }
}
