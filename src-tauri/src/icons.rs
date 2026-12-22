use windows::Graphics::Imaging::{BitmapAlphaMode, BitmapEncoder, BitmapPixelFormat};
use windows::Security::Cryptography::CryptographicBuffer;
use windows::Storage::Streams::{Buffer, InMemoryRandomAccessStream, InputStreamOptions};
use windows::Win32::Foundation::SIZE;
use windows::Win32::Graphics::Gdi::{
    BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, DeleteObject, GetDC, GetDIBits, ReleaseDC,
};
use windows::Win32::UI::Shell::{IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_ICONONLY};
use windows::core::{Error, HSTRING, Result};

const SIDE: i32 = 128;

pub fn read_icon(app_id: &HSTRING) -> Result<String> {
    let mut pixels = icon_pixels(app_id)?;
    unpremultiply(&mut pixels);
    if let Some(tint) = crate::windhawk::icon_tint() {
        crate::tint::apply(&tint, &mut pixels);
    }
    to_png(&pixels)
}

fn icon_pixels(app_id: &HSTRING) -> Result<Vec<u8>> {
    let path = HSTRING::from(format!("shell:AppsFolder\\{app_id}"));
    let mut pixels = vec![0u8; (SIDE * SIDE * 4) as usize];
    let mut info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: SIDE,
            biHeight: -SIDE,
            biPlanes: 1,
            biBitCount: 32,
            ..Default::default()
        },
        ..Default::default()
    };

    unsafe {
        let item: IShellItemImageFactory = SHCreateItemFromParsingName(&path, None)?;
        let bitmap = item.GetImage(SIZE { cx: SIDE, cy: SIDE }, SIIGBF_ICONONLY)?;
        let screen = GetDC(None);
        let rows = GetDIBits(
            screen,
            bitmap,
            0,
            SIDE as u32,
            Some(pixels.as_mut_ptr().cast()),
            &mut info,
            DIB_RGB_COLORS,
        );
        ReleaseDC(None, screen);
        let _ = DeleteObject(bitmap.into());
        if rows == 0 {
            return Err(Error::from_thread());
        }
    }
    Ok(pixels)
}

fn unpremultiply(pixels: &mut [u8]) {
    for p in pixels.chunks_exact_mut(4).filter(|p| p[3] > 0) {
        let alpha = p[3] as u32;
        for c in &mut p[..3] {
            *c = (*c as u32 * 255 / alpha).min(255) as u8;
        }
    }
}

fn to_png(pixels: &[u8]) -> Result<String> {
    let stream = InMemoryRandomAccessStream::new()?;
    let encoder = BitmapEncoder::CreateAsync(BitmapEncoder::PngEncoderId()?, &stream)?.join()?;
    let side = SIDE as u32;
    encoder.SetPixelData(
        BitmapPixelFormat::Bgra8,
        BitmapAlphaMode::Straight,
        side,
        side,
        96.0,
        96.0,
        pixels,
    )?;
    encoder.FlushAsync()?.join()?;

    stream.Seek(0)?;
    let length = stream.Size()? as u32;
    let bytes = stream
        .ReadAsync(&Buffer::Create(length)?, length, InputStreamOptions::None)?
        .join()?;
    let base64 = CryptographicBuffer::EncodeToBase64String(&bytes)?;
    Ok(format!("data:image/png;base64,{base64}"))
}
