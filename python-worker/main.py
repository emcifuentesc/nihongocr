#!/usr/bin/env python3
"""NihongOCR Python sidecar stub.

Reads NDJSON requests from stdin and writes NDJSON responses to stdout.
For Slice 1, simply responds to ping with pong to verify the protocol.
"""

import json
import sys


def send_response(data: dict) -> None:
    """Write a single NDJSON line to stdout and flush."""
    sys.stdout.write(json.dumps(data) + "\n")
    sys.stdout.flush()


def main() -> None:
    send_response({"type": "status", "status": "loading"})

    # Simulate model loading time
    import time
    time.sleep(1.5)

    send_response({"type": "status", "status": "ready"})

    for line in sys.stdin:
        line = line.strip()
        if not line:
            continue
        try:
            request = json.loads(line)
        except json.JSONDecodeError:
            send_response({"type": "error", "message": "Invalid JSON"})
            continue

        req_type = request.get("type")
        if req_type == "ping":
            send_response({"type": "pong"})
        elif req_type == "ocr":
            # Slice 1: return hardcoded dummy Reading
            send_response({
                "type": "reading",
                "orientation": "horizontal",
                "lines": [
                    {
                        "tokens": [
                            {"surface": "今日", "kana": "きょう", "romaji": "kyou"},
                            {"surface": "は", "kana": "は", "romaji": "wa"},
                            {"surface": "学校", "kana": "がっこう", "romaji": "gakkou"},
                            {"surface": "です", "kana": "です", "romaji": "desu"},
                            {"surface": "。", "kana": "。", "romaji": "。"}
                        ]
                    },
                    {
                        "tokens": [
                            {"surface": "明日", "kana": "あした", "romaji": "ashita"},
                            {"surface": "も", "kana": "も", "romaji": "mo"},
                            {"surface": "行き", "kana": "いき", "romaji": "iki"},
                            {"surface": "ます", "kana": "ます", "romaji": "masu"},
                            {"surface": "。", "kana": "。", "romaji": "。"}
                        ]
                    }
                ]
            })
        else:
            send_response({"type": "error", "message": f"Unknown request type: {req_type}"})


if __name__ == "__main__":
    main()
