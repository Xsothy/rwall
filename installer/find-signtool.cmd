@echo off
rem Sets SIGNTOOL to the newest x64 signtool.exe from the Windows SDK (or keeps one you set).
rem Install it with: winget install Microsoft.WindowsSDK.10.0.26100
if defined SIGNTOOL if exist "%SIGNTOOL%" exit /b 0
set "SIGNTOOL="
for /f "delims=" %%d in ('dir /b /ad /o-n "%ProgramFiles(x86)%\Windows Kits\10\bin\10.*" 2^>nul') do (
  if exist "%ProgramFiles(x86)%\Windows Kits\10\bin\%%d\x64\signtool.exe" (
    set "SIGNTOOL=%ProgramFiles(x86)%\Windows Kits\10\bin\%%d\x64\signtool.exe"
    exit /b 0
  )
)
echo signtool.exe not found. Install the Windows SDK: winget install Microsoft.WindowsSDK.10.0.26100
exit /b 1
