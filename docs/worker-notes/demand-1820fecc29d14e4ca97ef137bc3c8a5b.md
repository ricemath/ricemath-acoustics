# demand-1820fecc notes
- Goal: pin pypa/gh-action-pypi-publish to 7245906f (v1.14.3) in wheels.yml; add tools/check_action_pins.py with --self-test; call from tools/gate.sh.
- Plan: grep old pin, edit workflow, write check script (no network), wire into gate.sh, run gate.
