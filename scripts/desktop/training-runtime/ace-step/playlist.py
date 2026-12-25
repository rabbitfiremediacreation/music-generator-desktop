"""The order in which training hears the songs."""

import random


def song(position, count, seed):
    """Song at a position of an endless playlist that is reshuffled after every pass."""
    order = list(range(count))
    random.Random(f"{seed}:{position // count}").shuffle(order)
    return order[position % count]
