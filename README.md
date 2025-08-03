# Image Resizer

A powerful Rust command-line tool that resizes images with advanced features including batch processing, multiple output formats, watermarking, and quality optimization.

## Features

- **Flexible Resizing**: Resize by width, height, or exact dimensions
- **Multiple Output Formats**: JPEG, PNG, GIF, BMP, TIFF, WebP support
- **Quality Control**: Adjustable JPEG quality (1-100)
- **Filter Selection**: Choose from 5 different resizing filters for speed vs quality trade-offs
- **Batch Processing**: Process entire directories with parallel processing
- **Progress Tracking**: Visual progress bars for batch operations
- **Watermarking**: Add text watermarks with configurable positioning
- **Optimization**: PNG compression optimization and EXIF metadata preservation
- **Comprehensive Error Handling**: User-friendly error messages
- **Cross-platform**: Works on Windows, macOS, and Linux

## Dependencies

- `image` crate (version 0.24) for core image processing
- `clap` for robust command-line argument parsing
- `rayon` for parallel batch processing
- `indicatif` for progress bars
- Additional crates for advanced features (watermarking, optimization)

## Installation

1. Make sure you have Rust installed
2. Clone or download this project
3. Build the project:
   ```bash
   cargo build --release
   ```

## Usage

### Basic Usage

```bash
# Resize by width (maintains aspect ratio)
cargo run -- --input photo.jpg --output resized.jpg --width 800

# Resize by height (maintains aspect ratio)  
cargo run -- --input photo.jpg --output resized.jpg --height 600

# Exact dimensions (doesn't maintain aspect ratio)
cargo run -- --input photo.jpg --output resized.jpg --width 800 --height 600 --exact
```

### Advanced Options

```bash
# Custom JPEG quality
cargo run -- -i photo.jpg -o compressed.jpg -w 800 --quality 60

# Different output format (auto-detected from extension)
cargo run -- -i photo.jpg -o converted.png -w 800

# Choose resizing filter for quality vs speed
cargo run -- -i photo.jpg -o fast.jpg -w 800 --filter nearest     # Fastest
cargo run -- -i photo.jpg -o quality.jpg -w 800 --filter lanczos3 # Best quality

# Add watermark
cargo run -- -i photo.jpg -o watermarked.jpg -w 800 \
  --watermark "© 2025 My Brand" --watermark-position bottom-right
```

### Batch Processing

```bash
# Process all images in a directory
cargo run -- -i ./photos/ -o ./resized/ -w 800 --progress

# Process recursively with optimization
cargo run -- -i ./photos/ -o ./optimized/ -w 1200 \
  --recursive --optimize-png --preserve-metadata --progress
```

### Using the Compiled Binary

```bash
# After building with --release
./target/release/imgresizer -i input.jpg -o output.jpg -w 800
```

## Command-Line Options

| Option | Short | Description | Default |
|--------|-------|-------------|---------|
| `--input` | `-i` | Input image path or directory | Required |
| `--output` | `-o` | Output image path or directory | Required |
| `--width` | `-w` | New width in pixels | - |
| `--height` | `-H` | New height in pixels | - |
| `--exact` | - | Use exact dimensions (no aspect ratio) | false |
| `--quality` | `-q` | JPEG quality (1-100) | 85 |
| `--filter` | `-f` | Resizing filter | lanczos3 |
| `--recursive` | `-r` | Process directories recursively | false |
| `--watermark` | - | Watermark text | - |
| `--watermark-position` | - | Watermark position | bottom-right |
| `--preserve-metadata` | - | Preserve EXIF metadata | false |
| `--optimize-png` | - | Optimize PNG compression | false |
| `--progress` | - | Show progress bar | false |

### Resizing Filters

| Filter | Speed | Quality | Best For |
|--------|-------|---------|----------|
| `nearest` | Fastest | Lowest | Pixel art, simple graphics |
| `triangle` | Fast | Low | Quick previews |
| `catmull-rom` | Medium | Medium | General purpose |
| `gaussian` | Slow | High | Smooth gradients |
| `lanczos3` | Slowest | Highest | Photo quality (default) |

### Watermark Positions

- `top-left`
- `top-right` 
- `bottom-left`
- `bottom-right` (default)
- `center`

## Examples

### Single Image Processing

```bash
# High-quality photo resize
./imgresizer -i DSC001.jpg -o portfolio/DSC001_web.jpg -w 1920 -q 90

# Quick thumbnail generation
./imgresizer -i photo.jpg -o thumb.jpg -w 200 -f nearest

# Convert format and resize
./imgresizer -i photo.jpg -o photo.png -w 800 --optimize-png
```

### Batch Processing Examples

```bash
# Prepare images for web (with progress bar)
./imgresizer -i ./originals/ -o ./web/ -w 1200 -q 85 --progress

# Create thumbnails of all photos
./imgresizer -i ./photos/ -o ./thumbnails/ -w 300 -f triangle --progress

# Professional batch processing with watermarks
./imgresizer -i ./shoot/ -o ./processed/ -w 2048 \
  --watermark "© 2025 Photography Studio" \
  --watermark-position bottom-right \
  --preserve-metadata --progress
```

## Performance

- **Parallel Processing**: Batch operations use all available CPU cores
- **Memory Efficient**: Images are processed one at a time
- **Optimized**: Uses highly optimized image processing algorithms
- **Progress Tracking**: Real-time feedback for long operations

## Supported Formats

### Input Formats
- JPEG (.jpg, .jpeg)
- PNG (.png)
- GIF (.gif)
- BMP (.bmp)
- TIFF (.tiff, .tif)
- WebP (.webp)

### Output Formats
- JPEG (.jpg, .jpeg) - with quality control
- PNG (.png) - with optimization
- GIF (.gif)
- BMP (.bmp)
- TIFF (.tiff, .tif)
- WebP (.webp)

*Output format is automatically detected from the file extension.*

*Output format is automatically detected from the file extension.*

## Code Structure

The enhanced program is structured with the following key components:

### Error Handling
- **Custom Error Type**: `ImageResizerError` enum that wraps different error types
- **Error Conversion**: Implements `From` traits for automatic error conversion
- **Graceful Error Messages**: User-friendly error messages for different failure scenarios

### Command-Line Interface
- **Clap Integration**: Uses the `clap` crate for robust argument parsing with derive macros
- **Type-Safe Options**: Enums for filters and positions with automatic validation
- **Help Generation**: Automatic help text and usage examples

### Core Functions

1. **`validate_args()`**: Comprehensive argument validation
   - Checks file/directory existence
   - Validates dimension and quality ranges
   - Ensures required parameters are present

2. **`calculate_dimensions()`**: Smart dimension calculation
   - Maintains aspect ratio when only one dimension is specified
   - Handles exact sizing for thumbnails
   - Supports fitting within maximum dimensions

3. **`process_image()`**: Individual image processing
   - Loads images in multiple formats
   - Applies selected resizing filter
   - Handles format conversion and quality settings
   - Adds watermarks when specified

4. **`process_batch()`**: Batch processing orchestration
   - Discovers image files with extension filtering
   - Parallel processing using `rayon`
   - Progress tracking with `indicatif`
   - Error collection and reporting

5. **Advanced Features**:
   - **PNG Optimization**: Uses `oxipng` for compression
   - **Watermarking**: Text overlay with positioning (simplified implementation)
   - **Format Detection**: Automatic output format from file extension
   - **Parallel Processing**: Multi-threaded batch operations

### Safety and Best Practices

- **No unsafe code**: The program uses only safe Rust constructs
- **Result-based error handling**: Leverages Rust's `Result` type for error propagation
- **Resource management**: Automatic memory management with RAII
- **Type safety**: Strong typing prevents common errors
- **Idiomatic Rust**: Uses standard Rust patterns and conventions
- **Memory efficiency**: Processes images one at a time to avoid memory issues
- **Parallel safety**: Uses `rayon` for safe parallel processing

## Error Handling

The program handles various error conditions:

- **Invalid arguments**: Wrong number of arguments or invalid usage
- **Missing input files**: Input file or directory doesn't exist
- **Invalid dimensions**: Non-numeric, zero, or negative values
- **Quality validation**: JPEG quality outside 1-100 range
- **Format errors**: Unsupported file formats or corrupted files
- **IO errors**: File permission issues, disk space, network problems
- **Batch processing errors**: Detailed error reporting for failed files

All errors are reported with clear, user-friendly messages and appropriate exit codes.

## Advanced Use Cases

### Photography Workflow
```bash
# Professional photo processing pipeline
./imgresizer -i ./raw_exports/ -o ./web_gallery/ \
  --width 2048 --quality 90 \
  --watermark "© 2025 John Photographer" \
  --preserve-metadata --progress

# Generate multiple sizes
./imgresizer -i ./originals/ -o ./large/ -w 1920 --quality 95
./imgresizer -i ./originals/ -o ./medium/ -w 1200 --quality 85  
./imgresizer -i ./originals/ -o ./thumbnails/ -w 400 --quality 75
```

### E-commerce Product Images
```bash
# Standard product image sizes
./imgresizer -i ./products/ -o ./web/large/ -w 800 -H 800 --exact
./imgresizer -i ./products/ -o ./web/thumb/ -w 200 -H 200 --exact
```

### Social Media Optimization
```bash
# Instagram-optimized images
./imgresizer -i ./content/ -o ./instagram/ -w 1080 -H 1080 --exact -q 90

# Quick preview generation
./imgresizer -i ./photos/ -o ./previews/ -w 500 --filter triangle --progress
```

## Building for Distribution

```bash
# Optimized release build
cargo build --release

# Strip debug symbols (Linux/macOS)
strip target/release/imgresizer

# Check binary size
ls -lh target/release/imgresizer
```

## Contributing

This image resizer demonstrates many advanced Rust concepts:
- Command-line argument parsing with `clap`
- Parallel processing with `rayon`  
- Error handling with custom error types
- File system operations and path handling
- Image processing pipeline design
- Progress tracking and user feedback

The codebase is designed to be extensible for additional features like:
- Custom filter implementations
- Advanced watermarking with image overlays
- Batch renaming capabilities
- Image format conversion workflows
- Integration with cloud storage services

## License

This project is licensed under the GNU General Public License v3.0 - see the [LICENSE](LICENSE) file for details.
