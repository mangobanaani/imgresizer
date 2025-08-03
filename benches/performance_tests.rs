use imgresizer::*;
use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

/// Benchmark tests for performance measurement
/// Run with: cargo test --release -- --ignored

/// Helper function to create a test image
fn create_large_test_image(path: &std::path::Path, width: u32, height: u32) -> std::io::Result<()> {
    let img = image::RgbImage::new(width, height);
    let dynamic_img = image::DynamicImage::ImageRgb8(img);
    dynamic_img
        .save(path)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))
}

#[test]
#[ignore] // Ignored by default, run with --ignored flag
fn bench_resize_large_image() {
    let temp_dir = TempDir::new().unwrap();
    let input_path = temp_dir.path().join("large.png");
    let output_path = temp_dir.path().join("output.jpg");

    // Create a large test image (4K resolution)
    create_large_test_image(&input_path, 3840, 2160).unwrap();

    let args = Args {
        input: input_path.clone(),
        output: output_path.clone(),
        width: Some(1920),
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

    let start = std::time::Instant::now();
    let result = process_image(&input_path, &output_path, &args);
    let duration = start.elapsed();

    assert!(result.is_ok());
    println!("Large image resize took: {:?}", duration);
    assert!(duration.as_secs() < 5); // Should complete within 5 seconds
}

#[test]
#[ignore]
fn bench_batch_processing() {
    let temp_dir = TempDir::new().unwrap();
    let input_dir = temp_dir.path().join("input");
    let output_dir = temp_dir.path().join("output");

    fs::create_dir_all(&input_dir).unwrap();
    fs::create_dir_all(&output_dir).unwrap();

    // Create multiple test images
    for i in 0..10 {
        create_large_test_image(&input_dir.join(format!("image{}.png", i)), 1024, 768).unwrap();
    }

    let args = Args {
        input: input_dir,
        output: output_dir.clone(),
        width: Some(512),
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

    let start = std::time::Instant::now();
    let result = process_batch(&args);
    let duration = start.elapsed();

    assert!(result.is_ok());
    println!("Batch processing 10 images took: {:?}", duration);

    // Verify all files were processed
    let output_files = fs::read_dir(&output_dir).unwrap().count();
    assert_eq!(output_files, 10);
}

#[test]
#[ignore]
fn bench_different_filters() {
    let temp_dir = TempDir::new().unwrap();
    let input_path = temp_dir.path().join("test.png");

    // Create a moderately sized test image
    create_large_test_image(&input_path, 1920, 1080).unwrap();

    let filters = [
        ResizeFilter::Nearest,
        ResizeFilter::Triangle,
        ResizeFilter::CatmullRom,
        ResizeFilter::Gaussian,
        ResizeFilter::Lanczos3,
    ];

    for filter in &filters {
        let output_path = temp_dir.path().join(format!("output_{:?}.jpg", filter));

        let args = Args {
            input: input_path.clone(),
            output: output_path.clone(),
            width: Some(960),
            height: None,
            exact: false,
            quality: 85,
            filter: filter.clone(),
            recursive: false,
            watermark: None,
            watermark_position: WatermarkPosition::BottomRight,
            preserve_metadata: false,
            optimize_png: false,
            progress: false,
        };

        let start = std::time::Instant::now();
        let result = process_image(&input_path, &output_path, &args);
        let duration = start.elapsed();

        assert!(result.is_ok());
        println!("Filter {:?} took: {:?}", filter, duration);
    }
}

#[test]
#[ignore]
fn bench_memory_usage() {
    // This test helps identify potential memory leaks or excessive memory usage
    let temp_dir = TempDir::new().unwrap();
    let input_path = temp_dir.path().join("test.png");
    let output_path = temp_dir.path().join("output.jpg");

    create_large_test_image(&input_path, 2048, 1536).unwrap();

    let args = Args {
        input: input_path.clone(),
        output: output_path.clone(),
        width: Some(1024),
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

    // Process the same image multiple times to check for memory leaks
    for i in 0..100 {
        let iteration_output = temp_dir.path().join(format!("output_{}.jpg", i));
        let result = process_image(&input_path, &iteration_output, &args);
        assert!(result.is_ok());

        // Clean up the output file to save disk space
        fs::remove_file(iteration_output).unwrap();
    }

    println!("Memory usage test completed - processed image 100 times");
}
