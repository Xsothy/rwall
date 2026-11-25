@echo off
rem Builds a TEST installer with stub exes for safe testing (different AppId, no real operations).
setlocal
cd /d "%~dp0.."

echo Building test stub executables...
set RUSTC=%USERPROFILE%\.cargo\bin\rustc.exe
if not exist "%RUSTC%" (
  echo rustc not found in %USERPROFILE%\.cargo\bin
  goto :fail
)

rem Build the stub twice as rwall.exe and rwall-settings.exe
mkdir installer\test-stubs 2>nul
"%RUSTC%" --crate-type bin -o installer\test-stubs\rwall.exe installer\test-stub.rs || goto :fail
"%RUSTC%" --crate-type bin -o installer\test-stubs\rwall-settings.exe installer\test-stub.rs || goto :fail

echo Test stub exes ready in installer\test-stubs\

rem Copy required folders (empty or minimal content for test)
mkdir installer\test-stubs\default-pictures 2>nul
mkdir installer\test-stubs\sheets 2>nul
mkdir installer\test-stubs\widgets 2>nul
mkdir installer\test-stubs\piano-samples 2>nul
echo. > installer\test-stubs\README.md

rem Build the TEST installer with /DTEST
set "ISCC=%LOCALAPPDATA%\Programs\Inno Setup 6\ISCC.exe"
if not exist "%ISCC%" set "ISCC=%ProgramFiles(x86)%\Inno Setup 6\ISCC.exe"
if not exist "%ISCC%" (
  echo Inno Setup 6 not found. Install it: winget install JRSoftware.InnoSetup
  goto :fail
)

echo Building TEST installer...
"%ISCC%" /DTEST installer\rwall.iss || goto :fail
echo.
echo Done: installer\output\rwall-test-setup-0.7.0-test.exe
echo This TEST installer is SAFE to run (different AppId, stub exes).
exit /b 0

:fail
echo Build failed.
exit /b 1
