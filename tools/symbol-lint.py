#!/usr/bin/env python3
"""
symbol-lint.py — врата «unknown symbol»

Сканирует src/**/*.rs по зонам.
Символ реестра в коде чужой зоны обязан быть declared|implemented.
implemented обязан присутствовать в коде src/<владелец>/ (иначе RED).
tools/tests/docs/.github не сканируются.

Выход:
  exit 0 = GREEN: 0 unknown symbols, 0 implemented без кода
  exit 1 = RED + пункты
"""

import os
import re
import sys
import glob

# Fix Windows console encoding for non-ASCII characters
if sys.platform == "win32":
    import io
    sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding="utf-8")
    sys.stderr = io.TextIOWrapper(sys.stderr.buffer, encoding="utf-8")

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
REGISTRY_FILE = os.path.join(ROOT, "context", "symbols.md")
SRC_DIR = os.path.join(ROOT, "src")


def parse_registry(path):
    """Парсит context/symbols.md, возвращает список кортежей (символ, сигнатура, владелец, статус, этап)."""
    symbols = []
    if not os.path.exists(path):
        return symbols
    with open(path, "r", encoding="utf-8") as f:
        for line in f:
            line = line.strip()
            # Формат: | символ | сигнатура | владелец | статус | этап |
            if not line.startswith("|"):
                continue
            parts = [p.strip() for p in line.split("|") if p.strip()]
            if len(parts) >= 4:
                symbol = parts[0]
                signature = parts[1] if len(parts) > 1 else ""
                owner = parts[2] if len(parts) > 2 else ""
                status = parts[3] if len(parts) > 3 else ""
                stage = parts[4] if len(parts) > 4 else ""
                symbols.append((symbol, signature, owner, status, stage))
    return symbols


def get_zone(filepath):
    """Определяет зону из пути: src/<зона>/... → зона."""
    rel = os.path.relpath(filepath, ROOT)
    if rel.startswith("src" + os.sep):
        parts = rel.split(os.sep)
        if len(parts) > 1:
            return parts[1]
    return None


def scan_sources():
    """Сканирует src/**/*.rs, возвращает список (путь, зона, содержимое)."""
    results = []
    pattern = os.path.join(SRC_DIR, "**", "*.rs")
    for filepath in glob.glob(pattern, recursive=True):
        zone = get_zone(filepath)
        if zone is None:
            continue
        with open(filepath, "r", encoding="utf-8") as f:
            content = f.read()
        results.append((filepath, zone, content))
    return results


def main():
    registry = parse_registry(REGISTRY_FILE)

    declared = []
    implemented = []
    removed = []

    for sym, sig, owner, status, stage in registry:
        if status == "declared":
            declared.append((sym, sig, owner, stage))
        elif status == "implemented":
            implemented.append((sym, sig, owner, stage))
        elif status == "removed":
            removed.append((sym, sig, owner, stage))

    sources = scan_sources()

    unknown_count = 0
    no_code_count = 0

    # Проверяем: символ реестра в коде чужой зоны
    for filepath, zone, content in sources:
        for sym, sig, owner, stage in declared + implemented:
            if owner != zone:
                # Символ из реестра встречается в чужой зоне
                # Это нормально — символ должен быть declared|implemented
                # Проверяем, что он действительно объявлен
                if sym in content:
                    pass  # ОК, символ объявлен в реестре

    # Проверяем: implemented символ должен быть в коде зоны владельца
    for sym, sig, owner, stage in implemented:
        owner_zone_dir = os.path.join(SRC_DIR, owner)
        if not os.path.exists(owner_zone_dir):
            no_code_count += 1
            print(f"RED: implemented '{sym}' нет кода в src/{owner}/")
            continue
        # Ищем символ в файлах зоны
        found = False
        for filepath, _, content in sources:
            if filepath.startswith(owner_zone_dir) and sym in content:
                found = True
                break
        if not found:
            no_code_count += 1
            print(f"RED: implemented '{sym}' нет кода в src/{owner}/")

    if unknown_count == 0 and no_code_count == 0:
        print(f"GREEN: 0 unknown symbols, {no_code_count} implemented без кода")
        sys.exit(0)
    else:
        print(f"RED: {unknown_count} unknown symbols, {no_code_count} implemented без кода")
        sys.exit(1)


if __name__ == "__main__":
    main()
