"""
Token Source Example

Authenticates with tokens from a function of your own instead of an API key.
The client never holds the key and never requests /api/auth/token itself: it
calls the function when it has no token, when the cached one is about to
expire, and once after a 401.

In production the token comes from a service that keeps the API key. Here the
example plays that service, by exchanging the key itself.

Run with: python client_token_source.py
"""

import asyncio
import json
import os
import urllib.request
from pathlib import Path

from dotenv import load_dotenv
from ekodb_client import Client

env_path = Path(__file__).parent.parent / ".env"
load_dotenv(env_path)

BASE_URL = os.getenv("API_BASE_URL", "http://localhost:8080")


def issue_token() -> str:
    """Stand in for the service that issues tokens: exchange the API key."""
    api_key = os.getenv("API_BASE_KEY", "a-test-api-key-from-ekodb-0123456789")
    request = urllib.request.Request(
        f"{BASE_URL}/api/auth/token",
        data=json.dumps({"api_key": api_key}).encode(),
        headers={"Content-Type": "application/json"},
    )
    with urllib.request.urlopen(request, timeout=10) as response:
        return json.load(response)["token"]


async def token_source() -> str:
    # A source may be a plain function or, as here, a coroutine function.
    return await asyncio.to_thread(issue_token)


async def main():
    print("=== Token Source Example ===\n")

    # No api_key: the client asks token_source for every token it needs.
    client = Client.new(BASE_URL, token_source=token_source)

    collections = await client.list_collections()
    print(f"✓ Listed {len(collections)} collections with a token from the source")

    # The source is asked again once the cache is cleared.
    await client.clear_token_cache()
    await client.list_collections()
    print("✓ Asked the source for a new token after clearing the cache")

    print("\n✓ Token source example complete")


if __name__ == "__main__":
    asyncio.run(main())
