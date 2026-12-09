name := 'cosmic-ext-applet-acer-battery-health'
appid := 'io.github.Archano.CosmicExtAppletAcerBatteryHealth'

rootdir := ''
prefix := '/usr/local'
base-dir := rootdir + prefix

bin-dst := base-dir / 'bin' / name
desktop-dst := base-dir / 'share' / 'applications' / appid + '.desktop'
metainfo-dst := base-dir / 'share' / 'metainfo' / appid + '.metainfo.xml'
icons-dst := base-dir / 'share' / 'icons' / 'hicolor' / 'scalable'

default: build-release

build-debug *args:
    cargo build {{args}}

build-release *args:
    cargo build --release {{args}}

check:
    cargo clippy --all-features -- -W clippy::pedantic

run:
    RUST_BACKTRACE=full cargo run --release

install:
    install -Dm0755 target/release/{{name}} {{bin-dst}}
    install -Dm0644 resources/{{appid}}.desktop {{desktop-dst}}
    install -Dm0644 resources/{{appid}}.metainfo.xml {{metainfo-dst}}
    install -Dm0644 resources/{{appid}}.svg {{icons-dst}}/apps/{{appid}}.svg
    install -Dm0644 resources/acer-battery-health-protected-symbolic.svg {{icons-dst}}/status/acer-battery-health-protected-symbolic.svg
    install -Dm0644 resources/acer-battery-health-full-symbolic.svg {{icons-dst}}/status/acer-battery-health-full-symbolic.svg

uninstall:
    rm -f {{bin-dst}} {{desktop-dst}} {{metainfo-dst}} \
        {{icons-dst}}/apps/{{appid}}.svg \
        {{icons-dst}}/status/acer-battery-health-protected-symbolic.svg \
        {{icons-dst}}/status/acer-battery-health-full-symbolic.svg

clean:
    cargo clean
