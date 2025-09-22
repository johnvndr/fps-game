@echo off
echo Starting FPS Netcode Local Test
echo.

echo Building project...
cargo build
if %errorlevel% neq 0 (
    echo Build failed!
    pause
    exit /b 1
)

echo.
echo Starting server in background...
start "FPS Server" cmd /c "cargo run && pause"

echo Waiting for server to start...
timeout /t 3 /nobreak > nul

echo.
echo Running test clients...
cargo run --example test_local

echo.
echo Test completed! Press any key to exit...
pause > nul