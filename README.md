numstore-rs
===========

Rust bindings for [Numstore](https://github.com/NumstoreDB/Numstore), an
embedded ACID database for arrays.

```rust
use numstore_rs::{Database, Result};

fn main() -> Result<()> {
    let db = Database::open("prices.db")?;
    db.execute(None, "create prices f64")?;

    let numbers = [1.5f64, 2.25, 3.75];
    let bytes: Vec<u8> = numbers.iter().flat_map(|n| n.to_le_bytes()).collect();
    db.write(None, &bytes, "insert prices 0 3")?;

    let data = db.read_malloc(None, "read prices")?;
    for chunk in data.chunks_exact(8) {
        println!("{}", f64::from_le_bytes(chunk.try_into().unwrap()));
    }
    Ok(())
}
```

From source
-----------

Numstore is a git submodule in `numstore/`. Clone with `--recursive`:

```sh
git clone --recursive https://github.com/NumstoreDB/numstore-rs
cd numstore-rs
cargo run --example quickstart
```

For an existing clone, run `git submodule update --init --recursive`.

The build needs CMake and a C/C++ compiler. `build.rs` builds libnumstore
from the submodule. To link a libnumstore you built yourself, set
`NUMSTORE_LIB_DIR` to the directory that holds it.

Development
-----------

| Target          | What it does                            |
|-----------------|-----------------------------------------|
| `make build`    | `cargo build`                           |
| `make release`  | `cargo build --release`                 |
| `make test`     | `cargo test`                            |
| `make examples` | Run every example in `build/`           |
| `make doc`      | `cargo doc --no-deps`                   |
| `make package`  | `cargo package`                         |
| `make format`   | `cargo fmt`                             |
| `make lint`     | `cargo clippy` with warnings as errors  |
| `make clean`    | Remove build output and stray databases |

To move to a new numstore, check out the new commit in `numstore/` and
commit the submodule.
