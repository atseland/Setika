@echo off
rem Intune (Win32-app, installasjonsatferd "Bruker"): installerer Setika for brukeren som er logget inn,
rem uten administratorrettigheter, under %LOCALAPPDATA%\Setika. /S er stille. Se docs/utrulling.md.
for %%f in ("%~dp0Setika_*_x64-setup.exe") do (
  "%%~ff" /S
  exit /b %errorlevel%
)
echo Fant ingen Setika_*_x64-setup.exe ved siden av install.cmd 1>&2
exit /b 2
