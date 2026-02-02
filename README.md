# Rust Custom Error Kata

This project kata showcases how to create a custom error type that can hold various kinds of error information. The `CsvError` enum demonstrates different patterns for wrapping and representing errors:

- **Simple variants** (`FileNonExistent`, `FileIsEmpty`) - Unit variants for straightforward error cases
- **Wrapping standard library errors** (`CouldNotOpenFile(io::Error)`) - Directly embedding `std::io::Error`
- **Wrapping unknown error types** (`CouldNotParseLine(Box<dyn Error>)`) - Using trait objects for flexibility
- **Holding contextual strings** (`CouldNotParseValue(String)`) - Storing the problematic value that failed to parse
- **Custom structs for rich context** (`LineTooShort(CsvLineLen)`, `LineTooLong(CsvLineLen)`) - Providing structured information like line number and entry count

## Features

- Generic CSV parsing with `read_csv<T>()` supporting any type that implements `Copy`, `Default`, and `FromStr`
- Custom `Result<T>` type alias for cleaner function signatures
- Implements `From<io::Error>` for ergonomic error conversion with the `?` operator
- Implements `Display` and `Error` traits for the custom error type

## Credits

This example was learned from this excellent [video tutorial](https://www.youtube.com/watch?v=KrZ0nmpNVOw) on Rust error handling.
