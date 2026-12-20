#!/bin/bash

set -e

SCRIPT_DIR=$(dirname "$0")

source "$SCRIPT_DIR/java_install.sh"
source "$SCRIPT_DIR/docker_install.sh"
docker compose -f "$SCRIPT_DIR/docker-compose.yaml" up -d

source "$SCRIPT_DIR/fastapi/python_venv.sh"

"$SCRIPT_DIR/mvnw" spring-boot:run &