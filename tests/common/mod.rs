use image::GenericImageView;
use std::fs;
/// Common test utilities for imgresizer tests
use std::path::Path;
use tempfile::TempDir;

/// Create a simple test image with specified dimensions
pub fn create_test_image(path: &Path, width: u32, height: u32) -> std::io::Result<()> {
    let img = image::RgbImage::new(width, height);
    let dynamic_img = image::DynamicImage::ImageRgb8(img);
    dynamic_img
        .save(path)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))
}

/// Create a test image with specific pattern for visual verification
pub fn create_test_image_with_pattern(path: &Path, width: u32, height: u32) -> std::io::Result<()> {
    let mut img = image::RgbImage::new(width, height);

    // Create a simple checkerboard pattern
    for (x, y, pixel) in img.enumerate_pixels_mut() {
        let checker = (x / 32 + y / 32) % 2;
        if checker == 0 {
            *pixel = image::Rgb([255, 255, 255]); // White
        } else {
            *pixel = image::Rgb([0, 0, 0]); // Black
        }
    }

    let dynamic_img = image::DynamicImage::ImageRgb8(img);
    dynamic_img
        .save(path)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))
}

/// Create multiple test images in a directory
pub fn create_test_images_in_dir(
    dir: &Path,
    count: usize,
    base_name: &str,
) -> std::io::Result<Vec<std::path::PathBuf>> {
    let mut paths = Vec::new();

    for i in 0..count {
        let filename = format!("{}_{}.png", base_name, i);
        let path = dir.join(filename);
        create_test_image(&path, 100 + (i as u32 * 50), 100 + (i as u32 * 50))?;
        paths.push(path);
    }

    Ok(paths)
}

/// Verify that an image has expected dimensions
pub fn verify_image_dimensions(path: &Path, expected_width: u32, expected_height: u32) -> bool {
    if let Ok(img) = image::open(path) {
        let (width, height) = img.dimensions();
        width == expected_width && height == expected_height
    } else {
        false
    }
}

/// Get file size in bytes
pub fn get_file_size(path: &Path) -> std::io::Result<u64> {
    let metadata = fs::metadata(path)?;
    Ok(metadata.len())
}

/// Create a temporary directory with test images
pub struct TestImageDirectory {
    pub temp_dir: TempDir,
    pub image_paths: Vec<std::path::PathBuf>,
}

impl TestImageDirectory {
    pub fn new(image_count: usize) -> std::io::Result<Self> {
        let temp_dir = TempDir::new()?;
        let image_paths = create_test_images_in_dir(temp_dir.path(), image_count, "test_image")?;

        Ok(TestImageDirectory {
            temp_dir,
            image_paths,
        })
    }

    pub fn path(&self) -> &Path {
        self.temp_dir.path()
    }
}

/// Macro for asserting error types
#[macro_export]
macro_rules! assert_error_type {
    ($result:expr, $error_type:pat) => {
        match $result {
            Err($error_type) => {}
            Err(other) => panic!(
                "Expected error type {:?}, got {:?}",
                stringify!($error_type),
                other
            ),
            Ok(val) => panic!("Expected error, got Ok({:?})", val),
        }
    };
}

/// Compare two images for similarity (basic pixel comparison)
pub fn images_are_similar(path1: &Path, path2: &Path, tolerance: u8) -> bool {
    let img1 = match image::open(path1) {
        Ok(img) => img.to_rgb8(),
        Err(_) => return false,
    };

    let img2 = match image::open(path2) {
        Ok(img) => img.to_rgb8(),
        Err(_) => return false,
    };

    if img1.dimensions() != img2.dimensions() {
        return false;
    }

    for (pixel1, pixel2) in img1.pixels().zip(img2.pixels()) {
        for (c1, c2) in pixel1.0.iter().zip(pixel2.0.iter()) {
            if c1.abs_diff(*c2) > tolerance {
                return false;
            }
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_test_image() {
        let temp_dir = TempDir::new().unwrap();
        let image_path = temp_dir.path().join("test.png");

        create_test_image(&image_path, 100, 200).unwrap();

        assert!(image_path.exists());
        assert!(verify_image_dimensions(&image_path, 100, 200));
    }

    #[test]
    fn test_create_test_images_in_dir() {
        let temp_dir = TempDir::new().unwrap();

        let paths = create_test_images_in_dir(temp_dir.path(), 3, "test").unwrap();

        assert_eq!(paths.len(), 3);
        for path in paths {
            assert!(path.exists());
        }
    }

    #[test]
    fn test_test_image_directory() {
        let test_dir = TestImageDirectory::new(5).unwrap();

        assert_eq!(test_dir.image_paths.len(), 5);
        for path in &test_dir.image_paths {
            assert!(path.exists());
        }
    }

    #[test]
    fn test_verify_image_dimensions() {
        let temp_dir = TempDir::new().unwrap();
        let image_path = temp_dir.path().join("test.png");

        create_test_image(&image_path, 150, 250).unwrap();

        assert!(verify_image_dimensions(&image_path, 150, 250));
        assert!(!verify_image_dimensions(&image_path, 100, 200));
    }

    #[test]
    fn test_get_file_size() {
        let temp_dir = TempDir::new().unwrap();
        let image_path = temp_dir.path().join("test.png");

        create_test_image(&image_path, 100, 100).unwrap();

        let size = get_file_size(&image_path).unwrap();
        assert!(size > 0);
    }
}
