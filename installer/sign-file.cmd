@echo off
rem Signs one file with your code-signing certificate and an RFC 3161 timestamp.
rem   installer\sign-file.cmd <file>
rem build-setup.cmd calls it for rwall.exe and rwall-settings.exe, and Inno Setup calls it for
rem the installer and its uninstaller. Setup: docs/code-signing.md.
rem
rem The certificate is never in this repo. It sits in your Windows certificate store, put there
rem by the CA's cloud-signing app (Certum SimplySign Desktop, or SSL.com eSigner CKA), and is
rem picked by its SHA-1 thumbprint:
rem   RWALL_SIGN_THUMBPRINT   required, e.g. 0123456789ABCDEF0123456789ABCDEF01234567
rem   RWALL_SIGN_TIMESTAMP    optional, default http://time.certum.pl (SSL.com: http://ts.ssl.com)
setlocal
if "%~1"=="" (
  echo Usage: sign-file.cmd ^<file^>
  exit /b 1
)
if not exist "%~1" (
  echo %~1 not found
  exit /b 1
)
if "%RWALL_SIGN_THUMBPRINT%"=="" (
  echo RWALL_SIGN_THUMBPRINT is not set. See docs\code-signing.md
  exit /b 1
)
if "%RWALL_SIGN_TIMESTAMP%"=="" set "RWALL_SIGN_TIMESTAMP=http://time.certum.pl"

call "%~dp0find-signtool.cmd" || exit /b 1

rem A timestamp server can be briefly down: try three times before giving up.
for /l %%i in (1,1,3) do (
  "%SIGNTOOL%" sign /sha1 %RWALL_SIGN_THUMBPRINT% /fd sha256 /tr "%RWALL_SIGN_TIMESTAMP%" /td sha256 /d "rwall" /du "https://rwall.lorsothy.app" "%~1" && goto :verify
  echo Signing failed, retrying in 5 seconds...
  >nul timeout /t 5 /nobreak
)
echo Could not sign %~1
exit /b 1

:verify
"%SIGNTOOL%" verify /pa /q "%~1" || (
  echo %~1 is signed but does not verify
  exit /b 1
)
exit /b 0
