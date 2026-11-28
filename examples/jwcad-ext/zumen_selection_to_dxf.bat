@REM zumen: export Jw_cad selection (JWC_TEMP.TXT) to DXF and place summary note
@echo off
REM #jww
REM #cd
REM #h1
REM #hc Select entities to convert with zumen CLI
REM #1- Pick annotation insertion point
REM #e

setlocal
set "SCRIPT_DIR=%~dp0"
if "%ZUMEN_CLI%"=="" set "ZUMEN_CLI=zumen.exe"
if "%ZUMEN_OUT_DXF%"=="" set "ZUMEN_OUT_DXF=%CD%\zumen_selection.dxf"

where pwsh >nul 2>&1
if %ERRORLEVEL%==0 (
  pwsh -NoProfile -ExecutionPolicy Bypass -File "%SCRIPT_DIR%jwcad-zumen.ps1" -Mode selection-to-dxf -Cli "%ZUMEN_CLI%" -TempFile "%CD%\JWC_TEMP.TXT" -OutDxf "%ZUMEN_OUT_DXF%"
) else (
  powershell -NoProfile -ExecutionPolicy Bypass -File "%SCRIPT_DIR%jwcad-zumen.ps1" -Mode selection-to-dxf -Cli "%ZUMEN_CLI%" -TempFile "%CD%\JWC_TEMP.TXT" -OutDxf "%ZUMEN_OUT_DXF%"
)
endlocal
