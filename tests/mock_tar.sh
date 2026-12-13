#!/bin/sh
# Mock archive tool for testing (replaces tar)
# Parses -czf <output> -C <dir> . and creates the output file.
# Usage: mock_tar.sh -czf <output_path> -C <source_dir> .
OUTPUT=""
while [ $# -gt 0 ]; do
    case "$1" in
        -czf)
            OUTPUT="$2"
            shift 2
            ;;
        *)
            shift
            ;;
    esac
done

if [ -n "$OUTPUT" ]; then
    touch "$OUTPUT"
fi

echo "mock archive tool: created $OUTPUT"
exit 0
