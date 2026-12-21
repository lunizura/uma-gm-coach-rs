@echo off
echo Building Uma GM Coach (Release)...
cargo build --release
if %ERRORLEVEL% NEQ 0 (
  echo Build failed! Make sure Rust (rustup) is installed on Windows.
  pause
  exit /b %ERRORLEVEL%
)
if not exist dist mkdir dist
copy /Y target\release\uma_gm_coach.exe dist\uma_gm_coach.exe
echo Done! Executable saved to dist\uma_gm_coach.exe
pause
