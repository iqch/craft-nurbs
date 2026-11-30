@echo off
setlocal EnableExtensions
pushd "%~dp0..\.." || exit /b 1
powershell.exe -NoLogo -NoProfile -ExecutionPolicy Bypass -File "%~dp0cargo-output.ps1" publish
set "RC=%ERRORLEVEL%"
popd
exit /b %RC%
