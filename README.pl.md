<p align="center"><img src=".github/readme/banner.pl.svg" alt="eos-relibc: Biblioteka C systemu E-OS" width="100%"></p>

![fork of: redox-os/relibc](.github/readme/fork.svg) ![license: MIT](.github/readme/license.svg) ![branch: eos-july](.github/readme/branch.svg)

[**E-OS**](https://gitlab.com/E-ForgeDev/e-os) · [**Upstream**](https://gitlab.redox-os.org/redox-os/relibc) · [**English**](README.md)

Biblioteka C napisana w Ruście, przez którą programy rozmawiają z systemem. Jest wbudowana w każdy program, więc nowa wersja wymaga ponownej budowy programów.

## Miejsce w systemie

```text
eos-kernel → eos-relibc → programy w C i C++
```

## Co zmieniliśmy i dlaczego

| Obszar | Zmiana | Po co |
|---|---|---|
| Procesy | `fork` i `exec` działają, gdy pracują inne wątki | Duże programy bezpiecznie uruchamiają inne |
| Uprawnienia | Uprzywilejowane `setuid` i `setgid` ustawiają też zapisany identyfikator | Program, który oddał roota, nie odzyska go |
| Ładowanie | Brakujące słabe symbole dają zero; statyczna pamięć wątków jest ułożona poprawnie | Przeniesione programy się uruchamiają |
| Arytmetyka | Kontrola przepełnień działa także w wydaniu | Błędna długość zatrzymuje program, zamiast psuć pamięć |

To najważniejsze zmiany. Wszystko, co dodaliśmy, jest w [historii gałęzi `eos-july`](https://gitlab.com/E-ForgeDev/eos-relibc/-/commits/eos-july).

## Budowa

Buduje je główne repozytorium jako część systemu, według [`recipes/core/relibc/recipe.toml`](https://gitlab.com/E-ForgeDev/e-os/-/blob/main/recipes/core/relibc/recipe.toml):

```sh
git clone https://gitlab.com/E-ForgeDev/e-os.git && cd e-os
bash scripts/eos-build.sh x86_64
```

## Testy

```sh
./check.sh --test --host    # w Linuksie
./check.sh --test           # w Redoksie, przez redoxer
```

## Więcej

[Szczegóły techniczne](docs/details.md) (po angielsku)

---

[Zgłoś lukę w zabezpieczeniach](https://gitlab.com/E-ForgeDev/e-os/-/blob/main/SECURITY.md) · MIT, jak upstream · Rozwijane na GitLabie, kopia na GitHubie
