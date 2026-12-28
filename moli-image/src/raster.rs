use std::io::{BufReader, Cursor};

use image::{ImageFormat, ImageReader, Limits};

use crate::{
    JpegDecodeError, MAX_DECODED_RGBA_BYTES, MAX_ENCODED_IMAGE_BYTES, PngDecodeError, RgbaImage,
    RgbaImageError, decode_jpeg, decode_png, jpeg::jpeg_dimensions, png::png_dimensions,
};

/// Static raster formats admitted by the HTML image pipeline.
///
/// GIF and WebP are decoded to their first composited frame. Moli has no
/// animation timeline/compositor, so later frames deliberately remain outside
/// this codec contract.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RasterImageFormat {
    Png,
    Jpeg,
    Gif,
    WebP,
}

impl RasterImageFormat {
    fn from_image_format(format: ImageFormat) -> Option<Self> {
        match format {
            ImageFormat::Png => Some(Self::Png),
            ImageFormat::Jpeg => Some(Self::Jpeg),
            ImageFormat::Gif => Some(Self::Gif),
            ImageFormat::WebP => Some(Self::WebP),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RasterImageMetadata {
    pub format: RasterImageFormat,
    pub width: u32,
    pub height: u32,
}

impl RasterImageMetadata {
    /// Returns the validated RGBA8 allocation required by this image.
    pub fn decoded_byte_len(self) -> usize {
        crate::rgba::checked_rgba_len(self.width, self.height)
            .expect("raster metadata is validated before construction")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecodedRasterImage {
    pub metadata: RasterImageMetadata,
    pub image: RgbaImage,
}

#[derive(Debug, thiserror::Error)]
pub enum RasterDecodeError {
    #[error("encoded image contains {actual} bytes, exceeding the {max}-byte input budget")]
    EncodedBufferBudgetExceeded { actual: usize, max: usize },
    #[error("image format could not be identified")]
    UnknownFormat,
    #[error("image format {0:?} is not supported")]
    UnsupportedFormat(ImageFormat),
    #[error("image metadata could not be decoded: {0}")]
    Metadata(#[source] image::ImageError),
    #[error("PNG image could not be decoded: {0}")]
    Png(#[from] PngDecodeError),
    #[error("JPEG image could not be decoded: {0}")]
    Jpeg(#[from] JpegDecodeError),
    #[error("{format:?} image could not be decoded: {source}")]
    Image {
        format: RasterImageFormat,
        #[source]
        source: image::ImageError,
    },
    #[error(
        "decoded image dimensions {actual_width}x{actual_height} do not match probed metadata {expected_width}x{expected_height}"
    )]
    MetadataMismatch {
        expected_width: u32,
        expected_height: u32,
        actual_width: u32,
        actual_height: u32,
    },
    #[error(transparent)]
    InvalidOutput(#[from] RgbaImageError),
}

pub fn probe_raster_image(bytes: &[u8]) -> Result<RasterImageMetadata, RasterDecodeError> {
    check_encoded_budget(bytes)?;
    let format = image::guess_format(bytes).map_err(|_| RasterDecodeError::UnknownFormat)?;
    let admitted = RasterImageFormat::from_image_format(format)
        .ok_or(RasterDecodeError::UnsupportedFormat(format))?;
    let colorless = (admitted == RasterImageFormat::Gif).then(|| colorless_gif_size(bytes)).flatten();
    let (width, height) = match admitted {
        RasterImageFormat::Gif if colorless.is_some() => colorless.unwrap_or_default(),
        RasterImageFormat::Png => png_dimensions(bytes)?,
        RasterImageFormat::Jpeg => jpeg_dimensions(bytes)?,
        RasterImageFormat::Gif | RasterImageFormat::WebP => {
            let mut reader = ImageReader::with_format(BufReader::new(Cursor::new(bytes)), format);
            reader.limits(decode_limits());
            reader
                .into_dimensions()
                .map_err(RasterDecodeError::Metadata)?
        }
    };
    crate::rgba::checked_rgba_len(width, height)?;
    Ok(RasterImageMetadata {
        format: admitted,
        width,
        height,
    })
}

/// Reads encoded raster dimensions without allocating or decoding an RGBA surface.
///
/// The decoder only parses enough format metadata to determine width and
/// height. Call [`decode_raster_image`] only when a consumer explicitly needs
/// pixels.
pub fn raster_image_dimensions(bytes: &[u8]) -> Result<(u32, u32), RasterDecodeError> {
    let metadata = probe_raster_image(bytes)?;
    Ok((metadata.width, metadata.height))
}

pub fn decode_raster_image(bytes: &[u8]) -> Result<DecodedRasterImage, RasterDecodeError> {
    let metadata = probe_raster_image(bytes)?;
    decode_raster_image_with_metadata(bytes, metadata)
}

/// Decodes pixels after a caller has already probed the same immutable byte
/// buffer. This lets resource owners reserve aggregate decoded-byte budget
/// before allocating RGBA without parsing metadata a second time.
pub fn decode_raster_image_with_metadata(
    bytes: &[u8],
    metadata: RasterImageMetadata,
) -> Result<DecodedRasterImage, RasterDecodeError> {
    check_encoded_budget(bytes)?;
    let image = match metadata.format {
        RasterImageFormat::Png => decode_png(bytes)?,
        RasterImageFormat::Jpeg => decode_jpeg(bytes)?,
        RasterImageFormat::Gif if colorless_gif_size(bytes).is_some() => {
            RgbaImage::try_new(metadata.width, metadata.height, vec![0; metadata.decoded_byte_len()])?
        }
        format @ (RasterImageFormat::Gif | RasterImageFormat::WebP) => {
            let image_format = match format {
                RasterImageFormat::Gif => ImageFormat::Gif,
                RasterImageFormat::WebP => ImageFormat::WebP,
                RasterImageFormat::Png | RasterImageFormat::Jpeg => unreachable!(),
            };
            let mut reader =
                ImageReader::with_format(BufReader::new(Cursor::new(bytes)), image_format);
            reader.limits(decode_limits());
            let decoded = reader
                .decode()
                .map_err(|source| RasterDecodeError::Image { format, source })?;
            let rgba = decoded.into_rgba8();
            RgbaImage::try_new(rgba.width(), rgba.height(), rgba.into_raw())?
        }
    };
    if (image.width, image.height) != (metadata.width, metadata.height) {
        return Err(RasterDecodeError::MetadataMismatch {
            expected_width: metadata.width,
            expected_height: metadata.height,
            actual_width: image.width,
            actual_height: image.height,
        });
    }
    Ok(DecodedRasterImage { metadata, image })
}

/// 首帧没有任何颜色表的 GIF 的画布尺寸；其他 GIF 返回 None。
///
/// 网页常用这种 1×1 图片占位。Chrome 只要读到完整的首帧描述就算加载成功，画面全透明，
/// 像素数据缺失也不算错；解码库会直接报错，所以单独处理。
fn colorless_gif_size(bytes: &[u8]) -> Option<(u32, u32)> {
    let word = |at: usize| Some(u32::from(u16::from_le_bytes([*bytes.get(at)?, *bytes.get(at + 1)?])));
    if !bytes.starts_with(b"GIF8") || bytes.get(10)? & 0x80 != 0 {
        return None;
    }
    let size = (word(6)?, word(8)?);
    let mut at = 13;
    loop {
        match *bytes.get(at)? {
            // 扩展块：标签之后是若干带长度的子块，以零长度结束。
            0x21 => {
                at += 2;
                loop {
                    let length = usize::from(*bytes.get(at)?);
                    at += 1 + length;
                    if length == 0 {
                        break;
                    }
                }
            }
            // 首帧描述：最后一字节的最高位表示带有局部颜色表。
            0x2c => return (bytes.get(at + 9)? & 0x80 == 0 && size.0 > 0 && size.1 > 0).then_some(size),
            _ => return None,
        }
    }
}

fn check_encoded_budget(bytes: &[u8]) -> Result<(), RasterDecodeError> {
    if bytes.len() > MAX_ENCODED_IMAGE_BYTES {
        return Err(RasterDecodeError::EncodedBufferBudgetExceeded {
            actual: bytes.len(),
            max: MAX_ENCODED_IMAGE_BYTES,
        });
    }
    Ok(())
}

fn decode_limits() -> Limits {
    let mut limits = Limits::default();
    limits.max_alloc = Some(MAX_DECODED_RGBA_BYTES as u64);
    limits
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{PngEncodeOptions, encode_jpeg, encode_png_with_options};

    fn sample() -> RgbaImage {
        RgbaImage::try_new(
            2,
            2,
            vec![
                255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 128,
            ],
        )
        .unwrap()
    }

    #[test]
    fn probes_and_decodes_png_through_the_common_resource_contract() {
        let encoded = encode_png_with_options(&sample(), PngEncodeOptions::default()).unwrap();
        assert_eq!(
            probe_raster_image(&encoded.bytes).unwrap(),
            RasterImageMetadata {
                format: RasterImageFormat::Png,
                width: 2,
                height: 2,
            }
        );
        assert_eq!(raster_image_dimensions(&encoded.bytes).unwrap(), (2, 2));
        assert_eq!(decode_raster_image(&encoded.bytes).unwrap().image, sample());
    }

    #[test]
    fn dimension_probe_does_not_require_or_decode_the_png_pixel_payload() {
        let encoded = encode_png_with_options(&sample(), PngEncodeOptions::default()).unwrap();
        // Keep valid structural metadata but corrupt the compressed IDAT
        // payload. A metadata probe must not inflate those pixels.
        let mut header_only = encoded.bytes.clone();
        let idat = header_only
            .windows(4)
            .position(|window| window == b"IDAT")
            .expect("encoded PNG has an IDAT chunk");
        header_only[idat + 4] ^= 0xff;

        assert_eq!(raster_image_dimensions(&header_only).unwrap(), (2, 2));
        assert!(decode_raster_image(&header_only).is_err());
    }

    #[test]
    fn rejects_non_image_and_unadmitted_raster_formats() {
        assert!(matches!(
            probe_raster_image(b"not an image"),
            Err(RasterDecodeError::UnknownFormat)
        ));
        // Minimal BMP signature is enough for format identification; the
        // browser resource contract intentionally admits only its named set.
        assert!(matches!(
            probe_raster_image(b"BM\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            Err(RasterDecodeError::UnsupportedFormat(ImageFormat::Bmp))
        ));
    }

    #[test]
    fn common_contract_admits_jpeg_gif_and_webp_pixels() {
        let jpeg = encode_jpeg(&sample(), 90).unwrap();
        assert_eq!(
            probe_raster_image(&jpeg.bytes).unwrap(),
            RasterImageMetadata {
                format: RasterImageFormat::Jpeg,
                width: 2,
                height: 2,
            }
        );
        let decoded_jpeg = decode_raster_image(&jpeg.bytes).unwrap();
        assert_eq!(
            (decoded_jpeg.image.width, decoded_jpeg.image.height),
            (2, 2)
        );

        let gif = b"GIF89a\x01\0\x01\0\x80\0\0\0\0\0\xff\xff\xff!\xf9\x04\x01\0\0\0\0,\0\0\0\0\x01\0\x01\0\0\x02\x02D\x01\0;";
        assert_eq!(
            probe_raster_image(gif).unwrap(),
            RasterImageMetadata {
                format: RasterImageFormat::Gif,
                width: 1,
                height: 1,
            }
        );
        let decoded_gif = decode_raster_image(gif).unwrap();
        assert_eq!((decoded_gif.image.width, decoded_gif.image.height), (1, 1));

        let mut webp = Vec::new();
        image::codecs::webp::WebPEncoder::new_lossless(&mut webp)
            .encode(sample().as_ref(), 2, 2, image::ExtendedColorType::Rgba8)
            .unwrap();
        assert_eq!(
            probe_raster_image(&webp).unwrap(),
            RasterImageMetadata {
                format: RasterImageFormat::WebP,
                width: 2,
                height: 2,
            }
        );
        assert_eq!(decode_raster_image(&webp).unwrap().image, sample());
    }

    /// 期望取自 Chrome 159：没有颜色表也算加载成功且全透明，首帧描述不完整才失败。
    #[test]
    fn gif_without_color_table_decodes_to_transparent_pixels() {
        let placeholder = b"GIF89a\x01\0\x01\0\0\0\0!\xf9\x04\x01\x0a\0\x01\0,\0\0\0\0\x01\0\x01\0\0\x02\x02L\x01\0;";
        let without_pixels = b"GIF89a\x01\0\x01\0\0\0\0,\0\0\0\0\x01\0\x01\0\0";
        for bytes in [&placeholder[..], &without_pixels[..]] {
            assert_eq!(raster_image_dimensions(bytes).unwrap(), (1, 1));
            assert_eq!(decode_raster_image(bytes).unwrap().image, RgbaImage::try_new(1, 1, vec![0; 4]).unwrap());
        }
        for bytes in [&without_pixels[..14], &without_pixels[..13], &without_pixels[..8]] {
            assert!(decode_raster_image(bytes).is_err());
        }
    }
}
