"""Arcus Spot buy and sell-back on testnet through the sync client."""

import asyncio

import pytest

from tests.arcus_spot import run_spot_round_trip

pytestmark = [pytest.mark.live, pytest.mark.private, pytest.mark.stateful]


def test_spot_round_trip_settles():
    asyncio.run(run_spot_round_trip("sync"))
