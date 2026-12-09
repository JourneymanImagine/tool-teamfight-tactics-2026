"""Named sample presets. Values are examples for the write-up."""

PRESETS = {
    'Item Builder': 'Item Builder for Teamfight Tactics.',
    'Odds Calculator': 'Odds Calculator for Teamfight Tactics.',
    'Comp Tracker nbs': 'Comp Tracker nbs for Teamfight Tactics.',
}


def names():
    return list(PRESETS)


def get(name):
    return PRESETS[name]
# kzkn-f376
