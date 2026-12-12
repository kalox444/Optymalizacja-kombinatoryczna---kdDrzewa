# Drzewo k-d (2D-Tree) – Rust

Implementacja dwuwymiarowego drzewa k-d oraz algorytmów przeszukiwania przestrzeni punktów (projekt z przedmiotu *Optymalizacja kombinatoryczna*).

## Uruchomienie

```
cargo run --release
```


## Format wejścia

1. Liczba wymiarów (`2`) oraz liczba punktów `N`.
2. `N` wierszy ze współrzędnymi punktów `x y` (liczby całkowite `i64`).
3. Liczba poleceń `M`.
4. `M` wierszy z zapytaniami:
   * `FIND x y` – sprawdza, czy punkt `(x, y)` znajduje się w strukturze (`YES` / `NO`).
   * `RANGE a1 b1 a2 b2` – wypisuje punkty należące do prostokąta `[a1, a2] × [b1, b2]`.
   * `NN x y` – wyznacza najbliższego sąsiada (Nearest Neighbor) dla punktu `(x, y)`.

## Przykładowe dane wejściowe

```text
2 4
10 20
5 15
30 40
25 10
3
FIND 10 20
RANGE 0 0 20 25
NN 12 18
```
