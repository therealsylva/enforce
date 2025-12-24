# Enforce

A time-based process enforcement utility that automatically terminates specified processes during certain time windows.

## Overview

Enforce is a command-line tool that allows you to set time restrictions for specific applications or processes. During the specified time window, it will actively monitor for and terminate any processes that match the provided name. This is useful for enforcing usage limits on applications during certain hours (e.g., gaming during work hours, social media during study time, etc.).

## Features

- Set start and end times for process restrictions
- Works with any executable name
- Cross-platform support (Unix and Windows)
- Runs in the background as a daemon process
- Case-sensitive and case-insensitive matching options
- Handles overnight time periods (e.g., 22:00 to 06:00)

## Installation

### Prerequisites

- Rust toolchain (rustc and cargo)

### From Source

```bash
# Clone the repository
git clone <repository-url>
cd enforce

# Build the project
cargo build --release

# The binary will be available at target/release/enforce
```

## Usage

### Basic Syntax

```bash
enforce [OPTIONS] --exe <EXECUTABLE> --start <START_TIME> --end <END_TIME>
```

### Options

- `-e, --exe <EXECUTABLE>`: Name of the executable to monitor and terminate
- `-s, --start <START_TIME>`: Start time in HH:MM format (24-hour)
- `-f, --end <END_TIME>`: End time in HH:MM format (24-hour)
- `--non-sensitive`: Enable case-insensitive matching for process names
- `--daemon`: Internal flag for daemon process (do not use directly)

### Examples

#### Restrict "chrome" from 9:00 AM to 5:00 PM
```bash
enforce --exe chrome --start 09:00 --end 17:00
```

#### Restrict "game.exe" overnight from 10:00 PM to 6:00 AM
```bash
enforce --exe game.exe --start 22:00 --end 06:00
```

#### Restrict "Discord" with case-insensitive matching
```bash
enforce --exe Discord --start 14:00 --end 16:00 --non-sensitive
```

## How It Works

1. The application starts and spawns a background daemon process
2. The daemon continuously monitors running processes every 10 seconds
3. During the specified time window, it checks for processes matching the specified executable name
4. If a matching process is found during the restricted time, it is immediately terminated
5. The monitoring stops after the end time is reached

## Configuration

The application can be compiled with various optimizations:

- LTO (Link Time Optimization) enabled
- Strip debug symbols in release builds
- Panic set to abort for smaller binaries
- Maximum optimization level

## License

This project is licensed under the terms specified in the repository.

## Contributing

Feel free to submit issues and enhancement requests via the repository's issue tracker.