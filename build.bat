@echo off
@REM setlocal

@REM set "ANDROID_NDK_HOME=C:\android-ndk"
@REM set "NDK_BIN=%ANDROID_NDK_HOME%\toolchains\llvm\prebuilt\windows-x86_64\bin"
@REM set "PATH=%NDK_BIN%;%PATH%"

@REM set "CC_aarch64_linux_android=%NDK_BIN%\aarch64-linux-android24-clang.cmd"
@REM set "CXX_aarch64_linux_android=%NDK_BIN%\aarch64-linux-android24-clang++.cmd"
@REM set "AR_aarch64_linux_android=%NDK_BIN%\llvm-ar.exe"
@REM set "CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=%NDK_BIN%\aarch64-linux-android24-clang++.cmd"
@REM set "CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS=-C link-arg=-lc++abi"

@REM set "CC_x86_64_linux_android=%NDK_BIN%\x86_64-linux-android24-clang.cmd"
@REM set "CXX_x86_64_linux_android=%NDK_BIN%\x86_64-linux-android24-clang++.cmd"
@REM set "AR_x86_64_linux_android=%NDK_BIN%\llvm-ar.exe"
@REM set "CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER=%NDK_BIN%\x86_64-linux-android24-clang++.cmd"
@REM set "CARGO_TARGET_X86_64_LINUX_ANDROID_RUSTFLAGS=-C link-arg=-lc++abi"

@REM echo del
@REM if exist "bin" del /Q bin\*

@REM echo "clippy & text"
cargo clippy -- -D warnings
if errorlevel 1 goto :error
cargo test
if errorlevel 1 goto :error

@REM echo build
cargo build --release
if errorlevel 1 goto :error

@REM echo W.ARM.
@REM cargo build --release --target aarch64-pc-windows-msvc
@REM if errorlevel 1 goto :error

@REM echo L.ARM.
@REM cargo build --release --target aarch64-unknown-linux-gnu
@REM if errorlevel 1 goto :error

@REM echo L.x64
@REM cargo build --release --target x86_64-unknown-linux-gnu
@REM if errorlevel 1 goto :error

@REM echo A.ARM.
@REM cargo build --release --target aarch64-linux-android
@REM if errorlevel 1 goto :error

@REM echo A.x64
@REM cargo build --release --target x86_64-linux-android
@REM if errorlevel 1 goto :error

@REM echo 🍎ARM
@REM cargo build --release --target aarch64-apple-darwin
@REM if errorlevel 1 goto :error

@REM echo 🍎x64
@REM cargo build --release --target x86_64-apple-darwin
@REM if errorlevel 1 goto :error

@REM echo WASM
@REM cargo build --release --target wasm32-unknown-unknown
@REM if errorlevel 1 goto :error

@REM echo Copying
@REM if not exist "bin" md "bin"
@REM copy /Y target\release\brimkit.exe bin\brimkit_window_x64.exe
@REM copy /Y target\aarch64-pc-windows-msvc\release\brimkit.exe bin\brimkit_windows_arm.exe
@REM copy /Y target\aarch64-linux-android\release\brimkit bin\brimkit_android_arm
@REM copy /Y target\x86_64-linux-android\release\brimkit bin\brimkit_android_x64
@REM Not prepared for the others because I don't have the path to it

:error
