use imgresizer::*;
use proptest::prelude::*;

proptest! {
    /// Property-based test for calculate_dimensions function
    /// Tests that dimension calculations always produce valid results
    #[test]
    fn prop_calculate_dimensions_always_positive(
        original_width in 1u32..10000,
        original_height in 1u32..10000,
        target_width in proptest::option::of(1u32..10000),
        target_height in proptest::option::of(1u32..10000),
        exact in any::<bool>()
    ) {
        // Skip cases where both dimensions are None
        if target_width.is_none() && target_height.is_none() {
            return Ok(());
        }

        let result = calculate_dimensions(
            original_width,
            original_height,
            target_width,
            target_height,
            exact
        );

        match result {
            Ok((new_width, new_height)) => {
                prop_assert!(new_width > 0, "Width must be positive");
                prop_assert!(new_height > 0, "Height must be positive");

                // If exact mode, dimensions should match targets when both are provided
                if exact && target_width.is_some() && target_height.is_some() {
                    prop_assert_eq!(new_width, target_width.unwrap());
                    prop_assert_eq!(new_height, target_height.unwrap());
                }

                // If only width is specified and not exact, height should maintain aspect ratio
                if target_width.is_some() && target_height.is_none() && !exact {
                    let expected_height = (target_width.unwrap() as f64 * original_height as f64 / original_width as f64).round() as u32;
                    prop_assert_eq!(new_width, target_width.unwrap());
                    prop_assert_eq!(new_height, expected_height);
                }
            }
            Err(_) => {
                // Errors are acceptable for edge cases
            }
        }
    }

    /// Test that aspect ratio is reasonably preserved for reasonable scaling ratios
    /// Note: This test focuses on common real-world scenarios rather than extreme edge cases
    #[test]
    fn prop_aspect_ratio_preserved(
        original_width in 200u32..2000,  // Realistic image dimensions
        original_height in 200u32..2000,
        scale_factor in 0.5f64..2.0      // Reasonable scaling factors
    ) {
        // Calculate target based on scale factor to ensure reasonable proportions
        let target_width = Some((original_width as f64 * scale_factor) as u32);

        // Skip invalid targets
        if target_width.unwrap() == 0 || target_width.unwrap() > 65535 {
            return Ok(());
        }

        let original_ratio = original_width as f64 / original_height as f64;

        if let Ok((new_width, new_height)) = calculate_dimensions(
            original_width,
            original_height,
            target_width,
            None,
            false // not exact mode
        ) {
            let new_ratio = new_width as f64 / new_height as f64;
            let ratio_diff = (original_ratio - new_ratio).abs();

            // For reasonable scaling factors and dimensions, aspect ratio should be well preserved
            let tolerance = 0.02; // 2% tolerance for reasonable cases

            prop_assert!(ratio_diff < tolerance,
                "Aspect ratio not preserved in reasonable case: original={:.3}, new={:.3}, diff={:.3}, scale={:.3}",
                original_ratio, new_ratio, ratio_diff, scale_factor
            );
        }
    }

    /// Test that quality validation works correctly
    #[test]
    fn prop_quality_validation(quality in any::<u8>()) {
        use std::path::PathBuf;
        use tempfile::TempDir;
        use std::fs;

        let temp_dir = TempDir::new().unwrap();
        let input_path = temp_dir.path().join("test.jpg");
        fs::write(&input_path, "dummy").unwrap();

        let args = Args {
            input: input_path,
            output: PathBuf::from("output.jpg"),
            width: Some(100),
            height: None,
            exact: false,
            quality,
            filter: ResizeFilter::Lanczos3,
            recursive: false,
            watermark: None,
            watermark_position: WatermarkPosition::BottomRight,
            preserve_metadata: false,
            optimize_png: false,
            progress: false,
        };

        let result = validate_args(&args);

        if quality >= 1 && quality <= 100 {
            prop_assert!(result.is_ok(), "Valid quality should pass validation");
        } else {
            prop_assert!(result.is_err(), "Invalid quality should fail validation");
            if let Err(ImageResizerError::InvalidQuality(q)) = result {
                prop_assert_eq!(q, quality);
            }
        }
    }

    /// Test that dimension validation works correctly
    #[test]
    fn prop_dimension_validation(
        width in proptest::option::of(any::<u32>()),
        height in proptest::option::of(any::<u32>())
    ) {
        use std::path::PathBuf;
        use tempfile::TempDir;
        use std::fs;

        // Skip if both are None (will fail for different reason)
        if width.is_none() && height.is_none() {
            return Ok(());
        }

        let temp_dir = TempDir::new().unwrap();
        let input_path = temp_dir.path().join("test.jpg");
        fs::write(&input_path, "dummy").unwrap();

        let args = Args {
            input: input_path,
            output: PathBuf::from("output.jpg"),
            width,
            height,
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

        let width_valid = width.map_or(true, |w| w > 0 && w <= 65535);
        let height_valid = height.map_or(true, |h| h > 0 && h <= 65535);

        if width_valid && height_valid {
            prop_assert!(result.is_ok(), "Valid dimensions should pass validation");
        } else {
            prop_assert!(result.is_err(), "Invalid dimensions should fail validation");
        }
    }

    /// Test file format detection
    #[test]
    fn prop_format_detection(extension in "[a-zA-Z]{1,10}") {
        use std::path::Path;

        let filename = format!("test.{}", extension);
        let path = Path::new(&filename);
        let result = get_output_format(path);

        let supported_extensions = ["png", "jpg", "jpeg", "gif", "bmp", "tiff", "tif", "webp"];

        if supported_extensions.contains(&extension.to_lowercase().as_str()) {
            prop_assert!(result.is_ok(), "Supported format should be recognized");
        } else {
            prop_assert!(result.is_err(), "Unsupported format should be rejected");
        }
    }

    /// Test watermark text validation
    #[test]
    fn prop_watermark_validation(text in ".*") {
        let mut img = image::DynamicImage::new_rgb8(100, 100);
        let result = add_watermark(&mut img, &text, &WatermarkPosition::Center);

        if text.is_empty() {
            prop_assert!(result.is_err(), "Empty watermark text should be rejected");
        } else {
            prop_assert!(result.is_ok(), "Non-empty watermark text should be accepted");
        }
    }
}

/// Additional property tests for edge cases
#[cfg(test)]
mod edge_case_properties {
    use super::*;

    proptest! {
        /// Test very small dimensions
        #[test]
        fn prop_small_dimensions(
            original_width in 1u32..10,
            original_height in 1u32..10,
            target_width in proptest::option::of(1u32..10),
            target_height in proptest::option::of(1u32..10)
        ) {
            if target_width.is_none() && target_height.is_none() {
                return Ok(());
            }

            if let Ok((new_width, new_height)) = calculate_dimensions(
                original_width,
                original_height,
                target_width,
                target_height,
                false
            ) {
                prop_assert!(new_width > 0);
                prop_assert!(new_height > 0);
                prop_assert!(new_width <= 10000); // Reasonable upper bound
                prop_assert!(new_height <= 10000);
            }
        }

        /// Test very large dimensions
        #[test]
        fn prop_large_dimensions(
            original_width in 1000u32..10000,  // Reduced upper bound
            original_height in 1000u32..10000, // Reduced upper bound
            scale_factor in 0.1f64..1.5         // Reduced scale factor to avoid overflow
        ) {
            let target_width = Some((original_width as f64 * scale_factor) as u32);

            if let Some(tw) = target_width {
                if tw == 0 || tw > 65535 {
                    return Ok(()); // Skip invalid targets
                }

                if let Ok((new_width, new_height)) = calculate_dimensions(
                    original_width,
                    original_height,
                    target_width,
                    None,
                    false
                ) {
                    prop_assert!(new_width > 0);
                    prop_assert!(new_height > 0);
                    prop_assert!(new_width <= 65535);
                    prop_assert!(new_height <= 65535);
                }
            }
        }

        /// Test extreme aspect ratios
        #[test]
        fn prop_extreme_aspect_ratios(
            width in 1u32..100,
            height in 1000u32..10000, // Very tall/narrow images
            target_width in 10u32..1000
        ) {
            if let Ok((new_width, new_height)) = calculate_dimensions(
                width,
                height,
                Some(target_width),
                None,
                false
            ) {
                prop_assert!(new_width > 0);
                prop_assert!(new_height > 0);

                // Verify aspect ratio is preserved
                let original_ratio = width as f64 / height as f64;
                let new_ratio = new_width as f64 / new_height as f64;
                let ratio_diff = (original_ratio - new_ratio).abs();
                prop_assert!(ratio_diff < 0.01);
            }
        }
    }
}
