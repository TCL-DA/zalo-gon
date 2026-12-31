@echo off
chcp 65001 >nul
rem Chep ra thu muc tam roi chay: dang go chinh thu muc chua file nay
copy /y "%~dp0cai-dat.ps1" "%TEMP%\thanh-tcl-go.ps1" >nul
cd /d "%TEMP%"
powershell -NoProfile -ExecutionPolicy Bypass -File "%TEMP%\thanh-tcl-go.ps1" -Go %* & pause & exit /b
