#!/bin/sh
set -eu
python -m venv .venv
. .venv/bin/activate
pip install -e .
echo installed tool-teamfight-tactics-2026
# mu92-a65a
