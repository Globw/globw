@echo off
rem Builds the start-up programs (a process that prints 1) for C++, Go and Java
cd /d %~dp0
call "C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Auxiliary\Build\vcvars64.bat" >nul
cl /nologo /O2 /EHsc hello.cpp /Fehello.exe >nul || exit /b 1
go build -o hello_go.exe .\go\main.go || exit /b 1
javac -d . Hello.java || exit /b 1
echo built
