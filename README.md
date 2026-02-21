wl-scroll
------------

A tiny utility to send mouse-wheel scroll events to your wayland compositor.


usage
-----

`wl-scroll up|down|left|right`

development
-----------

`nix develop --command cargo run up`

This builds and runs it with the argument "up" to simulate scrolling up with your mouse wheel


build
-----

`nix develop --command cargo build --release`

This produces an optimized binary at ./target/release/wl-scroll