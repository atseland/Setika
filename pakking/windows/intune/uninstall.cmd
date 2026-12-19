@echo off
rem Intune: stille avinstallering for brukeren. Avinstalleringsprogrammet ligger der NSIS installerte.
if not exist "%LOCALAPPDATA%\Setika\uninstall.exe" exit /b 0
"%LOCALAPPDATA%\Setika\uninstall.exe" /S
exit /b %errorlevel%
