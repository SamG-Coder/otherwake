@echo off
rem Starts Otherwake in the browser. "play build" builds it again first.
rem Anything else goes to the server: "play --port 9000", "play --no-open".
setlocal
cd /d "%~dp0"
set "ARGS=%*"

where cargo >nul 2>nul
if errorlevel 1 (
  echo Rust is missing. Get it from https://rustup.rs and start this again.
  goto stop
)
if /i not "%~1"=="build" goto ready
for /f "tokens=1*" %%a in ("%*") do set "ARGS=%%b"
goto build

:ready
if exist dist\otherwake_bg.wasm goto serve

:build
where wasm-bindgen >nul 2>nul
if errorlevel 1 (
  echo wasm-bindgen is missing. Install it with
  echo   cargo install wasm-bindgen-cli --version 0.2.130
  goto stop
)
echo Building the game. This takes a few minutes the first time.
rem Rust writes the folders of its libraries into the file. Nobody who gets the game needs to know them.
set "HOMEDIR=%CARGO_HOME%"
if not defined HOMEDIR set "HOMEDIR=%USERPROFILE%\.cargo"
set "HOMEDIR=%HOMEDIR:\=/%"
cargo build --profile wasm --target wasm32-unknown-unknown -p otherwake-web --config "target.wasm32-unknown-unknown.rustflags=[\"--remap-path-prefix=%HOMEDIR%=cargo\"]"
if errorlevel 1 (
  echo If the target is missing: rustup target add wasm32-unknown-unknown
  goto stop
)
if not exist dist mkdir dist
wasm-bindgen --target web --no-typescript --out-name otherwake --out-dir dist target\wasm32-unknown-unknown\wasm\otherwake_web.wasm
if errorlevel 1 goto stop
xcopy /e /i /y /q web dist >nul

:serve
cargo run --quiet --release -p otherwake-serve -- dist %ARGS%
if not errorlevel 1 exit /b 0

:stop
pause
exit /b 1
