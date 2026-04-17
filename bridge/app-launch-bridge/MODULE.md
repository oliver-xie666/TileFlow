# App Launch Bridge Module

## Purpose
This module contains the first executable placeholder for the App Launch Bridge.

The goal is to define the boundary between:
- the host shell
- Android app metadata
- Android app launch requests

## Suggested next steps
1. Define an app metadata struct/model
2. Define a function for listing installed apps
3. Define a function for launching one target app
4. Mock the API if the Android runtime path is not ready yet

## Candidate file layout
- `src/`
- `metadata/`
- `launch/`
- `adapters/`
- `README.md`

## Scope for first demo
- Return mocked installed app data
- Accept a launch request and log/trace it
- Integrate with App Grid later
