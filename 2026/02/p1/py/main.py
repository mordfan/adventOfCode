import os
from pathlib import Path

ORDER: str = 'roygbv'
'''Map of distances between points'''
DISTANCES: dict[int, dict[int, int]] = {}


def get_data(file_name: str) -> str:
    with open(os.path.join(Path(__file__).parent.resolve(), '..', '..', 'data', file_name), mode='r', encoding='utf-8') as file:
        return file.readline().strip()


def init() -> None:
    for p1 in range(len(ORDER)):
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


if __name__ == '__main__':
    init()

    assert calculate_distance('obbvb') == 16
    assert calculate_distance('roygbv') == 11
    assert calculate_distance('vbgyor') == 30
    assert calculate_distance('vvvvvv') == 35

    program = get_data('input.txt')
    distance = calculate_distance(program)
    print(f"{distance=}")
