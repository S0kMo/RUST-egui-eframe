# Phantom Builder

## Overview

Phantom Builder is a Rust desktop application built with `egui` and `eframe`. Its source includes a build workflow that generates a Windows executable and has webhook-related and code-obfuscation options.

This README is for **defensive code review only**. It does not provide instructions for configuring or generating payloads. Do not run or distribute generated executables. Review the code in an isolated environment, and only test network behavior against systems and endpoints you own or are explicitly authorized to assess.

## Project layout

- `src/main.rs` — application entry point.
- `src/app.rs` — desktop interface and user interaction.
- `src/buildjob.rs` — build workflow and output handling.
- `src/junk.rs` — helper functions, including generated code and string encoding.
- `assets/` — templates and Windows application manifest used by the build workflow.

## Defensive review

When reviewing this project, pay particular attention to outbound network requests, generated executable contents, obfuscation behavior, temporary build files, and output handling. Use static analysis where possible; if dynamic analysis is necessary, use a disposable, isolated environment with controlled network access.

## Technology

- Rust 2021
- `eframe` / `egui` for the desktop interface
- Cargo for dependency management
