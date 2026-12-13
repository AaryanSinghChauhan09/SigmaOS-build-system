#!/bin/sh
# Mock package builder tool for testing (replaces dpkg-buildpackage)
# Accepts same flags as dpkg-buildpackage, creates expected output file, exits 0.
echo "mock package builder: dpkg mode: $*"
exit 0
