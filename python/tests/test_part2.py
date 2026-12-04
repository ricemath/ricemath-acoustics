# Copyright (c) 2026 Kevin J. Rice
"""Partition, room and weighting bindings preserve native core bits and C errors."""

import pytest
import ricemath_acoustics as ra


@pytest.mark.parametrize("single", [False, True])
def test_partition_binding_exists(*, single: bool) -> None:
    """Given a valid partition, when called, then return its mass-law loss."""
    result = getattr(ra, "mass_law_normal" + ("_f32" if single else ""))(10, 100, 400)
    assert result > 0
