#!/bin/sh
set -eu
test -s presets.txt
grep -q . presets.txt
# 7qnm-b74d
