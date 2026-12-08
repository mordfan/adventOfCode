import os
from pathlib import Path


def count_squares(file_name: str) -> int:
    rows: dict[int, list[int]] = {}
    width: int = 0
    height: int = 0
    with open(os.path.join(Path(__file__).parent.resolve(), '..', '..', 'data', file_name), mode='r', encoding='utf-8') as file:
        for (r, line) in enumerate(file):
            height += 1
            if not width:
                width = len(line.strip())
            Ays = [c for (c, v) in enumerate(line) if v == '#']
            if Ays:
                rows[r] = Ays

    score: int = 0
    As = [(x, y) for y, xs in rows.items() for x in xs if x < (width - 1) and y < (height - 1)]
    for (Ax, Ay) in As:
        Bs = [(x, y, x - Ax, y - Ay) for y, xs in rows.items() for x in xs if x > Ax and y >= Ay and Ax >= ((x - (y - Ay)) - (x - Ax)) >= 0 and Ay < (x - Ax + Ay) < height and 0 <= (x - (y - Ay)) <= x and y < (y + x - Ax) < height]
        for (Bx, By, deltaX, deltaY) in Bs:
            Cx = Bx - deltaY
            Cy = By + deltaX
            Dx = Cx - deltaX
            Dy = Cy - deltaY
            if Cy not in rows:
                continue
            if Cx not in rows[Cy]:
                continue
            if Dy not in rows:
                continue
            if Dx not in rows[Dy]:
                continue
            score += 1

    return score


if __name__ == '__main__':
    assert count_squares('example0.txt') == 1
    assert count_squares('example1p2.txt') == 1
    assert count_squares('example2p2.txt') == 1
    assert count_squares('example3p2.txt') == 1
    assert count_squares('example4p2.txt') == 6
    assert count_squares('example5p2.txt') == 6
    assert count_squares('example6p2.txt') == 5
    assert count_squares('example7p2.txt') == 196

    squares = count_squares('input.txt')
    print(f"{squares=}")
