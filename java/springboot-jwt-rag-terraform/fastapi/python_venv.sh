#!/bin/bash

set -e 

SCRIPT_DIR=$(dirname "$0")

if [ $EUID -eq 0 ]
then
    export DEBIAN_FRONTEND=noninteractive
    apt update
    apt install -y python3 python-is-python3 python3-venv
else
    export DEBIAN_FRONTEND=noninteractive
    sudo apt update
    sudo apt install -y python3 python-is-python3 python3-venv
fi

python -m venv "$SCRIPT_DIR/python_venv"
source "$SCRIPT_DIR/python_venv/bin/activate"

pip install --upgrade pip
pip install torch --index-url https://download.pytorch.org/whl/cpu --timeout 600 --retries 10
pip install -r "$SCRIPT_DIR/requirements.txt"


fastapi dev "$SCRIPT_DIR/main.py" &