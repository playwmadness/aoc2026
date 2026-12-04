_:
  @ just -l -u

[private]
run-all:
  #!/bin/env nu
  ls day* | get name | each { |day|
    cargo run -p $day | complete |
    {
      day: $day,
      part1: ($in.stdout | str trim | lines | get 0 | str substring 9.. ),
      part2: ($in.stdout | str trim | lines | get 1 | str substring 9.. ),
      err: $in.stderr,
      code: $in.exit_code
    } |
    if $in.code == 0 { $in | drop column 2 } else { $in }
  } | sort-by day

latest := `ls -d day*/ | sed 's/day\(.*\)\//\1/' | sort -n | tail -1`
run day=latest:
  #!/bin/sh
  if [ "{{day}}" == "a" ] || [ "{{day}}" == "all" ]
    then exec {{just_executable()}} run-all
    else cargo run -p "day{{day}}" --release
  fi
alias r := run

lint:
  cargo check -q --workspace --all-targets \
    && cargo clippy -q --workspace --all-targets
  @ echo "seems ok"
alias l := lint
