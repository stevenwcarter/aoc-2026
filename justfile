test-watch day:
    watchexec -c -w src/bin/{{day}}.rs 'cargo test --bin {{day}}' -- --nocapture

time-watch day args='':
    watchexec -c -w src/bin/{{day}}.rs 'cargo time {{day}} {{args}}'
