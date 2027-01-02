<p align="center"><img src=".github/readme/banner.svg" alt="eos-relibc: The C library of E-OS" width="100%"></p>

![fork of: redox-os/relibc](.github/readme/fork.svg) ![license: MIT](.github/readme/license.svg) ![branch: eos-july](.github/readme/branch.svg)

[**E-OS**](https://gitlab.com/E-ForgeDev/e-os) · [**Upstream**](https://gitlab.redox-os.org/redox-os/relibc) · [**Polski**](README.pl.md)

The C library, written in Rust, that programs use to talk to the system. It is linked into each program, so a new version needs the programs rebuilt.

## Place in the system

```text
eos-kernel → eos-relibc → C and C++ programs
```

## What we changed and why

| Area | Change | Why |
|---|---|---|
| Processes | `fork` and `exec` work while other threads are running | Large programs can start other programs safely |
| Rights | A privileged `setuid` and `setgid` also set the saved id | A program that gave up root cannot take it back |
| Loader | Missing weak symbols resolve to zero; static thread storage is laid out correctly | Ported programs start |
| Arithmetic | Overflow checks stay on in release builds | A wrong length stops the program instead of damaging memory |

These are the main ones. Everything we added is in the [history of `eos-july`](https://gitlab.com/E-ForgeDev/eos-relibc/-/commits/eos-july).

## Build

The main repository builds it as part of the system, from [`recipes/core/relibc/recipe.toml`](https://gitlab.com/E-ForgeDev/e-os/-/blob/main/recipes/core/relibc/recipe.toml):

```sh
git clone https://gitlab.com/E-ForgeDev/e-os.git && cd e-os
bash scripts/eos-build.sh x86_64
```

## Test

```sh
./check.sh --test --host    # on Linux
./check.sh --test           # on Redox, with redoxer
```

## More

[Technical details](docs/details.md)

---

[Report a vulnerability](https://gitlab.com/E-ForgeDev/e-os/-/blob/main/SECURITY.md) · MIT, as upstream · Developed on GitLab, copied to GitHub
