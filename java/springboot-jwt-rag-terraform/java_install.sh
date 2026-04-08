#!/bin/bash

set -e

if [ $EUID -eq 0 ]; then
    apt update
    export DEBIAN_FRONTEND=noninteractive
    apt install -y openjdk-25-jdk
else
    sudo apt update
    export DEBIAN_FRONTEND=noninteractive
    sudo apt install -y openjdk-25-jdk
fi
