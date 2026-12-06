import os
from pathlib import Path


def count_squares_simple(file_name: str) -> int:
    # get data
    data: list[list[str]] = []
    with open(os.path.join(Path(__file__).parent.resolve(), '..', '..', 'data', file_name), mode='r', encoding='utf-8') as file:
        while (line := file.readline().strip()):
            data.append(line)

    # count
    rows = len(data)
    if not rows:
        return 0
    cols = len(data[0])

    score: int = 0
    for r in range(rows - 1):
        for c in range(cols - 1):
            if data[r][c] != '#':  # top-left corner
                continue

            max_size = min(cols - c, rows - r)

            for s in range(1, max_size):
                if data[r + 0][c + s] != '#':  # top-right corner
                    continue
                if data[r + s][c + 0] != '#':  # bottom-left corner
                    continue
                if data[r + s][c + s] != '#':  # bottom-right corner
                    continue
                score += 1

    return score


def count_squares_pairs(file_name: str) -> int:
    rows: dict[int, list[int]] = {}
    with open(os.path.join(Path(__file__).parent.resolve(), '..', '..', 'data', file_name), mode='r', encoding='utf-8') as file:
        for (r, line) in enumerate(file):
            cols = [c for (c, v) in enumerate(line) if v == '#']
            if cols:
                rows[r] = cols

    # A:(Ax, Ay) - B:(Bx, By)
    #     |            |
    # D:(Dx, Dy) - C:(Cx, Cy)

    score: int = 0
    for (Ay, cols) in list(rows.items())[:-1]:
        pairs = [(cols[i], cols[j]) for i in range(len(cols)) for j in range(i + 1, len(cols))]
        for (Ax, Bx) in pairs:
            CDy = Ay + Bx - Ax
            if CDy not in rows:
                continue
            if Ax not in rows[CDy]:
                continue
            if Bx not in rows[CDy]:
                continue
            score += 1

    return score


if __name__ == '__main__':
    assert count_squares_simple('example0.txt') == 1
    assert count_squares_pairs('example0.txt') == 1
    assert count_squares_pairs('example1p1.txt') == 1
    assert count_squares_simple('example1p1.txt') == 1
    assert count_squares_pairs('example2p1.txt') == 1
    assert count_squares_simple('example2p1.txt') == 1
    assert count_squares_pairs('example3p1.txt') == 1
    assert count_squares_simple('example3p1.txt') == 1

    assert count_squares_pairs('example4p1.txt') == 2
    assert count_squares_simple('example4p1.txt') == 2
    assert count_squares_pairs('example5p1.txt') == 2
    assert count_squares_simple('example5p1.txt') == 2
    assert count_squares_pairs('example6p1.txt') == 2
    assert count_squares_simple('example6p1.txt') == 2
    assert count_squares_pairs('example7p1.txt') == 2
    assert count_squares_simple('example7p1.txt') == 2

    assert count_squares_pairs('example8p1.txt') == 5
    assert count_squares_simple('example8p1.txt') == 5

    assert count_squares_pairs('example9p1.txt') == 30
    assert count_squares_simple('example9p1.txt') == 30

    squares = count_squares_simple('input.txt')
    print(f"{squares=}")
    squares = count_squares_pairs('input.txt')
    print(f"{squares=}")
