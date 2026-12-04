_:
  @ just -l -u

lint:
  cargo check -q --workspace --all-targets \
    && cargo clippy -q --workspace --all-targets
  @ echo "seems ok"
alias l := lint
