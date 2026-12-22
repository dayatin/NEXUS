//! Tests for pure-safe image header parsing and `EC-08` pixel-flood bounds (`S4-P4.2-01`).

use nexus_kernel::NexusErrorCode;
use nexus_media::{MediaLimits, parse_image_header};

#[test]
fn parses_png_gif_bmp_jpeg_and_webp_headers_safely() {
    let lim = MediaLimits::default();

    // PNG 640x480
    let mut png = vec![0u8; 24];
    png[0..8].copy_from_slice(b"\x89PNG\r\n\x1a\n");
    png[12..16].copy_from_slice(b"IHDR");
    png[16..20].copy_from_slice(&640u32.to_be_bytes());
    png[20..24].copy_from_slice(&480u32.to_be_bytes());
    let p = parse_image_header(&png, &lim).expect("png");
    assert_eq!(
        (p.format.as_str(), p.width, p.height, p.safe_for_decode),
        ("png", 640, 480, true)
    );

    // GIF89a 320x200
    let mut gif = *b"GIF89a\x40\x01\xC8\x00";
    let g = parse_image_header(&gif, &lim).expect("gif");
    assert_eq!((g.format.as_str(), g.width, g.height), ("gif", 320, 200));

    // BMP BITMAPINFOHEADER 800x-600 (top-down negative height)
    let mut bmp = vec![0u8; 26];
    bmp[0..2].copy_from_slice(b"BM");
    bmp[14..18].copy_from_slice(&40u32.to_le_bytes());
    bmp[18..22].copy_from_slice(&800i32.to_le_bytes());
    bmp[22..26].copy_from_slice(&(-600i32).to_le_bytes());
    let b = parse_image_header(&bmp, &lim).expect("bmp");
    assert_eq!((b.format.as_str(), b.width, b.height), ("bmp", 800, 600));

    // JPEG SOI + APP0 + SOF0 (1024x768)
    let jpeg: Vec<u8> = vec![
        0xFF, 0xD8, // SOI
        0xFF, 0xE0, 0x00, 0x04, 0x00, 0x00, // APP0 len=4
        0xFF, 0xC0, 0x00, 0x0B, 0x08, // SOF0 len=11 precision=8
        0x03, 0x00, // height=768
        0x04, 0x00, // width=1024
        0x03, 0x01, 0x02, 0x03,
    ];
    let j = parse_image_header(&jpeg, &lim).expect("jpeg");
    assert_eq!((j.format.as_str(), j.width, j.height), ("jpeg", 1024, 768));

    // WebP VP8X (1920x1080)
    let mut webp = vec![0u8; 30];
    webp[0..4].copy_from_slice(b"RIFF");
    webp[8..16].copy_from_slice(b"WEBPVP8X");
    let w_minus1 = 1919u32.to_le_bytes();
    let h_minus1 = 1079u32.to_le_bytes();
    webp[24..27].copy_from_slice(&w_minus1[0..3]);
    webp[27..30].copy_from_slice(&h_minus1[0..3]);
    let w = parse_image_header(&webp, &lim).expect("webp");
    assert_eq!((w.format.as_str(), w.width, w.height), ("webp", 1920, 1080));

    // Pixel-flood bomb flagged unsafe without crashing or allocating pixels
    png[16..20].copy_from_slice(&20_000u32.to_be_bytes());
    png[20..24].copy_from_slice(&20_000u32.to_be_bytes());
    let bomb = parse_image_header(&png, &lim).expect("bomb header parsed");
    assert!(!bomb.safe_for_decode);
    assert!(bomb.warning.is_some());

    // Truncated/corrupt rejected cleanly
    gif[0] = b'X';
    assert_eq!(
        parse_image_header(&gif, &lim).unwrap_err().code,
        NexusErrorCode::CorruptData
    );
    assert_eq!(
        parse_image_header(&[0xFF, 0xD8, 0xFF, 0xC0], &lim)
            .unwrap_err()
            .code,
        NexusErrorCode::CorruptData
    );
}
