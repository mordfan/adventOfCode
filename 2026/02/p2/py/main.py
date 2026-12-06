import os
from collections import Counter
from pathlib import Path

ORDER: str = 'roygbv'
'''Map of distances between points'''
DISTANCES: dict[int, dict[int, int]] = {}
'''Map of distances between points ordered by length descending'''
HIERARCHY: dict[str, list[str]] = {}


def get_data(file_name: str) -> str:
    with open(os.path.join(Path(__file__).parent.resolve(), '..', '..', 'data', file_name), mode='r', encoding='utf-8') as file:
        return file.readline().strip()


def init() -> None:
    for p1 in range(len(ORDER)):
        HIERARCHY[ORDER[p1]] = list(reversed(ORDER[p1 + 1:] + ORDER[:p1]))
        DISTANCES[p1] = {}
        for p2 in range(len(ORDER)):
            d = (p2 - p1) % len(ORDER)
            DISTANCES[p1][p2] = int(d) if d > 0 else len(ORDER)


def calculate_distance(program: str) -> int:
    if len(program) == 0:
        return 0

    distance: int = DISTANCES[0][ORDER.index(program[0])]

    for i in range(len(program) - 1):
        p1 = ORDER.index(program[i])
        p2 = ORDER.index(program[i + 1])
        distance += DISTANCES[p1][p2]

    return distance


def rearrange_program(program: str) -> str:
    new_program: str = ""

    counter = Counter(program)
    current_char: str = 'r'

    while counter:
        if current_char in counter:
            occurrences = counter.pop(current_char)
            new_program += current_char * occurrences

        if not counter:
            break

        for c in HIERARCHY[current_char]:
            if c in counter.keys():
                current_char = c
                break

    return new_program


def part_2(program: str) -> int:
    new_program = rearrange_program(program)
    distance = calculate_distance(new_program)
    return distance


if __name__ == '__main__':
    init()

    assert rearrange_program('rybryb') == 'rrbbyy'
    assert rearrange_program('vrvbvg') == 'rvvvbg'

    assert part_2('rybryb') == 32
    assert part_2('vrvbvg') == 33
    assert part_2('groovyyoyo') == 55
    assert part_2('roygbvroygbvroygbv') == 103

    program = get_data('input.txt')
    distance = part_2(program)
    print(f"{distance=}")
