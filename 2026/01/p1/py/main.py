from collections import defaultdict
from collections.abc import Iterator
from pathlib import Path
from os import path
from typing import DefaultDict


def get_data(file_name: str) -> Iterator[int]:
    with open(path.join(Path(__file__).parent.resolve(), '..', '..', 'data', file_name), mode='r', encoding='utf-8') as file:
        while (line := file.readline().rstrip()):
            yield int(line)


def main(file_name: str) -> None:
    counter: DefaultDict[int, int] = defaultdict(int)
    for i in get_data(file_name):
        counter[i] += 1

    score: int = 1
    for k, v in sorted(counter.items(), key=lambda item: item[1], reverse=True)[:3]:
        score *= k

    print(f"{score=}")


if __name__ == '__main__':
    print(__file__)
    # main('example.txt')
    main('input.txt')
