## Rozwiązanie naiwne 

Zgodnie ze specyfikacją projektu  wersję naiwną służy do testów oraz weryfikacji poprawności  2D-drzewa

### Zasada działania i złożoność
Punkty przechowywane są w wektorze (`Vec<Punkt>`) a  zapytanie wykonuje sie liniowo po całym zbiorze $O(n)$:

* **`FIND x y`** – liniowe sprawdzenie czy punkt o podanych współrzędnych znajduje się w wektorze (`YES` / `NO`).
* **`RANGE a1 b1 a2 b2`** – wybranie wszystkich punktów z przedziału $x \in [a_1, b_1]$ oraz $y \in [a_2, b_2]$, a następnie posortowanie wyniku leksykograficznie po $(x, y)$.
* **`NN x y`** – wyznaczenie najbliższego sąsiada na podstawie euklidesa $(p_x - x)^2 + (p_y - y)^2$ `i64` bez pierwiastkowania Remisy rozstrzygane są na korzyść punktu o mniejszym `x` a przy równym `x` – o mniejszym `y`. Dla pustego zbioru program wypisuje `EMPTY`

### Uruchomienie testów
cargo run < test.txt