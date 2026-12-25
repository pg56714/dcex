"""Arcus Spot buy and sell-back on testnet through the async client."""

import pytest

from tests.arcus_spot import run_spot_round_trip

pytestmark = [
    pytest.mark.asyncio,
    pytest.mark.live,
    pytest.mark.private,
    pytest.mark.stateful,
]


async def test_spot_round_trip_settles():
    await run_spot_round_trip("async")
