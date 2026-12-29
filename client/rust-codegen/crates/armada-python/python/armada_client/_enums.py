# @generated — do not edit by hand.
"""The enums of the API.

Each member is a `str` equal to its name, so a member and its name compare equal, and a
parameter takes either.
"""

import enum


class Cause(enum.StrEnum):
    Error = "Error"
    Evicted = "Evicted"
    OOM = "OOM"
    DeadlineExceeded = "DeadlineExceeded"
    Rejected = "Rejected"


class HealthCheckResponseServingStatus(enum.StrEnum):
    UNKNOWN = "UNKNOWN"
    SERVING = "SERVING"
    NOT_SERVING = "NOT_SERVING"


class IngressType(enum.StrEnum):
    """Ingress type is being kept here to maintain backwards compatibility for a while."""

    Ingress = "Ingress"


class JobRunState(enum.StrEnum):
    RUN_STATE_UNKNOWN = "RUN_STATE_UNKNOWN"
    RUN_STATE_LEASED = "RUN_STATE_LEASED"
    RUN_STATE_PENDING = "RUN_STATE_PENDING"
    RUN_STATE_RUNNING = "RUN_STATE_RUNNING"
    RUN_STATE_SUCCEEDED = "RUN_STATE_SUCCEEDED"
    RUN_STATE_FAILED = "RUN_STATE_FAILED"
    RUN_STATE_PREEMPTED = "RUN_STATE_PREEMPTED"
    RUN_STATE_CANCELLED = "RUN_STATE_CANCELLED"
    RUN_STATE_LEASE_EXPIRED = "RUN_STATE_LEASE_EXPIRED"
    RUNS_STATE_LEASE_RETURNED = "RUNS_STATE_LEASE_RETURNED"


class JobState(enum.StrEnum):
    """swagger:model"""

    QUEUED = "QUEUED"
    PENDING = "PENDING"
    RUNNING = "RUNNING"
    SUCCEEDED = "SUCCEEDED"
    FAILED = "FAILED"
    UNKNOWN = "UNKNOWN"
    SUBMITTED = "SUBMITTED"
    LEASED = "LEASED"
    PREEMPTED = "PREEMPTED"
    CANCELLED = "CANCELLED"
    REJECTED = "REJECTED"


class RetryAction(enum.StrEnum):
    RETRY_ACTION_FAIL = "RETRY_ACTION_FAIL"
    RETRY_ACTION_RETRY = "RETRY_ACTION_RETRY"


class ServiceType(enum.StrEnum):
    NodePort = "NodePort"
    Headless = "Headless"
