//! Pure-Rust binary encoders for Windows `.cur` (static cursor) and `.ani` (animated cursor).

/// A single rendered RGBA cursor frame.
#[derive(Debug, Clone)]
pub struct CursorFrame {
    pub width: u32,
    pub height: u32,
    pub hotspot_x: u16,
    pub hotspot_y: u16,
    /// Top-to-bottom, left-to-right RGBA8 pixels (`width * height * 4` bytes).
    pub rgba: Vec<u8>,
}

impl CursorFrame {
    pub fn new(width: u32, height: u32, hotspot_x: u16, hotspot_y: u16, rgba: Vec<u8>) -> Self {
        assert_eq!(
            rgba.len(),
            (width * height * 4) as usize,
            "RGBA buffer size must equal width * height * 4"
        );
        Self {
            width,
            height,
            hotspot_x,
            hotspot_y,
            rgba,
        }
    }
}

/// Encodes a single `CursorFrame` into a standard Windows `.cur` file (32-bit BGRA DIB + AND mask).
///
/// Windows `LoadCursorFromFileW` natively supports 32-bit alpha-blended DIBs inside `.cur` files.
pub fn encode_cur(frame: &CursorFrame) -> Vec<u8> {
    assert!(
        frame.width >= 1 && frame.width <= 256 && frame.height >= 1 && frame.height <= 256,
        "Cursor dimensions must be between 1 and 256 pixels"
    );

    let w = frame.width;
    let h = frame.height;

    // 1-bit AND mask rows are padded to 32-bit (4-byte) boundaries.
    let and_row_bytes = (w.div_ceil(32)) * 4;
    let and_mask_size = and_row_bytes * h;
    let xor_mask_size = w * h * 4;
    let dib_header_size = 40u32;
    let image_size = dib_header_size + xor_mask_size + and_mask_size;

    let mut out = Vec::with_capacity(6 + 16 + image_size as usize);

    // --- ICONDIR (6 bytes) ---
    out.extend_from_slice(&0u16.to_le_bytes()); // idReserved = 0
    out.extend_from_slice(&2u16.to_le_bytes()); // idType = 2 (.CUR)
    out.extend_from_slice(&1u16.to_le_bytes()); // idCount = 1

    // --- ICONDIRENTRY (16 bytes) ---
    let b_width: u8 = if w == 256 { 0 } else { w as u8 };
    let b_height: u8 = if h == 256 { 0 } else { h as u8 };
    out.push(b_width);
    out.push(b_height);
    out.push(0); // bColorCount
    out.push(0); // bReserved
    out.extend_from_slice(&frame.hotspot_x.to_le_bytes()); // wHotspotX
    out.extend_from_slice(&frame.hotspot_y.to_le_bytes()); // wHotspotY
    out.extend_from_slice(&image_size.to_le_bytes()); // dwBytesInRes
    out.extend_from_slice(&(6u32 + 16u32).to_le_bytes()); // dwImageOffset = 22

    // --- BITMAPINFOHEADER (40 bytes) ---
    out.extend_from_slice(&dib_header_size.to_le_bytes()); // biSize
    out.extend_from_slice(&(w as i32).to_le_bytes()); // biWidth
    out.extend_from_slice(&((h * 2) as i32).to_le_bytes()); // biHeight (XOR + AND)
    out.extend_from_slice(&1u16.to_le_bytes()); // biPlanes
    out.extend_from_slice(&32u16.to_le_bytes()); // biBitCount (32-bit BGRA)
    out.extend_from_slice(&0u32.to_le_bytes()); // biCompression = BI_RGB
    out.extend_from_slice(&(xor_mask_size + and_mask_size).to_le_bytes()); // biSizeImage
    out.extend_from_slice(&0i32.to_le_bytes()); // biXPelsPerMeter
    out.extend_from_slice(&0i32.to_le_bytes()); // biYPelsPerMeter
    out.extend_from_slice(&0u32.to_le_bytes()); // biClrUsed
    out.extend_from_slice(&0u32.to_le_bytes()); // biClrImportant

    // --- XOR mask: bottom-up BGRA pixels ---
    for y in (0..h).rev() {
        let row_start = (y * w * 4) as usize;
        for x in 0..w {
            let idx = row_start + (x * 4) as usize;
            let r = frame.rgba[idx];
            let g = frame.rgba[idx + 1];
            let b = frame.rgba[idx + 2];
            let a = frame.rgba[idx + 3];
            out.push(b);
            out.push(g);
            out.push(r);
            out.push(a);
        }
    }

    // --- AND mask: bottom-up 1-bit transparency fallback (1 = transparent, 0 = opaque) ---
    for y in (0..h).rev() {
        let row_start = (y * w * 4) as usize;
        for byte_idx in 0..and_row_bytes {
            let mut mask_byte = 0u8;
            for bit in 0..8 {
                let x = byte_idx * 8 + bit;
                if x < w {
                    let a = frame.rgba[row_start + (x * 4) as usize + 3];
                    if a == 0 {
                        mask_byte |= 1 << (7 - bit);
                    }
                }
            }
            out.push(mask_byte);
        }
    }

    out
}

/// Encodes multiple `CursorFrame`s into a Windows `.ani` (RIFF ACON) animated cursor file.
///
/// `jiffies_per_frame` is the frame duration in 1/60th of a second (e.g., `3` = 20 FPS, `4` = 15 FPS).
pub fn encode_ani(frames: &[CursorFrame], jiffies_per_frame: u32) -> Vec<u8> {
    assert!(!frames.is_empty(), "ANI cursor must contain at least one frame");

    let cur_frames: Vec<Vec<u8>> = frames.iter().map(encode_cur).collect();

    // Build `LIST` (`fram`) chunk payload containing `icon` subchunks.
    let mut fram_payload = Vec::new();
    fram_payload.extend_from_slice(b"fram");
    for cur in &cur_frames {
        fram_payload.extend_from_slice(b"icon");
        fram_payload.extend_from_slice(&(cur.len() as u32).to_le_bytes());
        fram_payload.extend_from_slice(cur);
        // RIFF chunks are word-aligned (2-byte boundary).
        if cur.len() % 2 != 0 {
            fram_payload.push(0);
        }
    }

    // Build `anih` (ANIHEADER, 36 bytes) payload.
    let num_frames = frames.len() as u32;
    let mut anih = Vec::with_capacity(36);
    anih.extend_from_slice(&36u32.to_le_bytes()); // cbSize
    anih.extend_from_slice(&num_frames.to_le_bytes()); // nFrames
    anih.extend_from_slice(&num_frames.to_le_bytes()); // nSteps
    anih.extend_from_slice(&0u32.to_le_bytes()); // iWidth (0 = use embedded CUR)
    anih.extend_from_slice(&0u32.to_le_bytes()); // iHeight (0 = use embedded CUR)
    anih.extend_from_slice(&0u32.to_le_bytes()); // iBitCount
    anih.extend_from_slice(&1u32.to_le_bytes()); // nPlanes
    anih.extend_from_slice(&jiffies_per_frame.max(1).to_le_bytes()); // iDispRate (1/60s)
    anih.extend_from_slice(&0x1u32.to_le_bytes()); // bfAttributes: AF_ICON (0x1)

    // Assemble RIFF ACON container.
    let riff_payload_size = 4 + (8 + anih.len()) + (8 + fram_payload.len());
    let mut out = Vec::with_capacity(8 + riff_payload_size);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(riff_payload_size as u32).to_le_bytes());
    out.extend_from_slice(b"ACON");

    // `anih` chunk
    out.extend_from_slice(b"anih");
    out.extend_from_slice(&(anih.len() as u32).to_le_bytes());
    out.extend_from_slice(&anih);

    // `LIST` (`fram`) chunk
    out.extend_from_slice(b"LIST");
    out.extend_from_slice(&(fram_payload.len() as u32).to_le_bytes());
    out.extend_from_slice(&fram_payload);

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cur_header_and_size_are_valid() {
        let rgba = vec![255u8; 32 * 32 * 4];
        let frame = CursorFrame::new(32, 32, 4, 5, rgba);
        let cur = encode_cur(&frame);

        // ICONDIR
        assert_eq!(&cur[0..2], &0u16.to_le_bytes());
        assert_eq!(&cur[2..4], &2u16.to_le_bytes()); // type = CUR
        assert_eq!(&cur[4..6], &1u16.to_le_bytes()); // count = 1

        // ICONDIRENTRY
        assert_eq!(cur[6], 32);
        assert_eq!(cur[7], 32);
        assert_eq!(&cur[10..12], &4u16.to_le_bytes()); // hotspot X
        assert_eq!(&cur[12..14], &5u16.to_le_bytes()); // hotspot Y

        let expected_image_size = 40 + (32 * 32 * 4) + (4 * 32);
        assert_eq!(&cur[14..18], &(expected_image_size as u32).to_le_bytes());
        assert_eq!(cur.len(), 22 + expected_image_size);
    }

    #[test]
    fn ani_riff_structure_is_valid() {
        let f1 = CursorFrame::new(32, 32, 0, 0, vec![0u8; 32 * 32 * 4]);
        let f2 = CursorFrame::new(32, 32, 0, 0, vec![255u8; 32 * 32 * 4]);
        let ani = encode_ani(&[f1, f2], 4);

        assert_eq!(&ani[0..4], b"RIFF");
        let riff_size = u32::from_le_bytes(ani[4..8].try_into().unwrap()) as usize;
        assert_eq!(riff_size + 8, ani.len());
        assert_eq!(&ani[8..12], b"ACON");
        assert_eq!(&ani[12..16], b"anih");
        assert_eq!(&ani[16..20], &36u32.to_le_bytes());
    }
}
