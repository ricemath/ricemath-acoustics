# Assistant examples and search use the same C library as the Python package tests.
step "Assistant: checker self-test, examples and search questions"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_ACOUSTICS_LIB="$PWD/target/release/libricemath_acoustics_capi.so" python3 tools/check_assistant.py pyrmathacoustics --self-test
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_ACOUSTICS_LIB="$PWD/target/release/libricemath_acoustics_capi.so" python3 tools/check_assistant.py pyrmathacoustics
