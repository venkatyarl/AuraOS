#!/bin/bash
# Build and run integration tests in Docker
docker compose -f docker/docker-compose.yml up --build --abort-on-container-exit
