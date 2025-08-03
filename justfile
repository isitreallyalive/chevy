alias r := run

run *args:
  cargo r --features bevy/dynamic_linking {{args}}