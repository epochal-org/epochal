"""Official Python client for the Epochal API.

Full documentation: https://docs.epochal.com
"""

from epochal.api._async_client import AsyncClient
from epochal.api._base import MAX_WAIT
from epochal.api._client import Client
from epochal.api._errors import (
    APIError,
    DecodeError,
    EpochalError,
    InvalidArgumentError,
    MissingApiKeyError,
    TransportError,
)
from epochal.api._wire import Duration, Instant

__all__ = [
    "MAX_WAIT",
    "APIError",
    "AsyncClient",
    "Client",
    "DecodeError",
    "Duration",
    "EpochalError",
    "Instant",
    "InvalidArgumentError",
    "MissingApiKeyError",
    "TransportError",
]
