@echo off
chcp 65001 >nul
title Menyoo en español
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0archivos\instalar.ps1" %*
if errorlevel 1 echo.
echo.
pause
