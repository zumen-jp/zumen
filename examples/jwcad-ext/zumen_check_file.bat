@REM zumen: inspect or check an external drawing file and place summary note in Jw_cad
@echo off
REM #jww
REM #cd
REM #h0
REM #hc Inspect drawing file with zumen CLI (set ZUMEN_TARGET or pass argument)
REM #1- Pick annotation insertion point
REM #e

setlocal
set "SCRIPT_DIR=%~dp0"
if "%ZUMEN_CLI%"=="" set "ZUMEN_CLI=zumen.exe"
set "TARGET_FILE=%~1"
if "%TARGET_FILE%"=="" set "TARGET_FILE=%ZUMEN_TARGET%"

where pwsh >nul 2>&1
if %ERRORLEVEL%==0 (
  if "%ZUMEN_PROFILE%"=="" (
    pwsh -NoProfile -ExecutionPolicy Bypass -File "%SCRIPT_DIR%jwcad-zumen.ps1" -Mode check-file -Cli "%ZUMEN_CLI%" -TempFile "%CD%\JWC_TEMP.TXT" -TargetFile "%TARGET_FILE%"
  ) else (
    pwsh -NoProfile -ExecutionPolicy Bypass -File "%SCRIPT_DIR%jwcad-zumen.ps1" -Mode check-file -Cli "%ZUMEN_CLI%" -TempFile "%CD%\JWC_TEMP.TXT" -TargetFile "%TARGET_FILE%" -Profile "%ZUMEN_PROFILE%"
  )
) else (
  if "%ZUMEN_PROFILE%"=="" (
    powershell -NoProfile -ExecutionPolicy Bypass -File "%SCRIPT_DIR%jwcad-zumen.ps1" -Mode check-file -Cli "%ZUMEN_CLI%" -TempFile "%CD%\JWC_TEMP.TXT" -TargetFile "%TARGET_FILE%"
  ) else (
    powershell -NoProfile -ExecutionPolicy Bypass -File "%SCRIPT_DIR%jwcad-zumen.ps1" -Mode check-file -Cli "%ZUMEN_CLI%" -TempFile "%CD%\JWC_TEMP.TXT" -TargetFile "%TARGET_FILE%" -Profile "%ZUMEN_PROFILE%"
  )
)
endlocal
