#!/bin/sh
# Mock package builder tool for testing (replaces rpmbuild)
# Accepts same flags as rpmbuild, prints mock output, exits 0.
echo "mock package builder: rpm mode: $*"
exit 0
