# bitbase

Hey! This is a very small personal project I built to get my hands dirty with Rust. Nothing fancy, just a CLI tool to practice the language while doing something actually useful: base conversions and bitwise operations on binary numbers.

I'm learning Rust, so this project is more about the journey than the destination. If you're also learning, feel free to poke around the code.

---

## What it does

Launch it, pick an option from the menu, and follow the prompts.

```
Choose an option:
0) Exit
1) Base N to Decimal
2) Decimal to Base N
3) Base N to Base M
4) Bitwise Operations
5) Variable-length Codec (encode / decode)
```

### Base conversions
- **Base N -> Decimal** — convert any base-N number to base 10
- **Decimal -> Base N** — convert a decimal number to any target base (supports up to base 64: `0-9`, `A-Z`, `a-z`, `+`, `/`)
- **Base N -> Base M** — convert directly between two arbitrary bases

### Bitwise operations (binary strings in, binary string out)
| Operation | Description |
|-----------|-------------|
| `AND`     | Bitwise AND of two binary numbers |
| `OR`      | Bitwise OR of two binary numbers |
| `XOR`     | Bitwise XOR of two binary numbers |
| `SL`      | Shift left by N positions |
| `SR`      | Shift right by N positions |
| `SET_BIT` | Set a specific bit (by position from LSB) to 0 or 1 |

### Variable-length codec (encode / decode)
Uses a prefix-free code dictionary loaded from `src/files/codec_dict.txt`.
- **ENCODE** — pack a text message into bytes using variable-length binary codes
- **DECODE** — decode space-separated hex bytes back into a message

The dictionary is plain text (`CHAR CODE` per line) and can be swapped freely to change the coding scheme.

---

## Running it

You need [Rust](https://www.rust-lang.org/tools/install) installed.

```bash
cargo run
```

That's it.

---

## Project structure

```
src/
├── main.rs
├── errors/
│   └── app_error.rs
├── files/
│   └── codec_dict.txt
├── models/
│   └── number.rs
├── services/
│   ├── base_converter.rs
│   ├── bitwise.rs
│   └── codec.rs
└── utils/
    └── input.rs
```

The code tries to follow clean separation of concerns: services hold the logic, utils handle I/O, and `main.rs` just wires everything together.

---

## License

MIT — see [LICENSE](LICENSE).
