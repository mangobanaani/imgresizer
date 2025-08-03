use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::TempDir;

mod common;
use common::*;

#[test]
fn test_help_command() {
    let mut cmd = Command::cargo_bin("imgresizer").unwrap();
    cmd.arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("A powerful Rust image resizer"));
}

#[test]
fn test_version_command() {
    let mut cmd = Command::cargo_bin("imgresizer").unwrap();
    cmd.arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains("imgresizer 0.2.0"));
}

#[test]
fn test_missing_input_file() {
    let mut cmd = Command::cargo_bin("imgresizer").unwrap();
    cmd.args(&["-i", "nonexistent.jpg", "-o", "output.jpg", "-w", "100"])
        .assert()
        .failure()
        .stderr(predicate::str::contains(
            "Input path 'nonexistent.jpg' does not exist",
        ));
}

#[test]
fn test_missing_dimensions() {
    let temp_dir = TempDir::new().unwrap();
    let input_path = temp_dir.path().join("test.png");
    create_test_image(&input_path, 100, 100).unwrap();

    let mut cmd = Command::cargo_bin("imgresizer").unwrap();
    cmd.args(&["-i", input_path.to_str().unwrap(), "-o", "output.jpg"])
        .assert()
        .failure()
        .stderr(predicate::str::contains(
            "Either width or height must be specified",
        ));
}

#[test]
fn test_invalid_quality() {
    let temp_dir = TempDir::new().unwrap();
    let input_path = temp_dir.path().join("test.png");
    create_test_image(&input_path, 100, 100).unwrap();

    let mut cmd = Command::cargo_bin("imgresizer").unwrap();
    cmd.args(&[
        "-i",
        input_path.to_str().unwrap(),
        "-o",
        "output.jpg",
        "-w",
        "100",
        "-q",
        "101",
    ])
    .assert()
    .failure()
    .stderr(predicate::str::contains("Invalid quality: 101"));
}

#[test]
fn test_successful_resize() {
    let temp_dir = TempDir::new().unwrap();
    let input_path = temp_dir.path().join("test.png");
    let output_path = temp_dir.path().join("output.jpg");

    create_test_image(&input_path, 100, 100).unwrap();

    let mut cmd = Command::cargo_bin("imgresizer").unwrap();
    cmd.args(&[
        "-i",
        input_path.to_str().unwrap(),
        "-o",
        output_path.to_str().unwrap(),
        "-w",
        "50",
    ])
    .assert()
    .success()
    .stdout(predicate::str::contains("Successfully processed 1 image"));

    // Verify output file exists and has correct dimensions
    assert!(output_path.exists());
    assert!(verify_image_dimensions(&output_path, 50, 50));
}

#[test]
fn test_exact_resize() {
    let temp_dir = TempDir::new().unwrap();
    let input_path = temp_dir.path().join("test.png");
    let output_path = temp_dir.path().join("output.jpg");

    create_test_image(&input_path, 100, 100).unwrap();

    let mut cmd = Command::cargo_bin("imgresizer").unwrap();
    cmd.args(&[
        "-i",
        input_path.to_str().unwrap(),
        "-o",
        output_path.to_str().unwrap(),
        "-w",
        "80",
        "-H",
        "120",
        "--exact",
    ])
    .assert()
    .success();

    // Verify the image has exact dimensions
    assert!(verify_image_dimensions(&output_path, 80, 120));
}

#[test]
fn test_batch_processing_directory() {
    let test_dir = TestImageDirectory::new(3).unwrap();
    let output_dir = test_dir.path().join("output");
    fs::create_dir_all(&output_dir).unwrap();

    let mut cmd = Command::cargo_bin("imgresizer").unwrap();
    cmd.args(&[
        "-i",
        test_dir.path().to_str().unwrap(),
        "-o",
        output_dir.to_str().unwrap(),
        "-w",
        "50",
    ])
    .assert()
    .success()
    .stdout(predicate::str::contains("Successfully processed 3 image"));

    // Verify output files exist
    let output_count = fs::read_dir(&output_dir).unwrap().count();
    assert_eq!(output_count, 3);
}

#[test]
fn test_unsupported_format() {
    let temp_dir = TempDir::new().unwrap();
    let input_path = temp_dir.path().join("test.txt");
    let output_path = temp_dir.path().join("output.jpg");

    fs::write(&input_path, "not an image").unwrap();

    let mut cmd = Command::cargo_bin("imgresizer").unwrap();
    cmd.args(&[
        "-i",
        input_path.to_str().unwrap(),
        "-o",
        output_path.to_str().unwrap(),
        "-w",
        "100",
    ])
    .assert()
    .failure()
    .stderr(predicate::str::contains("Unsupported format"));
}

#[test]
fn test_quality_setting() {
    let temp_dir = TempDir::new().unwrap();
    let input_path = temp_dir.path().join("test.png");
    let output_path = temp_dir.path().join("output.jpg");

    create_test_image(&input_path, 100, 100).unwrap();

    let mut cmd = Command::cargo_bin("imgresizer").unwrap();
    cmd.args(&[
        "-i",
        input_path.to_str().unwrap(),
        "-o",
        output_path.to_str().unwrap(),
        "-w",
        "100",
        "-q",
        "95",
    ])
    .assert()
    .success();

    // Verify output file exists
    assert!(output_path.exists());
}

#[test]
fn test_different_filters() {
    let temp_dir = TempDir::new().unwrap();
    let input_path = temp_dir.path().join("test.png");

    create_test_image(&input_path, 100, 100).unwrap();

    for filter in &["nearest", "triangle", "catmull-rom", "gaussian", "lanczos3"] {
        let output_path = temp_dir.path().join(format!("output_{}.jpg", filter));

        let mut cmd = Command::cargo_bin("imgresizer").unwrap();
        cmd.args(&[
            "-i",
            input_path.to_str().unwrap(),
            "-o",
            output_path.to_str().unwrap(),
            "-w",
            "50",
            "-f",
            filter,
        ])
        .assert()
        .success();

        assert!(output_path.exists());
        assert!(verify_image_dimensions(&output_path, 50, 50));
    }
}

#[test]
fn test_watermark_feature() {
    let temp_dir = TempDir::new().unwrap();
    let input_path = temp_dir.path().join("test.png");
    let output_path = temp_dir.path().join("output.jpg");

    create_test_image(&input_path, 100, 100).unwrap();

    let mut cmd = Command::cargo_bin("imgresizer").unwrap();
    cmd.args(&[
        "-i",
        input_path.to_str().unwrap(),
        "-o",
        output_path.to_str().unwrap(),
        "-w",
        "100",
        "--watermark",
        "Test Watermark",
        "--watermark-position",
        "center",
    ])
    .assert()
    .success()
    .stdout(predicate::str::contains(
        "Watermark 'Test Watermark' would be added",
    ));
}

#[test]
fn test_png_optimization() {
    let temp_dir = TempDir::new().unwrap();
    let input_path = temp_dir.path().join("test.png");
    let output_path = temp_dir.path().join("output.png");

    create_test_image(&input_path, 100, 100).unwrap();

    let mut cmd = Command::cargo_bin("imgresizer").unwrap();
    cmd.args(&[
        "-i",
        input_path.to_str().unwrap(),
        "-o",
        output_path.to_str().unwrap(),
        "-w",
        "50",
        "--optimize-png",
    ])
    .assert()
    .success();

    assert!(output_path.exists());
    assert!(verify_image_dimensions(&output_path, 50, 50));
}

#[test]
fn test_recursive_directory_processing() {
    let temp_dir = TempDir::new().unwrap();
    let input_dir = temp_dir.path().join("input");
    let subdir = input_dir.join("subdir");
    let output_dir = temp_dir.path().join("output");

    fs::create_dir_all(&subdir).unwrap();
    fs::create_dir_all(&output_dir).unwrap();

    // Create images in root and subdirectory
    create_test_image(&input_dir.join("image1.png"), 100, 100).unwrap();
    create_test_image(&subdir.join("image2.png"), 100, 100).unwrap();

    let mut cmd = Command::cargo_bin("imgresizer").unwrap();
    cmd.args(&[
        "-i",
        input_dir.to_str().unwrap(),
        "-o",
        output_dir.to_str().unwrap(),
        "-w",
        "50",
        "--recursive",
    ])
    .assert()
    .success()
    .stdout(predicate::str::contains("Successfully processed 2 image"));
}

#[test]
fn test_aspect_ratio_preservation() {
    let temp_dir = TempDir::new().unwrap();
    let input_path = temp_dir.path().join("test.png");
    let output_path = temp_dir.path().join("output.jpg");

    // Create a non-square image
    create_test_image(&input_path, 200, 100).unwrap();

    let mut cmd = Command::cargo_bin("imgresizer").unwrap();
    cmd.args(&[
        "-i",
        input_path.to_str().unwrap(),
        "-o",
        output_path.to_str().unwrap(),
        "-w",
        "100",
    ])
    .assert()
    .success();

    // Should maintain 2:1 aspect ratio
    assert!(verify_image_dimensions(&output_path, 100, 50));
}

#[test]
fn test_error_handling_invalid_input_format() {
    let temp_dir = TempDir::new().unwrap();
    let input_path = temp_dir.path().join("invalid.png");
    let output_path = temp_dir.path().join("output.jpg");

    // Create a file that looks like an image but isn't
    fs::write(&input_path, "fake image data").unwrap();

    let mut cmd = Command::cargo_bin("imgresizer").unwrap();
    cmd.args(&[
        "-i",
        input_path.to_str().unwrap(),
        "-o",
        output_path.to_str().unwrap(),
        "-w",
        "100",
    ])
    .assert()
    .failure()
    .stderr(predicate::str::contains("Error"));
}
