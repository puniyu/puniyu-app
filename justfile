set windows-shell := ["powershell.exe", "-c"]

default:
    @just --list

check:
    cargo fmt --check
    nsh check
    cargo clippy --locked

test:
    nsh test

run:
    nsh run

build:
    nsh build

package target:
    nsh package --target {{target}}

run-windows:
    nsh run --target windows

run-ios:
    nsh run --target ios

run-android:
    nsh run --target android

build-ios: (package "ios")

build-android: (package "android")
