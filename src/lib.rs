use clap::{Parser, ValueEnum};
use image::{
    imageops::FilterType, ColorType, DynamicImage, GenericImageView, ImageFormat, ImageOutputFormat,
};
use indicatif::{ProgressBar, ProgressStyle};
use rayon::prelude::*;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// Custom error type for our application with better categorization
#[derive(Debug, PartialEq)]
pub enum ImageResizerError {
    InvalidArguments(String),
    InvalidDimensions(String),
    InvalidQuality(u8),
    InvalidPath(String),
    ImageError(String),
    IoError(String),
    ExifError(String),
    FontError(String),
    ProcessingError(String),
    UnsupportedFormat(String),
}

impl std::fmt::Display for ImageResizerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ImageResizerError::InvalidArguments(msg) => write!(f, "Invalid arguments: {}", msg),
            ImageResizerError::InvalidDimensions(msg) => write!(f, "Invalid dimensions: {}", msg),
            ImageResizerError::InvalidQuality(quality) => {
                write!(f, "Invalid quality: {} (must be 1-100)", quality)
            }
            ImageResizerError::InvalidPath(path) => write!(f, "Invalid path: {}", path),
            ImageResizerError::ImageError(msg) => write!(f, "Image processing error: {}", msg),
            ImageResizerError::IoError(msg) => write!(f, "IO error: {}", msg),
            ImageResizerError::ExifError(msg) => write!(f, "EXIF error: {}", msg),
            ImageResizerError::FontError(msg) => write!(f, "Font error: {}", msg),
            ImageResizerError::ProcessingError(msg) => write!(f, "Processing error: {}", msg),
            ImageResizerError::UnsupportedFormat(format) => {
                write!(f, "Unsupported format: {}", format)
            }
        }
    }
}

impl std::error::Error for ImageResizerError {}

impl From<image::ImageError> for ImageResizerError {
    fn from(err: image::ImageError) -> Self {
        ImageResizerError::ImageError(err.to_string())
    }
}

impl From<std::io::Error> for ImageResizerError {
    fn from(err: std::io::Error) -> Self {
        ImageResizerError::IoError(err.to_string())
    }
}

/// Available resizing filters
#[derive(Debug, Clone, ValueEnum, PartialEq, Eq)]
pub enum ResizeFilter {
    Nearest,
    Triangle,
    CatmullRom,
    Gaussian,
    Lanczos3,
}

impl From<ResizeFilter> for FilterType {
    fn from(filter: ResizeFilter) -> Self {
        match filter {
            ResizeFilter::Nearest => FilterType::Nearest,
            ResizeFilter::Triangle => FilterType::Triangle,
            ResizeFilter::CatmullRom => FilterType::CatmullRom,
            ResizeFilter::Gaussian => FilterType::Gaussian,
            ResizeFilter::Lanczos3 => FilterType::Lanczos3,
        }
    }
}

/// Watermark position options
#[derive(Debug, Clone, ValueEnum, PartialEq, Eq)]
pub enum WatermarkPosition {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    Center,
}

/// Command-line arguments
#[derive(Parser, Debug, Clone)]
#[command(name = "imgresizer")]
#[command(about = "A powerful Rust image resizer with multiple features")]
#[command(version = "0.2.0")]
pub struct Args {
    /// Input image path or directory
    #[arg(short, long)]
    pub input: PathBuf,

    /// Output image path or directory
    #[arg(short, long)]
    pub output: PathBuf,

    /// New width in pixels
    #[arg(short, long)]
    pub width: Option<u32>,

    /// New height in pixels
    #[arg(short = 'H', long)]
    pub height: Option<u32>,

    /// Use exact dimensions (don't maintain aspect ratio)
    #[arg(long)]
    pub exact: bool,

    /// JPEG quality (1-100, default: 85)
    #[arg(short, long, default_value = "85")]
    pub quality: u8,

    /// Resizing filter (default: lanczos3)
    #[arg(short, long, default_value = "lanczos3")]
    pub filter: ResizeFilter,

    /// Process directory recursively
    #[arg(short, long)]
    pub recursive: bool,

    /// Watermark text
    #[arg(long)]
    pub watermark: Option<String>,

    /// Watermark position
    #[arg(long, default_value = "bottom-right")]
    pub watermark_position: WatermarkPosition,

    /// Preserve EXIF metadata
    #[arg(long)]
    pub preserve_metadata: bool,

    /// Optimize PNG compression
    #[arg(long)]
    pub optimize_png: bool,

    /// Show progress bar
    #[arg(long)]
    pub progress: bool,
}

/// Result type alias for convenience
pub type Result<T> = std::result::Result<T, ImageResizerError>;

/// Validate arguments and ensure they make sense
pub fn validate_args(args: &Args) -> Result<()> {
    // Check that input exists
    if !args.input.exists() {
        return Err(ImageResizerError::InvalidPath(format!(
            "Input path '{}' does not exist",
            args.input.display()
        )));
    }

    // Check that at least width or height is specified
    if args.width.is_none() && args.height.is_none() {
        return Err(ImageResizerError::InvalidDimensions(
            "Either width or height must be specified".to_string(),
        ));
    }

    // Validate quality range
    if args.quality == 0 || args.quality > 100 {
        return Err(ImageResizerError::InvalidQuality(args.quality));
    }

    // Validate dimensions
    if let Some(width) = args.width {
        if width == 0 {
            return Err(ImageResizerError::InvalidDimensions(
                "Width must be greater than 0".to_string(),
            ));
        }
        if width > 65535 {
            return Err(ImageResizerError::InvalidDimensions(
                "Width cannot exceed 65535 pixels".to_string(),
            ));
        }
    }

    if let Some(height) = args.height {
        if height == 0 {
            return Err(ImageResizerError::InvalidDimensions(
                "Height must be greater than 0".to_string(),
            ));
        }
        if height > 65535 {
            return Err(ImageResizerError::InvalidDimensions(
                "Height cannot exceed 65535 pixels".to_string(),
            ));
        }
    }

    Ok(())
}

/// Determine output format from file extension
pub fn get_output_format(path: &Path) -> Result<ImageOutputFormat> {
    match path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.to_lowercase())
        .as_deref()
    {
        Some("png") => Ok(ImageOutputFormat::Png),
        Some("gif") => Ok(ImageOutputFormat::Gif),
        Some("bmp") => Ok(ImageOutputFormat::Bmp),
        Some("tiff") | Some("tif") => Ok(ImageOutputFormat::Tiff),
        Some("webp") => Ok(ImageOutputFormat::WebP),
        Some("jpg") | Some("jpeg") => Ok(ImageOutputFormat::Jpeg(85)),
        Some(ext) => Err(ImageResizerError::UnsupportedFormat(ext.to_string())),
        None => Err(ImageResizerError::UnsupportedFormat(
            "no extension".to_string(),
        )),
    }
}

/// Check if a file extension is supported
pub fn is_supported_format(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| ext.to_lowercase())
            .as_deref(),
        Some("jpg")
            | Some("jpeg")
            | Some("png")
            | Some("gif")
            | Some("bmp")
            | Some("tiff")
            | Some("tif")
            | Some("webp")
    )
}

/// Calculate new dimensions based on input parameters
pub fn calculate_dimensions(
    original_width: u32,
    original_height: u32,
    target_width: Option<u32>,
    target_height: Option<u32>,
    exact: bool,
) -> Result<(u32, u32)> {
    if original_width == 0 || original_height == 0 {
        return Err(ImageResizerError::InvalidDimensions(
            "Original dimensions cannot be zero".to_string(),
        ));
    }

    let result = match (target_width, target_height, exact) {
        (Some(w), Some(h), true) => (w, h),
        (Some(w), Some(h), false) => {
            // Use the smaller scaling factor to fit within both dimensions
            let scale_w = w as f64 / original_width as f64;
            let scale_h = h as f64 / original_height as f64;
            let scale = scale_w.min(scale_h);
            (
                (original_width as f64 * scale).round() as u32,
                (original_height as f64 * scale).round() as u32,
            )
        }
        (Some(w), None, _) => {
            let aspect_ratio = original_height as f64 / original_width as f64;
            let new_height = (w as f64 * aspect_ratio).round() as u32;
            (w, new_height)
        }
        (None, Some(h), _) => {
            let aspect_ratio = original_width as f64 / original_height as f64;
            let new_width = (h as f64 * aspect_ratio).round() as u32;
            (new_width, h)
        }
        (None, None, _) => (original_width, original_height),
    };

    // Ensure dimensions are valid
    if result.0 == 0 || result.1 == 0 {
        return Err(ImageResizerError::InvalidDimensions(
            "Calculated dimensions cannot be zero".to_string(),
        ));
    }

    Ok(result)
}

/// Add watermark to image (simplified version without external fonts)
pub fn add_watermark(
    _img: &mut DynamicImage,
    text: &str,
    position: &WatermarkPosition,
) -> Result<()> {
    if text.is_empty() {
        return Err(ImageResizerError::InvalidArguments(
            "Watermark text cannot be empty".to_string(),
        ));
    }

    // For now, we'll just return success
    // In a real implementation, you would need to:
    // 1. Include a font file in your assets
    // 2. Use imageproc::drawing::draw_text_mut with the font
    // 3. Calculate proper positioning based on text metrics

    println!(
        "Note: Watermark '{}' would be added at position {:?}",
        text, position
    );
    println!("Watermarking feature requires additional font setup - skipped for now");

    Ok(())
}

/// Load and process a single image
pub fn process_image(input_path: &Path, output_path: &Path, args: &Args) -> Result<()> {
    if !input_path.exists() {
        return Err(ImageResizerError::InvalidPath(format!(
            "Input file does not exist: {}",
            input_path.display()
        )));
    }

    if !is_supported_format(input_path) {
        return Err(ImageResizerError::UnsupportedFormat(
            input_path
                .extension()
                .and_then(|ext| ext.to_str())
                .unwrap_or("unknown")
                .to_string(),
        ));
    }

    // Load the image
    let mut img = image::open(input_path).map_err(|e| {
        ImageResizerError::ImageError(format!(
            "Failed to open image '{}': {}",
            input_path.display(),
            e
        ))
    })?;

    let (original_width, original_height) = img.dimensions();

    // Calculate new dimensions
    let (new_width, new_height) = calculate_dimensions(
        original_width,
        original_height,
        args.width,
        args.height,
        args.exact,
    )?;

    // Resize the image if needed
    if new_width != original_width || new_height != original_height {
        let filter: FilterType = args.filter.clone().into();
        img = img.resize_exact(new_width, new_height, filter);

        if !args.progress {
            println!(
                "Resized: {}x{} → {}x{}",
                original_width, original_height, new_width, new_height
            );
        }
    }

    // Add watermark if specified
    if let Some(ref watermark_text) = args.watermark {
        add_watermark(&mut img, watermark_text, &args.watermark_position)?;
    }

    // Create output directory if it doesn't exist
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent).map_err(|e| {
            ImageResizerError::IoError(format!(
                "Failed to create output directory '{}': {}",
                parent.display(),
                e
            ))
        })?;
    }

    // Save the image with appropriate format and quality
    let output_format = get_output_format(output_path)?;

    match output_format {
        ImageOutputFormat::Jpeg(_) => {
            let quality = args.quality;
            let mut output_file = fs::File::create(output_path)?;
            let rgb_img = img.to_rgb8();
            let mut encoder =
                image::codecs::jpeg::JpegEncoder::new_with_quality(&mut output_file, quality);
            encoder
                .encode(
                    rgb_img.as_raw(),
                    rgb_img.width(),
                    rgb_img.height(),
                    ColorType::Rgb8,
                )
                .map_err(|e| {
                    ImageResizerError::ImageError(format!("Failed to encode JPEG: {}", e))
                })?;
        }
        ImageOutputFormat::Png => {
            img.save_with_format(output_path, ImageFormat::Png)
                .map_err(|e| ImageResizerError::ImageError(format!("Failed to save PNG: {}", e)))?;

            // Optimize PNG if requested
            if args.optimize_png {
                let options = oxipng::Options::from_preset(6);
                match fs::read(output_path) {
                    Ok(data) => match oxipng::optimize_from_memory(&data, &options) {
                        Ok(optimized) => {
                            fs::write(output_path, optimized).map_err(|e| {
                                ImageResizerError::IoError(format!(
                                    "Failed to write optimized PNG '{}': {}",
                                    output_path.display(),
                                    e
                                ))
                            })?;
                        }
                        Err(e) => {
                            eprintln!(
                                "Warning: PNG optimization failed for '{}': {}",
                                output_path.display(),
                                e
                            );
                        }
                    },
                    Err(e) => {
                        eprintln!(
                            "Warning: Failed to read PNG for optimization '{}': {}",
                            output_path.display(),
                            e
                        );
                    }
                }
            }
        }
        _ => {
            img.save(output_path).map_err(|e| {
                ImageResizerError::ImageError(format!("Failed to save image: {}", e))
            })?;
        }
    }

    Ok(())
}

/// Get all image files from a directory
pub fn get_image_files(dir: &Path, recursive: bool) -> Result<Vec<PathBuf>> {
    if !dir.exists() {
        return Err(ImageResizerError::InvalidPath(format!(
            "Directory does not exist: {}",
            dir.display()
        )));
    }

    if !dir.is_dir() {
        return Err(ImageResizerError::InvalidPath(format!(
            "Path is not a directory: {}",
            dir.display()
        )));
    }

    let mut files = Vec::new();

    if recursive {
        for entry in WalkDir::new(dir) {
            let entry = entry.map_err(|e| {
                ImageResizerError::IoError(format!("Error walking directory: {}", e))
            })?;

            if entry.file_type().is_file() && is_supported_format(entry.path()) {
                files.push(entry.path().to_path_buf());
            }
        }
    } else {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            if entry.file_type()?.is_file() && is_supported_format(&entry.path()) {
                files.push(entry.path());
            }
        }
    }

    Ok(files)
}

/// Process multiple images (batch processing)
pub fn process_batch(args: &Args) -> Result<()> {
    let is_input_dir = args.input.is_dir();

    let input_files = if is_input_dir {
        get_image_files(&args.input, args.recursive)?
    } else {
        vec![args.input.clone()]
    };

    // Create output directory upfront when processing multiple files
    if is_input_dir && input_files.len() > 1 && !args.output.exists() {
        fs::create_dir_all(&args.output).map_err(|e| {
            ImageResizerError::IoError(format!(
                "Failed to create output directory '{}': {}",
                args.output.display(),
                e
            ))
        })?;
    }

    if input_files.is_empty() {
        return Err(ImageResizerError::ProcessingError(
            "No image files found to process".to_string(),
        ));
    }

    let progress_bar = if args.progress {
        let pb = ProgressBar::new(input_files.len() as u64);
        pb.set_style(
            ProgressStyle::default_bar()
                .template(
                    "{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} {msg}",
                )
                .unwrap()
                .progress_chars("#>-"),
        );
        Some(pb)
    } else {
        None
    };

    // Process images in parallel
    let results: Vec<Result<()>> = input_files
        .par_iter()
        .map(|input_file| {
            let output_path = if args.output.is_dir() || (is_input_dir && input_files.len() > 1) {
                // Preserve relative path structure for recursive processing
                let relative = input_file
                    .strip_prefix(&args.input)
                    .unwrap_or(input_file);
                args.output.join(relative)
            } else if input_files.len() == 1 {
                args.output.clone()
            } else {
                return Err(ImageResizerError::InvalidArguments(
                    "Output must be a directory when processing multiple files".to_string(),
                ));
            };

            let result = process_image(input_file, &output_path, args);

            if let Some(ref pb) = progress_bar {
                let name = input_file
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| input_file.display().to_string());
                if result.is_ok() {
                    pb.set_message(format!("Processed: {}", name));
                } else {
                    pb.set_message(format!("Failed: {}", name));
                }
                pb.inc(1);
            }

            result
        })
        .collect();

    if let Some(pb) = progress_bar {
        pb.finish_with_message("Processing complete!");
    }

    // Check for errors
    let errors: Vec<_> = results.into_iter().filter_map(|r| r.err()).collect();
    if !errors.is_empty() {
        eprintln!("ERROR: {} errors occurred during processing:", errors.len());
        for error in &errors[..5.min(errors.len())] {
            // Show first 5 errors
            eprintln!("  • {}", error);
        }
        if errors.len() > 5 {
            eprintln!("  ... and {} more errors", errors.len() - 5);
        }
        return Err(ImageResizerError::ProcessingError(format!(
            "{} files failed to process",
            errors.len()
        )));
    }

    println!("Successfully processed {} image(s)", input_files.len());
    Ok(())
}

pub fn run(args: Args) -> Result<()> {
    // Validate arguments
    validate_args(&args)?;

    if args.preserve_metadata {
        eprintln!("Warning: --preserve-metadata is not yet implemented, EXIF data will not be preserved");
    }

    // Process the image(s)
    process_batch(&args)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    /// Helper function to create a test image
    fn create_test_image(path: &std::path::Path, width: u32, height: u32) -> std::io::Result<()> {
        let img = image::RgbImage::new(width, height);
        let dynamic_img = image::DynamicImage::ImageRgb8(img);
        dynamic_img
            .save(path)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))
    }

    #[test]
    fn test_validate_args_no_dimensions() {
        let temp_dir = TempDir::new().unwrap();
        let input_path = temp_dir.path().join("test.jpg");
        fs::write(&input_path, "dummy").unwrap();

        let args = Args {
            input: input_path,
            output: PathBuf::from("output.jpg"),
            width: None,
            height: None,
            exact: false,
            quality: 85,
            filter: ResizeFilter::Lanczos3,
            recursive: false,
            watermark: None,
            watermark_position: WatermarkPosition::BottomRight,
            preserve_metadata: false,
            optimize_png: false,
            progress: false,
        };

        let result = validate_args(&args);
        assert!(matches!(
            result,
            Err(ImageResizerError::InvalidDimensions(_))
        ));
    }

    #[test]
    fn test_validate_args_invalid_quality_zero() {
        let temp_dir = TempDir::new().unwrap();
        let input_path = temp_dir.path().join("test.jpg");
        fs::write(&input_path, "dummy").unwrap();

        let args = Args {
            input: input_path,
            output: PathBuf::from("output.jpg"),
            width: Some(100),
            height: None,
            exact: false,
            quality: 0, // Invalid quality
            filter: ResizeFilter::Lanczos3,
            recursive: false,
            watermark: None,
            watermark_position: WatermarkPosition::BottomRight,
            preserve_metadata: false,
            optimize_png: false,
            progress: false,
        };

        let result = validate_args(&args);
        assert!(matches!(result, Err(ImageResizerError::InvalidQuality(0))));
    }

    #[test]
    fn test_validate_args_invalid_quality_too_high() {
        let temp_dir = TempDir::new().unwrap();
        let input_path = temp_dir.path().join("test.jpg");
        fs::write(&input_path, "dummy").unwrap();

        let args = Args {
            input: input_path,
            output: PathBuf::from("output.jpg"),
            width: Some(100),
            height: None,
            exact: false,
            quality: 101, // Invalid quality
            filter: ResizeFilter::Lanczos3,
            recursive: false,
            watermark: None,
            watermark_position: WatermarkPosition::BottomRight,
            preserve_metadata: false,
            optimize_png: false,
            progress: false,
        };

        let result = validate_args(&args);
        assert!(matches!(
            result,
            Err(ImageResizerError::InvalidQuality(101))
        ));
    }

    #[test]
    fn test_validate_args_invalid_width_zero() {
        let temp_dir = TempDir::new().unwrap();
        let input_path = temp_dir.path().join("test.jpg");
        fs::write(&input_path, "dummy").unwrap();

        let args = Args {
            input: input_path,
            output: PathBuf::from("output.jpg"),
            width: Some(0), // Invalid width
            height: None,
            exact: false,
            quality: 85,
            filter: ResizeFilter::Lanczos3,
            recursive: false,
            watermark: None,
            watermark_position: WatermarkPosition::BottomRight,
            preserve_metadata: false,
            optimize_png: false,
            progress: false,
        };

        let result = validate_args(&args);
        assert!(matches!(
            result,
            Err(ImageResizerError::InvalidDimensions(_))
        ));
    }

    #[test]
    fn test_validate_args_invalid_height_zero() {
        let temp_dir = TempDir::new().unwrap();
        let input_path = temp_dir.path().join("test.jpg");
        fs::write(&input_path, "dummy").unwrap();

        let args = Args {
            input: input_path,
            output: PathBuf::from("output.jpg"),
            width: None,
            height: Some(0), // Invalid height
            exact: false,
            quality: 85,
            filter: ResizeFilter::Lanczos3,
            recursive: false,
            watermark: None,
            watermark_position: WatermarkPosition::BottomRight,
            preserve_metadata: false,
            optimize_png: false,
            progress: false,
        };

        let result = validate_args(&args);
        assert!(matches!(
            result,
            Err(ImageResizerError::InvalidDimensions(_))
        ));
    }

    #[test]
    fn test_validate_args_dimensions_too_large() {
        let temp_dir = TempDir::new().unwrap();
        let input_path = temp_dir.path().join("test.jpg");
        fs::write(&input_path, "dummy").unwrap();

        let args = Args {
            input: input_path,
            output: PathBuf::from("output.jpg"),
            width: Some(65536), // Too large
            height: None,
            exact: false,
            quality: 85,
            filter: ResizeFilter::Lanczos3,
            recursive: false,
            watermark: None,
            watermark_position: WatermarkPosition::BottomRight,
            preserve_metadata: false,
            optimize_png: false,
            progress: false,
        };

        let result = validate_args(&args);
        assert!(matches!(
            result,
            Err(ImageResizerError::InvalidDimensions(_))
        ));
    }

    #[test]
    fn test_validate_args_valid() {
        let temp_dir = TempDir::new().unwrap();
        let input_path = temp_dir.path().join("test.jpg");
        fs::write(&input_path, "dummy").unwrap();

        let args = Args {
            input: input_path,
            output: PathBuf::from("output.jpg"),
            width: Some(100),
            height: Some(200),
            exact: false,
            quality: 85,
            filter: ResizeFilter::Lanczos3,
            recursive: false,
            watermark: None,
            watermark_position: WatermarkPosition::BottomRight,
            preserve_metadata: false,
            optimize_png: false,
            progress: false,
        };

        let result = validate_args(&args);
        assert!(result.is_ok());
    }

    #[test]
    fn test_calculate_dimensions_with_width_only() {
        let result = calculate_dimensions(800, 600, Some(400), None, false).unwrap();
        assert_eq!(result, (400, 300));
    }

    #[test]
    fn test_calculate_dimensions_with_height_only() {
        let result = calculate_dimensions(800, 600, None, Some(300), false).unwrap();
        assert_eq!(result, (400, 300));
    }

    #[test]
    fn test_calculate_dimensions_exact() {
        let result = calculate_dimensions(800, 600, Some(200), Some(400), true).unwrap();
        assert_eq!(result, (200, 400));
    }

    #[test]
    fn test_calculate_dimensions_fit_both() {
        let result = calculate_dimensions(800, 600, Some(400), Some(200), false).unwrap();
        assert_eq!(result, (267, 200)); // Scaled to fit height constraint
    }

    #[test]
    fn test_calculate_dimensions_fit_both_width_constraint() {
        let result = calculate_dimensions(600, 800, Some(200), Some(400), false).unwrap();
        assert_eq!(result, (200, 267)); // Scaled to fit width constraint
    }

    #[test]
    fn test_calculate_dimensions_zero_original_width() {
        let result = calculate_dimensions(0, 600, Some(400), None, false);
        assert!(matches!(
            result,
            Err(ImageResizerError::InvalidDimensions(_))
        ));
    }

    #[test]
    fn test_calculate_dimensions_zero_original_height() {
        let result = calculate_dimensions(800, 0, Some(400), None, false);
        assert!(matches!(
            result,
            Err(ImageResizerError::InvalidDimensions(_))
        ));
    }

    #[test]
    fn test_calculate_dimensions_no_change() {
        let result = calculate_dimensions(800, 600, None, None, false).unwrap();
        assert_eq!(result, (800, 600));
    }

    #[test]
    fn test_calculate_dimensions_very_small_result() {
        // Test edge case where calculation might result in zero
        let result = calculate_dimensions(10000, 10000, Some(1), None, false).unwrap();
        assert_eq!(result, (1, 1));
    }

    #[test]
    fn test_get_output_format_png() {
        assert!(matches!(
            get_output_format(Path::new("test.png")).unwrap(),
            ImageOutputFormat::Png
        ));
    }

    #[test]
    fn test_get_output_format_jpg() {
        assert!(matches!(
            get_output_format(Path::new("test.jpg")).unwrap(),
            ImageOutputFormat::Jpeg(_)
        ));
    }

    #[test]
    fn test_get_output_format_jpeg() {
        assert!(matches!(
            get_output_format(Path::new("test.jpeg")).unwrap(),
            ImageOutputFormat::Jpeg(_)
        ));
    }

    #[test]
    fn test_get_output_format_gif() {
        assert!(matches!(
            get_output_format(Path::new("test.gif")).unwrap(),
            ImageOutputFormat::Gif
        ));
    }

    #[test]
    fn test_get_output_format_bmp() {
        assert!(matches!(
            get_output_format(Path::new("test.bmp")).unwrap(),
            ImageOutputFormat::Bmp
        ));
    }

    #[test]
    fn test_get_output_format_tiff() {
        assert!(matches!(
            get_output_format(Path::new("test.tiff")).unwrap(),
            ImageOutputFormat::Tiff
        ));
        assert!(matches!(
            get_output_format(Path::new("test.tif")).unwrap(),
            ImageOutputFormat::Tiff
        ));
    }

    #[test]
    fn test_get_output_format_webp() {
        assert!(matches!(
            get_output_format(Path::new("test.webp")).unwrap(),
            ImageOutputFormat::WebP
        ));
    }

    #[test]
    fn test_get_output_format_unknown() {
        assert!(matches!(
            get_output_format(Path::new("test.unknown")),
            Err(ImageResizerError::UnsupportedFormat(_))
        ));
    }

    #[test]
    fn test_get_output_format_no_extension() {
        assert!(matches!(
            get_output_format(Path::new("test")),
            Err(ImageResizerError::UnsupportedFormat(_))
        ));
    }

    #[test]
    fn test_is_supported_format() {
        assert!(is_supported_format(Path::new("test.jpg")));
        assert!(is_supported_format(Path::new("test.jpeg")));
        assert!(is_supported_format(Path::new("test.png")));
        assert!(is_supported_format(Path::new("test.gif")));
        assert!(is_supported_format(Path::new("test.bmp")));
        assert!(is_supported_format(Path::new("test.tiff")));
        assert!(is_supported_format(Path::new("test.tif")));
        assert!(is_supported_format(Path::new("test.webp")));
        assert!(!is_supported_format(Path::new("test.txt")));
        assert!(!is_supported_format(Path::new("test")));
    }

    #[test]
    fn test_add_watermark_empty_text() {
        let mut img = image::DynamicImage::new_rgb8(100, 100);
        let result = add_watermark(&mut img, "", &WatermarkPosition::Center);
        assert!(matches!(
            result,
            Err(ImageResizerError::InvalidArguments(_))
        ));
    }

    #[test]
    fn test_add_watermark_valid_text() {
        let mut img = image::DynamicImage::new_rgb8(100, 100);
        let result = add_watermark(&mut img, "Test", &WatermarkPosition::Center);
        assert!(result.is_ok());
    }

    #[test]
    fn test_add_watermark_all_positions() {
        let mut img = image::DynamicImage::new_rgb8(100, 100);
        let positions = [
            WatermarkPosition::TopLeft,
            WatermarkPosition::TopRight,
            WatermarkPosition::BottomLeft,
            WatermarkPosition::BottomRight,
            WatermarkPosition::Center,
        ];

        for position in &positions {
            let result = add_watermark(&mut img, "Test", position);
            assert!(result.is_ok());
        }
    }

    #[test]
    fn test_get_image_files_nonexistent_dir() {
        let result = get_image_files(Path::new("/nonexistent"), false);
        assert!(matches!(result, Err(ImageResizerError::InvalidPath(_))));
    }

    #[test]
    fn test_get_image_files_not_directory() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.txt");
        fs::write(&file_path, "content").unwrap();

        let result = get_image_files(&file_path, false);
        assert!(matches!(result, Err(ImageResizerError::InvalidPath(_))));
    }

    #[test]
    fn test_get_image_files_empty_directory() {
        let temp_dir = TempDir::new().unwrap();
        let result = get_image_files(temp_dir.path(), false).unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn test_get_image_files_with_images() {
        let temp_dir = TempDir::new().unwrap();

        // Create test files
        fs::write(temp_dir.path().join("image1.jpg"), "dummy").unwrap();
        fs::write(temp_dir.path().join("image2.png"), "dummy").unwrap();
        fs::write(temp_dir.path().join("document.txt"), "dummy").unwrap();

        let result = get_image_files(temp_dir.path(), false).unwrap();
        assert_eq!(result.len(), 2);

        let filenames: Vec<_> = result
            .iter()
            .map(|p| p.file_name().unwrap().to_str().unwrap())
            .collect();
        assert!(filenames.contains(&"image1.jpg"));
        assert!(filenames.contains(&"image2.png"));
    }

    #[test]
    fn test_get_image_files_recursive() {
        let temp_dir = TempDir::new().unwrap();
        let subdir = temp_dir.path().join("subdir");
        fs::create_dir_all(&subdir).unwrap();

        // Create test files
        fs::write(temp_dir.path().join("image1.jpg"), "dummy").unwrap();
        fs::write(subdir.join("image2.png"), "dummy").unwrap();

        let result = get_image_files(temp_dir.path(), true).unwrap();
        assert_eq!(result.len(), 2);
    }

    #[test]
    fn test_get_image_files_non_recursive() {
        let temp_dir = TempDir::new().unwrap();
        let subdir = temp_dir.path().join("subdir");
        fs::create_dir_all(&subdir).unwrap();

        // Create test files
        fs::write(temp_dir.path().join("image1.jpg"), "dummy").unwrap();
        fs::write(subdir.join("image2.png"), "dummy").unwrap();

        let result = get_image_files(temp_dir.path(), false).unwrap();
        assert_eq!(result.len(), 1); // Only top-level file
    }

    #[test]
    fn test_resize_filter_conversion() {
        assert_eq!(FilterType::from(ResizeFilter::Nearest), FilterType::Nearest);
        assert_eq!(
            FilterType::from(ResizeFilter::Triangle),
            FilterType::Triangle
        );
        assert_eq!(
            FilterType::from(ResizeFilter::CatmullRom),
            FilterType::CatmullRom
        );
        assert_eq!(
            FilterType::from(ResizeFilter::Gaussian),
            FilterType::Gaussian
        );
        assert_eq!(
            FilterType::from(ResizeFilter::Lanczos3),
            FilterType::Lanczos3
        );
    }

    #[test]
    fn test_process_image_nonexistent_file() {
        let temp_dir = TempDir::new().unwrap();
        let args = Args {
            input: PathBuf::from("nonexistent.jpg"),
            output: temp_dir.path().join("output.jpg"),
            width: Some(100),
            height: None,
            exact: false,
            quality: 85,
            filter: ResizeFilter::Lanczos3,
            recursive: false,
            watermark: None,
            watermark_position: WatermarkPosition::BottomRight,
            preserve_metadata: false,
            optimize_png: false,
            progress: false,
        };

        let result = process_image(Path::new("nonexistent.jpg"), &args.output, &args);
        assert!(matches!(result, Err(ImageResizerError::InvalidPath(_))));
    }

    #[test]
    fn test_process_image_unsupported_format() {
        let temp_dir = TempDir::new().unwrap();
        let input_path = temp_dir.path().join("test.txt");
        let output_path = temp_dir.path().join("output.jpg");
        fs::write(&input_path, "not an image").unwrap();

        let args = Args {
            input: input_path.clone(),
            output: output_path.clone(),
            width: Some(100),
            height: None,
            exact: false,
            quality: 85,
            filter: ResizeFilter::Lanczos3,
            recursive: false,
            watermark: None,
            watermark_position: WatermarkPosition::BottomRight,
            preserve_metadata: false,
            optimize_png: false,
            progress: false,
        };

        let result = process_image(&input_path, &output_path, &args);
        assert!(matches!(
            result,
            Err(ImageResizerError::UnsupportedFormat(_))
        ));
    }

    #[test]
    fn test_error_display() {
        let err = ImageResizerError::InvalidArguments("test".to_string());
        assert_eq!(format!("{}", err), "Invalid arguments: test");

        let err = ImageResizerError::InvalidDimensions("test".to_string());
        assert_eq!(format!("{}", err), "Invalid dimensions: test");

        let err = ImageResizerError::InvalidQuality(101);
        assert_eq!(format!("{}", err), "Invalid quality: 101 (must be 1-100)");

        let err = ImageResizerError::InvalidPath("test".to_string());
        assert_eq!(format!("{}", err), "Invalid path: test");

        let err = ImageResizerError::UnsupportedFormat("xyz".to_string());
        assert_eq!(format!("{}", err), "Unsupported format: xyz");
    }

    #[test]
    fn test_error_equality() {
        let err1 = ImageResizerError::InvalidArguments("test".to_string());
        let err2 = ImageResizerError::InvalidArguments("test".to_string());
        let err3 = ImageResizerError::InvalidArguments("different".to_string());

        assert_eq!(err1, err2);
        assert_ne!(err1, err3);
    }

    // Property-based tests for dimension calculations
    #[test]
    fn test_calculate_dimensions_properties() {
        // Test that calculated dimensions are always positive
        for width in [1, 10, 100, 1000, 10000] {
            for height in [1, 10, 100, 1000, 10000] {
                for target_w in [Some(1), Some(50), Some(500), None] {
                    for target_h in [Some(1), Some(50), Some(500), None] {
                        if target_w.is_none() && target_h.is_none() {
                            continue;
                        }

                        for exact in [true, false] {
                            let result =
                                calculate_dimensions(width, height, target_w, target_h, exact);
                            if let Ok((new_w, new_h)) = result {
                                assert!(new_w > 0, "Width should be positive");
                                assert!(new_h > 0, "Height should be positive");
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn test_calculate_dimensions_aspect_ratio_preservation() {
        let original_width = 800;
        let original_height = 600;
        let original_ratio = original_width as f64 / original_height as f64;

        // Test width-only scaling preserves aspect ratio
        let (new_w, new_h) =
            calculate_dimensions(original_width, original_height, Some(400), None, false).unwrap();
        let new_ratio = new_w as f64 / new_h as f64;
        assert!(
            (original_ratio - new_ratio).abs() < 0.01,
            "Aspect ratio should be preserved"
        );

        // Test height-only scaling preserves aspect ratio
        let (new_w, new_h) =
            calculate_dimensions(original_width, original_height, None, Some(300), false).unwrap();
        let new_ratio = new_w as f64 / new_h as f64;
        assert!(
            (original_ratio - new_ratio).abs() < 0.01,
            "Aspect ratio should be preserved"
        );
    }
}
