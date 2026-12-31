# Blood kernel

```sh
curl -fsSL https://blood-lang.org/install.sh | sh
export PATH="$HOME/.blood/bin:$PATH"
cd blood
blood test
blood run
```

`blood run` prints one integer: the shared checksum. The harness compares
it with `benchmark/vectors.json`. Record `blood --version` (or the exact
command your install provides) alongside any timing you publish, because
Blood is pre-alpha and makes no backward-compatibility promise before 1.0.
