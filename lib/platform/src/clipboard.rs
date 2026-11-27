use objc2::ClassType;
use objc2_app_kit::{
    NSBitmapImageFileType, NSBitmapImageRep, NSPasteboard, NSPasteboardTypePNG,
    NSPasteboardTypeTIFF,
};
use objc2_foundation::{NSArray, NSDictionary, NSURL};
use std::path::{Path, PathBuf};

#[derive(Debug, PartialEq)]
pub enum ClipboardImage {
    Path(PathBuf),
    Png(Vec<u8>),
}

pub fn attachment(image: ClipboardImage, directory: &Path) -> std::io::Result<PathBuf> {
    let path = match image {
        ClipboardImage::Path(path) => path,
        ClipboardImage::Png(bytes) => {
            use std::io::Write;
            std::fs::create_dir_all(directory)?;
            let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default().as_nanos();
            let path = directory.join(format!("clipboard-{}-{stamp}.png", std::process::id()));
            let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(&path)?;
            if let Err(error) = file.write_all(&bytes) {
                drop(file);
                let _ = std::fs::remove_file(&path);
                return Err(error);
            }
            path
        }
    };
    Ok(path)
}

pub fn read_clipboard_image() -> Option<ClipboardImage> {
    let board: Option<objc2::rc::Retained<NSPasteboard>> =
        unsafe { objc2::msg_send![NSPasteboard::class(), generalPasteboard] };
    let board = board?;
    read_image(&board)
}

fn supported_extension(extension: &str) -> bool {
    ["png", "jpg", "jpeg", "gif", "webp", "heic", "bmp", "tiff"]
        .contains(&extension.to_lowercase().as_str())
}

pub fn read_image(pasteboard: &NSPasteboard) -> Option<ClipboardImage> {
    let classes = NSArray::from_slice(&[NSURL::class()]);
    let objects = unsafe { pasteboard.readObjectsForClasses_options(&classes, None) };
    if let Some(objects) = objects {
        for object in &objects {
            let Some(url) = object.downcast_ref::<NSURL>() else {
                continue;
            };
            let extension = url
                .pathExtension()
                .map(|value| value.to_string())
                .unwrap_or_default();
            if url.isFileURL() && supported_extension(&extension) {
                return url
                    .path()
                    .map(|path| ClipboardImage::Path(PathBuf::from(path.to_string())));
            }
        }
    }
    if let Some(data) = pasteboard.dataForType(unsafe { NSPasteboardTypePNG }) {
        return Some(ClipboardImage::Png(data.to_vec()));
    }
    let tiff = pasteboard.dataForType(unsafe { NSPasteboardTypeTIFF })?;
    tiff_to_png(&tiff).map(ClipboardImage::Png)
}

fn tiff_to_png(tiff: &objc2_foundation::NSData) -> Option<Vec<u8>> {
    let bitmap = NSBitmapImageRep::imageRepWithData(tiff)?;
    let png = unsafe {
        bitmap.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new())
    }?;
    Some(png.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;
    use objc2_foundation::{ns_string, NSData};

    #[test]
    fn uses_the_original_eight_file_extensions() {
        for extension in ["png", "JPG", "jpeg", "GIF", "webp", "HEIC", "bmp", "tiff"] {
            assert!(supported_extension(extension));
        }
        for extension in ["tif", "svg", "pdf", "", "txt"] {
            assert!(!supported_extension(extension));
        }
    }

    #[test]
    #[ignore = "requires access to the macOS pasteboard service, denied by this sandbox"]
    fn file_urls_precede_png_and_png_bytes_are_preserved() {
        let board = NSPasteboard::pasteboardWithUniqueName();
        let bytes = NSData::with_bytes(&[1, 2, 3]);
        assert!(board.setData_forType(Some(&bytes), unsafe { NSPasteboardTypePNG }));
        assert_eq!(read_image(&board), Some(ClipboardImage::Png(vec![1, 2, 3])));
        assert!(board.setString_forType(
            ns_string!("file:///tmp/Photo.HEIC"),
            ns_string!("public.file-url")
        ));
        assert_eq!(
            read_image(&board),
            Some(ClipboardImage::Path(PathBuf::from("/tmp/Photo.HEIC")))
        );
        board.clearContents();
        assert_eq!(read_image(&board), None);
    }

    #[test]
    fn tiff_is_converted_to_png_and_invalid_tiff_returns_none() {
        let mut png = std::io::Cursor::new(Vec::new());
        image::DynamicImage::new_rgba8(2, 3)
            .write_to(&mut png, image::ImageFormat::Png)
            .unwrap();
        let data = NSData::with_bytes(png.get_ref());
        let bitmap = NSBitmapImageRep::imageRepWithData(&data).unwrap();
        let tiff = unsafe {
            bitmap.representationUsingType_properties(
                NSBitmapImageFileType::TIFF,
                &NSDictionary::new(),
            )
        }
        .unwrap();
        let bytes = tiff_to_png(&tiff).expect("expected PNG bytes");
        let decoded = image::load_from_memory_with_format(&bytes, image::ImageFormat::Png).unwrap();
        assert_eq!((decoded.width(), decoded.height()), (2, 3));
        let invalid = NSData::with_bytes(&[1, 2, 3]);
        assert_eq!(tiff_to_png(&invalid), None);
    }
}
