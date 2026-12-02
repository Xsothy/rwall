@echo off
rem Builds rwall.exe and rwall Settings, then the installers in installer\output:
rem rwall-setup-<version>.exe (full) and rwall-update-<version>.exe (update-only, for an installed RWall)
setlocal
cd /d "%~dp0.."

rem Check that all versions match before building
echo Checking version consistency...
set "NODE=C:\Users\Sothy\.config\herd\bin\nvm\node-v22.23.2-win-x64\node.exe"
if not exist "%NODE%" (
  echo Node not found at %NODE%
  goto :fail
)
"%NODE%" scripts\version.mjs || goto :fail
echo.

if not exist "crates\desktop\piano-samples\C4.wav" (
  echo Fetching the piano recordings first...
  node crates\desktop\tools\fetch-piano-samples.mjs || goto :fail
)

rem A copy started from the build folder locks its exe. Only those copies matter: the
rem installed RWall runs from its own folder, so it (and its Settings window) is left alone.
call :not_running "target\release\rwall.exe" || goto :fail
call :not_running "target\release\rwall-settings.exe" || goto :fail

rem the settings app's web page (Svelte), then both exes
pushd apps\settings
if not exist node_modules call npm install --no-audit --no-fund || (popd & goto :fail)
call npm run build || (popd & goto :fail)
popd

cargo build --release -p rwall -p rwall-settings || goto :fail

set "ISCC=%LOCALAPPDATA%\Programs\Inno Setup 6\ISCC.exe"
if not exist "%ISCC%" set "ISCC=%ProgramFiles(x86)%\Inno Setup 6\ISCC.exe"
if not exist "%ISCC%" (
  echo Inno Setup 6 not found. Install it: winget install JRSoftware.InnoSetup
  goto :fail
)
rem Code signing (docs\code-signing.md): with RWALL_SIGN_THUMBPRINT set, both exes are signed
rem here, and Inno Setup signs the installer and its uninstaller. Without it the build is
rem unsigned, fine for testing; release.mjs prepare refuses an unsigned installer.
if "%RWALL_SIGN_THUMBPRINT%"=="" goto :unsigned
echo Signing rwall.exe and rwall-settings.exe...
call installer\sign-file.cmd "target\release\rwall.exe" || goto :fail
call installer\sign-file.cmd "target\release\rwall-settings.exe" || goto :fail
"%ISCC%" /DSIGN "/Srwallsign=$q%CD%\installer\sign-file.cmd$q $f" installer\rwall.iss || goto :fail
"%ISCC%" /DSIGN /DPATCH "/Srwallsign=$q%CD%\installer\sign-file.cmd$q $f" installer\rwall.iss || goto :fail
echo.
echo Done, signed: installer\output
exit /b 0

:unsigned
"%ISCC%" installer\rwall.iss || goto :fail
"%ISCC%" /DPATCH installer\rwall.iss || goto :fail
echo.
echo Done: installer\output
echo WARNING: UNSIGNED build (RWALL_SIGN_THUMBPRINT not set). Do not release it.
exit /b 0

rem Fails when the exe is running: a running exe can't be opened for writing.
:not_running
if not exist "%~1" exit /b 0
2>nul (>>"%~1" (call )) && exit /b 0
echo %~1 is running. Close it and build again.
exit /b 1

:fail
echo Build failed.
exit /b 1
