"""What the generated client leaves to the caller: which event a stream message holds, a
stream of events that survives a dropped connection, and the queues as a list.

Hand-written, over the generated `ArmadaClient`.
"""

import asyncio
import time
from collections.abc import AsyncIterator, Iterator
from dataclasses import dataclass
from typing import Any

from armada_client._core import ArmadaClient, UnavailableError
from armada_client._core.models import EventMessage, EventStreamMessage, Queue

# The events that an `EventMessage` holds one of: `submitted`, `queued`, `running`, ...
EVENT_TYPES: tuple[str, ...] = tuple(name for name in dir(EventMessage) if not name.startswith("_"))


@dataclass(frozen=True)
class Event:
    """One event of a job set: the event that its stream message holds."""

    id: str
    """The id of the stream message; `from_message_id` of a later call goes on after it."""
    type: str
    """Which event it is: one of `EVENT_TYPES`, such as `"submitted"` or `"failed"`."""
    message: Any
    """The event itself: a `JobSubmittedEvent` for `"submitted"`, and so on."""

    @property
    def job_id(self) -> str:
        return self.message.job_id

    @property
    def job_set_id(self) -> str:
        return self.message.job_set_id

    @property
    def queue(self) -> str:
        return self.message.queue

    @classmethod
    def of(cls, message: EventStreamMessage) -> "Event | None":
        """The event of a stream message; `None` for a message without one."""
        events = message.message
        if events is None:
            return None
        for name in EVENT_TYPES:
            event = getattr(events, name)
            if event is not None:
                return cls(message.id, name, event)
        return None


def _delay(failures: int) -> float:
    return min(0.1 * 2**failures, 5.0)


def watch_events(
    client: ArmadaClient,
    queue: str,
    job_set_id: str,
    *,
    from_message_id: str | None = None,
    watch: bool = True,
    retries: int = 5,
) -> Iterator[Event]:
    """The events of a job set, as they arrive.

    When the server becomes unavailable, the stream is opened again after the last event that
    was read, up to `retries` times in a row. With `watch=False` it ends after the events that
    exist now.
    """
    failures = 0
    while True:
        try:
            stream = client.event.get_job_set_events(
                queue, job_set_id, watch=watch, from_message_id=from_message_id
            )
            for message in stream:
                failures = 0
                from_message_id = message.id
                event = Event.of(message)
                if event is not None:
                    yield event
            return
        except UnavailableError:
            failures += 1
            if failures > retries:
                raise
            time.sleep(_delay(failures))


async def watch_events_async(
    client: ArmadaClient,
    queue: str,
    job_set_id: str,
    *,
    from_message_id: str | None = None,
    watch: bool = True,
    retries: int = 5,
) -> AsyncIterator[Event]:
    """`watch_events` for `async for`."""
    failures = 0
    while True:
        try:
            stream = client.event.get_job_set_events_async(
                queue, job_set_id, watch=watch, from_message_id=from_message_id
            )
            async for message in stream:
                failures = 0
                from_message_id = message.id
                event = Event.of(message)
                if event is not None:
                    yield event
            return
        except UnavailableError:
            failures += 1
            if failures > retries:
                raise
            await asyncio.sleep(_delay(failures))


def list_queues(client: ArmadaClient) -> list[Queue]:
    """Every queue, from the stream of `QueueService.GetQueues`."""
    queues = []
    for message in client.queue.get_queues():
        if message.queue is not None:
            queues.append(message.queue)
        elif message.end is not None:
            break
    return queues


async def list_queues_async(client: ArmadaClient) -> list[Queue]:
    """`list_queues` for `await`."""
    queues = []
    async for message in client.queue.get_queues_async():
        if message.queue is not None:
            queues.append(message.queue)
        elif message.end is not None:
            break
    return queues
