create-local name workers='2':
    cargo run -- create --type local --name {{name}} --workers {{workers}}

create-gke name workers='3':
    cargo run -- create --type gke --name {{name}} --workers {{workers}}

list:
    cargo run -- list

metrics cluster='':
    cargo run -- metrics {{if cluster != '' { '--cluster ' + cluster } else { '' }}}

monitor:
    cargo run -- monitor --all

deploy cluster:
    cargo run -- deploy --cluster {{cluster}}

sync source target:
    cargo run -- sync --source {{source}} --target {{target}}

delete name:
    cargo run -- delete --name {{name}} --force

build:
    cargo build --release

test:
    cargo test --all

fmt:
    cargo fmt

clippy:
    cargo clippy -- -D warnings

check: fmt clippy test
