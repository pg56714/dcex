"""A receive takes its message only when it returns it: in order, at once and losing none."""

from __future__ import annotations

import asyncio
import json
from collections.abc import AsyncIterator, Awaitable, Callable
from contextlib import asynccontextmanager
from typing import Any

import pytest
import websockets


@asynccontextmanager
async def _connected(
    peer: Callable[[Any], Awaitable[None]], *, receive_timeout: float = 10
) -> AsyncIterator[Any]:
    from dcex import _native

    async with websockets.serve(peer, "127.0.0.1", 0) as server:
        port = server.sockets[0].getsockname()[1]
        client = _native.BybitPublicWebSocketClient(
            "linear", timeout=receive_timeout, base_url=f"ws://127.0.0.1:{port}"
        )
        await client.connect()
        try:
            yield client
        finally:
            await client.close()


def _numbered(
    total: int, *, every: float = 0, close: bool = False
) -> Callable[[Any], Awaitable[None]]:
    """Return a peer that sends `total` numbered messages."""

    async def peer(connection: Any) -> None:  # noqa: ANN401
        for index in range(total):
            await connection.send(json.dumps(index))
            if every:
                await asyncio.sleep(every)
        if not close:
            async for _ in connection:
                pass

    return peer


async def _next(client: Any) -> Any:  # noqa: ANN401
    return json.loads(bytes(await client.recv()))


async def _read_with_short_timeouts(
    recv: Callable[[], Awaitable[Any]], total: int, wait: float
) -> tuple[list[Any], int]:
    """Read `total` messages, giving up on each receive after `wait` seconds."""
    seen: list[Any] = []
    timeouts = 0
    loop = asyncio.get_running_loop()
    end = loop.time() + 15
    while len(seen) < total and loop.time() < end:
        try:
            seen.append(await asyncio.wait_for(recv(), wait))
        except TimeoutError:
            timeouts += 1
    return seen, timeouts


@pytest.mark.asyncio
@pytest.mark.parametrize("wait", [0.03, 0.001])
async def test_a_receive_that_times_out_loses_no_message(wait: float) -> None:
    """`asyncio.wait_for` around a receive leaves the message for the next one."""
    total = 40
    async with _connected(_numbered(total, every=0.05)) as client:
        seen, timeouts = await _read_with_short_timeouts(lambda: _next(client), total, wait)
    assert timeouts > 0
    assert seen == list(range(total))


@pytest.mark.asyncio
async def test_a_binance_api_receive_that_times_out_loses_no_message() -> None:
    """The WebSocket API client, which has its own receive, loses none either."""
    from dcex import _native

    total = 40
    async with websockets.serve(_numbered(total, every=0.05), "127.0.0.1", 0) as server:
        port = server.sockets[0].getsockname()[1]
        client = _native.BinanceWebSocketApiClient(
            "spot", timeout=10, base_url=f"ws://127.0.0.1:{port}"
        )
        await client.connect()
        try:
            seen, timeouts = await _read_with_short_timeouts(lambda: _next(client), total, 0.03)
        finally:
            await client.close()
    assert timeouts > 0
    assert seen == list(range(total))


@pytest.mark.asyncio
async def test_a_cancelled_receive_that_is_kept_does_not_block_the_next() -> None:
    """Holding on to a cancelled receive does not keep later receives waiting."""
    release = asyncio.Event()

    async def peer(connection: Any) -> None:  # noqa: ANN401
        await release.wait()
        await connection.send("1")
        async for _ in connection:
            pass

    async with _connected(peer) as client:
        receiving = client.recv()
        with pytest.raises(TimeoutError):
            await asyncio.wait_for(receiving, 0.05)
        release.set()
        assert await asyncio.wait_for(_next(client), 3) == 1
        with pytest.raises(RuntimeError, match="already awaited"):
            await receiving


@pytest.mark.asyncio
async def test_receives_called_together_get_the_messages_in_order() -> None:
    """The first receive called gets the first message, and so on."""
    total = 200
    async with _connected(_numbered(total)) as client:
        seen = await asyncio.wait_for(asyncio.gather(*(_next(client) for _ in range(total))), 10)
    assert seen == list(range(total))


@pytest.mark.asyncio
async def test_other_tasks_run_during_a_burst() -> None:
    """Reading a burst that never pauses still gives the event loop its turns."""
    total = 1000
    async with _connected(_numbered(total)) as client:
        await asyncio.sleep(0.5)  # let the whole burst arrive
        turns = 0

        async def other() -> None:
            nonlocal turns
            while True:
                turns += 1
                await asyncio.sleep(0)

        task = asyncio.ensure_future(other())
        try:
            assert [await _next(client) for _ in range(total)] == list(range(total))
        finally:
            task.cancel()
            await asyncio.gather(task, return_exceptions=True)
    assert turns >= total // 65


@pytest.mark.asyncio
async def test_a_closed_connection_is_reported_after_its_last_message() -> None:
    """The messages sent before the close are delivered first, then the close is raised."""
    async with _connected(_numbered(3, close=True)) as client:
        assert [await _next(client) for _ in range(3)] == [0, 1, 2]
        with pytest.raises(RuntimeError, match="connection closed"):
            await client.recv()
        with pytest.raises((RuntimeError, ValueError), match="not connected"):
            await client.recv()


@pytest.mark.asyncio
async def test_closing_the_client_ends_waiting_receives() -> None:
    """Every receive waiting on a silent stream ends when the client is closed."""
    async with _connected(_numbered(0), receive_timeout=30) as client:
        waiting = [asyncio.ensure_future(client.recv()) for _ in range(3)]
        await asyncio.sleep(0.1)
        await client.close()
        ended = await asyncio.wait_for(asyncio.gather(*waiting, return_exceptions=True), 3)
    assert all("not connected" in str(error) for error in ended), ended


def test_a_receive_needs_a_running_event_loop() -> None:
    """Without a loop the call fails at once."""
    from dcex import _native

    client = _native.BybitPublicWebSocketClient("linear", base_url="ws://127.0.0.1:9")
    with pytest.raises(RuntimeError, match="no running event loop"):
        client.recv()
