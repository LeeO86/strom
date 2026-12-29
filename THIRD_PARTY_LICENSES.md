# Third-party software in the image

Made by `docker/third-party.sh`. Strom itself is MIT or Apache-2.0. In the image this file and the licence texts (`licenses/`) are in `/usr/share/doc/strom/`.

- **MXL** (`libmxl.so`, `libgstmxl.so`), <https://github.com/dmf-mxl/mxl>: Apache-2.0.
- **GStreamer** 1.26 of Ubuntu with its plugin packages, loaded at run time: LGPL-2.1-or-later. Two of these packages bring in GPL-2.0-or-later software: `gstreamer1.0-libav` uses Ubuntu's FFmpeg, which is built with x264 and x265, and `gstreamer1.0-plugins-ugly` uses x264, a52dec, libdvdread and libmpeg2. That is why the image label names the GPL.
- **libgstdecklink.so**, patched from GStreamer 1.22 (see `tools/patched-gstreamer-plugins`): LGPL-2.1-or-later.
- **Ubuntu 25.10**: names and versions of all packages are in `ubuntu-packages.txt` next to this file in the image, licence texts in `/usr/share/doc/<package>/copyright`, sources at <https://launchpad.net/ubuntu>.
- Only in `strom-full`: **gstcefsrc** (<https://github.com/centricular/gstcefsrc>), the **Chromium Embedded Framework** (BSD-3-Clause, with the licences of Chromium) and more Ubuntu packages (Xvfb, NSS).

The libraries below are linked into Strom, its web UI and MXL. The Rust crates are linked statically, also the ones under LGPL-3.0-or-later (`gst-plugins-lsp`, `lsp-dsp-lib`, `lsp-dsp-units`) and MPL-2.0. The source and the build files of Strom are public, so it can be built again with changed versions of them.

| Name | Version | Licence | Source | Use | Text |
| --- | --- | --- | --- | --- | --- |
| accesskit | 0.24.0 | MIT OR Apache-2.0 | https://github.com/AccessKit/accesskit | program | no text in the crate |
| accesskit | 0.24.0 | MIT OR Apache-2.0 | https://github.com/AccessKit/accesskit | web UI | no text in the crate |
| accesskit_atspi_common | 0.18.1 | MIT OR Apache-2.0 | https://github.com/AccessKit/accesskit | program | no text in the crate |
| accesskit_consumer | 0.36.0 | MIT OR Apache-2.0 | https://github.com/AccessKit/accesskit | program | no text in the crate |
| accesskit_unix | 0.21.1 | MIT OR Apache-2.0 | https://github.com/AccessKit/accesskit | program | no text in the crate |
| accesskit_winit | 0.32.2 | Apache-2.0 | https://github.com/AccessKit/accesskit | program | no text in the crate |
| adler2 | 2.0.1 | 0BSD OR MIT OR Apache-2.0 | https://github.com/oyvindln/adler2 | program | adler2-2.0.1-LICENSE-0BSD adler2-2.0.1-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| adler2 | 2.0.1 | 0BSD OR MIT OR Apache-2.0 | https://github.com/oyvindln/adler2 | web UI | adler2-2.0.1-LICENSE-0BSD adler2-2.0.1-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| ahash | 0.8.12 | MIT OR Apache-2.0 | https://github.com/tkaitchuck/ahash | program | ahash-0.8.12-LICENSE-APACHE ahash-0.8.12-LICENSE-MIT |
| ahash | 0.8.12 | MIT OR Apache-2.0 | https://github.com/tkaitchuck/ahash | web UI | ahash-0.8.12-LICENSE-APACHE ahash-0.8.12-LICENSE-MIT |
| aho-corasick | 1.1.4 | Unlicense OR MIT | https://github.com/BurntSushi/aho-corasick | libgstmxl | aho-corasick-1.1.4-LICENSE-MIT aho-corasick-1.1.4-COPYING aho-corasick-1.1.4-UNLICENSE |
| aho-corasick | 1.1.4 | Unlicense OR MIT | https://github.com/BurntSushi/aho-corasick | program | aho-corasick-1.1.4-LICENSE-MIT aho-corasick-1.1.4-COPYING aho-corasick-1.1.4-UNLICENSE |
| allocator-api2 | 0.2.21 | MIT OR Apache-2.0 | https://github.com/zakarumych/allocator-api2 | program | allocator-api2-0.2.21-LICENSE-APACHE allocator-api2-0.2.21-LICENSE-MIT |
| anstream | 1.0.0 | MIT OR Apache-2.0 | https://github.com/rust-cli/anstyle.git | program | anstream-1.0.0-LICENSE-APACHE anstream-1.0.0-LICENSE-MIT |
| anstyle | 1.0.14 | MIT OR Apache-2.0 | https://github.com/rust-cli/anstyle.git | program | anstream-1.0.0-LICENSE-APACHE anstream-1.0.0-LICENSE-MIT |
| anstyle-parse | 1.0.0 | MIT OR Apache-2.0 | https://github.com/rust-cli/anstyle.git | program | anstream-1.0.0-LICENSE-APACHE anstream-1.0.0-LICENSE-MIT |
| anstyle-query | 1.1.5 | MIT OR Apache-2.0 | https://github.com/rust-cli/anstyle.git | program | anstream-1.0.0-LICENSE-APACHE anstream-1.0.0-LICENSE-MIT |
| anyhow | 1.0.102 | MIT OR Apache-2.0 | https://github.com/dtolnay/anyhow | program | anyhow-1.0.102-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| anymap3 | 1.0.1 | BlueOak-1.0.0 OR MIT OR Apache-2.0 | https://github.com/reivilibre/anymap3 | program | anymap3-1.0.1-COPYING |
| arboard | 3.6.1 | MIT OR Apache-2.0 | https://github.com/1Password/arboard | program | arboard-3.6.1-LICENSE-APACHE.txt arboard-3.6.1-LICENSE-MIT.txt |
| arc-swap | 1.9.1 | MIT OR Apache-2.0 | https://github.com/vorner/arc-swap | program | ahash-0.8.12-LICENSE-APACHE arc-swap-1.9.1-LICENSE-MIT |
| array-init | 2.1.0 | MIT OR Apache-2.0 | https://github.com/Manishearth/array-init/ | program | array-init-2.1.0-LICENSE-APACHE array-init-2.1.0-LICENSE-MIT |
| arrayvec | 0.7.6 | MIT OR Apache-2.0 | https://github.com/bluss/arrayvec | program | ahash-0.8.12-LICENSE-APACHE arrayvec-0.7.6-LICENSE-MIT |
| arrayvec | 0.7.6 | MIT OR Apache-2.0 | https://github.com/bluss/arrayvec | web UI | ahash-0.8.12-LICENSE-APACHE arrayvec-0.7.6-LICENSE-MIT |
| ash | 0.38.0+1.3.281 | MIT OR Apache-2.0 | https://github.com/ash-rs/ash | program | ash-0.38.0+1.3.281-LICENSE-APACHE ash-0.38.0+1.3.281-LICENSE-MIT |
| as-raw-xcb-connection | 1.0.1 | MIT OR Apache-2.0 | https://github.com/psychon/as-raw-xcb-connection | program | as-raw-xcb-connection-1.0.1-LICENSE-APACHE as-raw-xcb-connection-1.0.1-LICENSE-MIT |
| async-broadcast | 0.7.2 | MIT OR Apache-2.0 | https://github.com/smol-rs/async-broadcast | program | async-broadcast-0.7.2-LICENSE-APACHE async-broadcast-0.7.2-LICENSE-MIT |
| async-channel | 2.5.0 | Apache-2.0 OR MIT | https://github.com/smol-rs/async-channel | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| async-executor | 1.14.0 | Apache-2.0 OR MIT | https://github.com/smol-rs/async-executor | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| async-io | 2.6.0 | Apache-2.0 OR MIT | https://github.com/smol-rs/async-io | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| async-lock | 3.4.2 | Apache-2.0 OR MIT | https://github.com/smol-rs/async-lock | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| async-process | 2.5.0 | Apache-2.0 OR MIT | https://github.com/smol-rs/async-process | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| async-recursion | 1.1.1 | MIT OR Apache-2.0 | https://github.com/dcchut/async-recursion | program | async-recursion-1.1.1-LICENSE-APACHE async-recursion-1.1.1-LICENSE-MIT |
| async-signal | 0.2.14 | Apache-2.0 OR MIT | https://github.com/smol-rs/async-signal | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| async-task | 4.7.1 | Apache-2.0 OR MIT | https://github.com/smol-rs/async-task | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| async-trait | 0.1.89 | MIT OR Apache-2.0 | https://github.com/dtolnay/async-trait | program | anyhow-1.0.102-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| async-tungstenite | 0.34.1 | MIT | https://github.com/sdroege/async-tungstenite | program | async-tungstenite-0.34.1-LICENSE |
| atoi | 2.0.0 | MIT | https://github.com/pacman82/atoi-rs | program | atoi-2.0.0-LICENSE |
| atomic_refcell | 0.1.13 | Apache-2.0/MIT | https://github.com/bholley/atomic_refcell | libgstmxl | atomic_refcell-0.1.13-LICENSE.APACHE atomic_refcell-0.1.13-LICENSE.MIT |
| atomic_refcell | 0.1.14 | Apache-2.0 OR MIT | https://github.com/mozilla/atomic_refcell | program | atomic_refcell-0.1.14-LICENSE.APACHE atomic_refcell-0.1.14-LICENSE.MIT |
| atomic-waker | 1.1.2 | Apache-2.0 OR MIT | https://github.com/smol-rs/atomic-waker | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT atomic-waker-1.1.2-LICENSE-THIRD-PARTY |
| atspi | 0.29.0 | Apache-2.0 OR MIT | https://github.com/odilia-app/atspi | program | atspi-common-0.13.0-LICENSE-APACHE2.txt atspi-common-0.13.0-LICENSE-MIT.txt |
| atspi-common | 0.13.0 | Apache-2.0 OR MIT | https://github.com/odilia-app/atspi | program | atspi-common-0.13.0-LICENSE-APACHE2.txt atspi-common-0.13.0-LICENSE-MIT.txt |
| atspi-proxies | 0.13.0 | Apache-2.0 OR MIT | https://github.com/odilia-app/atspi | program | atspi-common-0.13.0-LICENSE-APACHE2.txt atspi-common-0.13.0-LICENSE-MIT.txt |
| aws-lc-rs | 1.17.0 | ISC AND (Apache-2.0 OR ISC) | https://github.com/aws/aws-lc-rs | program | aws-lc-rs-1.17.0-LICENSE |
| aws-lc-sys | 0.41.0 | ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0) | https://github.com/aws/aws-lc-rs | program | aws-lc-sys-0.41.0-LICENSE |
| axum | 0.8.9 | MIT | https://github.com/tokio-rs/axum | program | axum-0.8.9-LICENSE |
| axum-core | 0.5.6 | MIT | https://github.com/tokio-rs/axum | program | axum-core-0.5.6-LICENSE |
| axum-server | 0.8.0 | MIT | https://github.com/programatik29/axum-server | program | axum-server-0.8.0-LICENSE |
| base64 | 0.22.1 | MIT OR Apache-2.0 | https://github.com/marshallpierce/rust-base64 | program | ahash-0.8.12-LICENSE-APACHE base64-0.22.1-LICENSE-MIT |
| base64 | 0.22.1 | MIT OR Apache-2.0 | https://github.com/marshallpierce/rust-base64 | web UI | ahash-0.8.12-LICENSE-APACHE base64-0.22.1-LICENSE-MIT |
| base64 | 0.23.1 | MIT OR Apache-2.0 | https://github.com/marshallpierce/rust-base64 | program | ahash-0.8.12-LICENSE-APACHE base64-0.23.1-LICENSE-MIT |
| bcrypt | 0.19.3 | MIT | https://github.com/Keats/rust-bcrypt | program | bcrypt-0.19.3-LICENSE |
| bitflags | 1.3.2 | MIT/Apache-2.0 | https://github.com/bitflags/bitflags | program | ahash-0.8.12-LICENSE-APACHE bitflags-1.3.2-LICENSE-MIT |
| bitflags | 2.10.0 | MIT OR Apache-2.0 | https://github.com/bitflags/bitflags | libgstmxl | bitflags-2.10.0-LICENSE-APACHE bitflags-2.10.0-LICENSE-MIT |
| bitflags | 2.11.1 | MIT OR Apache-2.0 | https://github.com/bitflags/bitflags | program | ahash-0.8.12-LICENSE-APACHE bitflags-1.3.2-LICENSE-MIT |
| bitflags | 2.11.1 | MIT OR Apache-2.0 | https://github.com/bitflags/bitflags | web UI | ahash-0.8.12-LICENSE-APACHE bitflags-1.3.2-LICENSE-MIT |
| bit-set | 0.9.1 | Apache-2.0 OR MIT | https://github.com/contain-rs/bit-set | program | bit-set-0.9.1-LICENSE-APACHE bit-set-0.9.1-LICENSE-MIT |
| bitstream-io | 4.10.0 | MIT/Apache-2.0 | https://github.com/tuffy/bitstream-io | libgstmxl | bitflags-2.10.0-LICENSE-APACHE bitstream-io-4.10.0-LICENSE-MIT |
| bitstream-io | 4.10.0 | MIT/Apache-2.0 | https://github.com/tuffy/bitstream-io | program | ahash-0.8.12-LICENSE-APACHE bitstream-io-4.10.0-LICENSE-MIT |
| bit-vec | 0.9.1 | Apache-2.0 OR MIT | https://github.com/contain-rs/bit-vec | program | bit-set-0.9.1-LICENSE-APACHE bit-vec-0.9.1-LICENSE-MIT |
| block-buffer | 0.10.4 | MIT OR Apache-2.0 | https://github.com/RustCrypto/utils | program | block-buffer-0.10.4-LICENSE-APACHE block-buffer-0.10.4-LICENSE-MIT |
| block-buffer | 0.12.1 | MIT OR Apache-2.0 | https://github.com/RustCrypto/utils | program | block-buffer-0.10.4-LICENSE-APACHE block-buffer-0.12.1-LICENSE-MIT |
| blocking | 1.6.2 | Apache-2.0 OR MIT | https://github.com/smol-rs/blocking | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| blowfish | 0.10.0 | MIT OR Apache-2.0 | https://github.com/RustCrypto/block-ciphers | program | block-buffer-0.10.4-LICENSE-APACHE blowfish-0.10.0-LICENSE-MIT |
| bumpalo | 3.20.2 | MIT OR Apache-2.0 | https://github.com/fitzgen/bumpalo | web UI | ahash-0.8.12-LICENSE-APACHE bumpalo-3.20.2-LICENSE-MIT |
| bytemuck | 1.25.0 | Zlib OR Apache-2.0 OR MIT | https://github.com/Lokathor/bytemuck | program | bytemuck_derive-1.10.2-LICENSE-APACHE bytemuck_derive-1.10.2-LICENSE-MIT bytemuck_derive-1.10.2-LICENSE-ZLIB |
| bytemuck | 1.25.0 | Zlib OR Apache-2.0 OR MIT | https://github.com/Lokathor/bytemuck | web UI | bytemuck_derive-1.10.2-LICENSE-APACHE bytemuck_derive-1.10.2-LICENSE-MIT bytemuck_derive-1.10.2-LICENSE-ZLIB |
| bytemuck_derive | 1.10.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/Lokathor/bytemuck | program | bytemuck_derive-1.10.2-LICENSE-APACHE bytemuck_derive-1.10.2-LICENSE-MIT bytemuck_derive-1.10.2-LICENSE-ZLIB |
| bytemuck_derive | 1.10.2 | Zlib OR Apache-2.0 OR MIT | https://github.com/Lokathor/bytemuck | web UI | bytemuck_derive-1.10.2-LICENSE-APACHE bytemuck_derive-1.10.2-LICENSE-MIT bytemuck_derive-1.10.2-LICENSE-ZLIB |
| byteorder | 1.5.0 | Unlicense OR MIT | https://github.com/BurntSushi/byteorder | program | aho-corasick-1.1.4-LICENSE-MIT aho-corasick-1.1.4-COPYING aho-corasick-1.1.4-UNLICENSE |
| byteorder-lite | 0.1.0 | Unlicense OR MIT | https://github.com/image-rs/byteorder-lite | program | aho-corasick-1.1.4-LICENSE-MIT aho-corasick-1.1.4-UNLICENSE |
| byteorder-lite | 0.1.0 | Unlicense OR MIT | https://github.com/image-rs/byteorder-lite | web UI | aho-corasick-1.1.4-LICENSE-MIT aho-corasick-1.1.4-UNLICENSE |
| bytes | 1.11.1 | MIT | https://github.com/tokio-rs/bytes | program | bytes-1.11.1-LICENSE |
| bytes | 1.11.1 | MIT | https://github.com/tokio-rs/bytes | web UI | bytes-1.11.1-LICENSE |
| byte-slice-cast | 1.2.3 | MIT | https://github.com/sdroege/bytes-num-slice-cast | program | byte-slice-cast-1.2.3-LICENSE |
| cairo-rs | 0.22.9 | MIT | https://github.com/gtk-rs/gtk-rs-core | program | cairo-rs-0.22.9-LICENSE |
| cairo-sys-rs | 0.22.0 | MIT | https://github.com/gtk-rs/gtk-rs-core | program | cairo-rs-0.22.9-LICENSE |
| calloop | 0.13.0 | MIT | https://github.com/Smithay/calloop | program | calloop-0.13.0-LICENSE.txt |
| calloop | 0.14.4 | MIT | https://github.com/Smithay/calloop | program | calloop-0.13.0-LICENSE.txt |
| calloop-wayland-source | 0.3.0 | MIT | https://github.com/smithay/calloop-wayland-source | program | calloop-wayland-source-0.3.0-LICENSE.txt |
| calloop-wayland-source | 0.4.1 | MIT | https://github.com/smithay/calloop-wayland-source | program | calloop-wayland-source-0.3.0-LICENSE.txt |
| castaway | 0.2.4 | MIT | https://github.com/sagebind/castaway | program | castaway-0.2.4-LICENSE |
| cfg-if | 1.0.4 | MIT OR Apache-2.0 | https://github.com/rust-lang/cfg-if | libgstmxl | bitflags-2.10.0-LICENSE-APACHE cfg-if-1.0.4-LICENSE-MIT |
| cfg-if | 1.0.4 | MIT OR Apache-2.0 | https://github.com/rust-lang/cfg-if | program | ahash-0.8.12-LICENSE-APACHE cfg-if-1.0.4-LICENSE-MIT |
| cfg-if | 1.0.4 | MIT OR Apache-2.0 | https://github.com/rust-lang/cfg-if | web UI | ahash-0.8.12-LICENSE-APACHE cfg-if-1.0.4-LICENSE-MIT |
| chacha20 | 0.10.0 | MIT OR Apache-2.0 | https://github.com/RustCrypto/stream-ciphers | program | block-buffer-0.10.4-LICENSE-APACHE chacha20-0.10.0-LICENSE-MIT |
| chrono | 0.4.45 | MIT OR Apache-2.0 | https://github.com/chronotope/chrono | program | chrono-0.4.45-LICENSE.txt |
| cipher | 0.5.2 | MIT OR Apache-2.0 | https://github.com/RustCrypto/traits | program | block-buffer-0.10.4-LICENSE-APACHE cipher-0.5.2-LICENSE-MIT |
| clap | 4.6.1 | MIT OR Apache-2.0 | https://github.com/clap-rs/clap | program | anstream-1.0.0-LICENSE-APACHE anstream-1.0.0-LICENSE-MIT |
| clap_builder | 4.6.0 | MIT OR Apache-2.0 | https://github.com/clap-rs/clap | program | anstream-1.0.0-LICENSE-APACHE anstream-1.0.0-LICENSE-MIT |
| clap_derive | 4.6.1 | MIT OR Apache-2.0 | https://github.com/clap-rs/clap | program | anstream-1.0.0-LICENSE-APACHE anstream-1.0.0-LICENSE-MIT |
| clap_lex | 1.1.0 | MIT OR Apache-2.0 | https://github.com/clap-rs/clap | program | anstream-1.0.0-LICENSE-APACHE anstream-1.0.0-LICENSE-MIT |
| codespan-reporting | 0.13.1 | Apache-2.0 | https://github.com/brendanzab/codespan | program | atomic_refcell-0.1.14-LICENSE.APACHE |
| color | 0.3.3 | Apache-2.0 OR MIT | https://github.com/linebender/color | program | color-0.3.3-LICENSE-APACHE color-0.3.3-LICENSE-MIT |
| color | 0.3.3 | Apache-2.0 OR MIT | https://github.com/linebender/color | web UI | color-0.3.3-LICENSE-APACHE color-0.3.3-LICENSE-MIT |
| colorchoice | 1.0.5 | MIT OR Apache-2.0 | https://github.com/rust-cli/anstyle.git | program | anstream-1.0.0-LICENSE-APACHE anstream-1.0.0-LICENSE-MIT |
| compact_str | 0.9.0 | MIT | https://github.com/ParkMyCar/compact_str | program | compact_str-0.9.0-LICENSE |
| concurrent-queue | 2.5.0 | Apache-2.0 OR MIT | https://github.com/smol-rs/concurrent-queue | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| console_error_panic_hook | 0.1.7 | Apache-2.0/MIT | https://github.com/rustwasm/console_error_panic_hook | web UI | console_error_panic_hook-0.1.7-LICENSE-APACHE console_error_panic_hook-0.1.7-LICENSE-MIT |
| const-oid | 0.10.2 | Apache-2.0 OR MIT | https://github.com/RustCrypto/formats | program | block-buffer-0.10.4-LICENSE-APACHE const-oid-0.10.2-LICENSE-MIT |
| convert_case | 0.10.0 | MIT | https://github.com/rutrum/convert-case | program | convert_case-0.10.0-LICENSE |
| cookie | 0.18.1 | MIT OR Apache-2.0 | https://github.com/SergioBenitez/cookie-rs | program | cookie-0.18.1-LICENSE-APACHE cookie-0.18.1-LICENSE-MIT |
| cpufeatures | 0.2.17 | MIT OR Apache-2.0 | https://github.com/RustCrypto/utils | program | block-buffer-0.10.4-LICENSE-APACHE cpufeatures-0.2.17-LICENSE-MIT |
| cpufeatures | 0.3.0 | MIT OR Apache-2.0 | https://github.com/RustCrypto/utils | program | block-buffer-0.10.4-LICENSE-APACHE cpufeatures-0.2.17-LICENSE-MIT |
| crc32fast | 1.5.0 | MIT OR Apache-2.0 | https://github.com/srijs/rust-crc32fast | program | anstream-1.0.0-LICENSE-APACHE crc32fast-1.5.0-LICENSE-MIT |
| crc32fast | 1.5.0 | MIT OR Apache-2.0 | https://github.com/srijs/rust-crc32fast | web UI | anstream-1.0.0-LICENSE-APACHE crc32fast-1.5.0-LICENSE-MIT |
| crc | 3.4.0 | MIT OR Apache-2.0 | https://github.com/mrhooray/crc-rs.git | program | crc-3.4.0-LICENSE-APACHE crc-3.4.0-LICENSE-MIT |
| crc-catalog | 2.5.0 | MIT OR Apache-2.0 | https://github.com/akhilles/crc-catalog.git | program | no text in the crate |
| crossbeam-channel | 0.5.15 | MIT OR Apache-2.0 | https://github.com/crossbeam-rs/crossbeam | program | ahash-0.8.12-LICENSE-APACHE crossbeam-channel-0.5.15-LICENSE-MIT crossbeam-channel-0.5.15-LICENSE-THIRD-PARTY |
| crossbeam-deque | 0.8.6 | MIT OR Apache-2.0 | https://github.com/crossbeam-rs/crossbeam | program | ahash-0.8.12-LICENSE-APACHE crossbeam-channel-0.5.15-LICENSE-MIT |
| crossbeam-epoch | 0.9.18 | MIT OR Apache-2.0 | https://github.com/crossbeam-rs/crossbeam | program | ahash-0.8.12-LICENSE-APACHE crossbeam-channel-0.5.15-LICENSE-MIT |
| crossbeam-queue | 0.3.12 | MIT OR Apache-2.0 | https://github.com/crossbeam-rs/crossbeam | program | ahash-0.8.12-LICENSE-APACHE crossbeam-channel-0.5.15-LICENSE-MIT |
| crossbeam-utils | 0.8.21 | MIT OR Apache-2.0 | https://github.com/crossbeam-rs/crossbeam | program | ahash-0.8.12-LICENSE-APACHE crossbeam-channel-0.5.15-LICENSE-MIT |
| crossterm | 0.29.0 | MIT | https://github.com/crossterm-rs/crossterm | program | crossterm-0.29.0-LICENSE |
| crypto-common | 0.1.7 | MIT OR Apache-2.0 | https://github.com/RustCrypto/traits | program | block-buffer-0.10.4-LICENSE-APACHE crypto-common-0.1.7-LICENSE-MIT |
| crypto-common | 0.2.2 | MIT OR Apache-2.0 | https://github.com/RustCrypto/traits | program | block-buffer-0.10.4-LICENSE-APACHE crypto-common-0.2.2-LICENSE-MIT |
| ctrlc | 3.5.2 | MIT/Apache-2.0 | https://github.com/Detegr/rust-ctrlc.git | program | ctrlc-3.5.2-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| cursor-icon | 1.2.0 | MIT OR Apache-2.0 OR Zlib | https://github.com/rust-windowing/cursor-icon | program | cursor-icon-1.2.0-LICENSE-APACHE cursor-icon-1.2.0-LICENSE-MIT cursor-icon-1.2.0-LICENSE-ZLIB |
| darling | 0.20.11 | MIT | https://github.com/TedDriggs/darling | program | darling_core-0.20.11-LICENSE |
| darling_core | 0.20.11 | MIT | https://github.com/TedDriggs/darling | program | darling_core-0.20.11-LICENSE |
| darling_macro | 0.20.11 | MIT | https://github.com/TedDriggs/darling | program | darling_core-0.20.11-LICENSE |
| dasp_frame | 0.11.0 | MIT OR Apache-2.0 | https://github.com/rustaudio/dasp.git | program | no text in the crate |
| dasp_sample | 0.11.0 | MIT OR Apache-2.0 | https://github.com/rustaudio/sample.git | program | no text in the crate |
| data-encoding | 2.11.0 | MIT | https://github.com/ia0/data-encoding | program | data-encoding-2.11.0-LICENSE |
| deranged | 0.5.8 | MIT OR Apache-2.0 | https://github.com/jhpratt/deranged | program | deranged-0.5.8-LICENSE-Apache deranged-0.5.8-LICENSE-MIT |
| derive_more | 2.1.1 | MIT | https://github.com/JelteF/derive_more | program | derive_more-impl-2.1.1-LICENSE |
| derive_more-impl | 2.1.1 | MIT | https://github.com/JelteF/derive_more | program | derive_more-impl-2.1.1-LICENSE |
| digest | 0.10.7 | MIT OR Apache-2.0 | https://github.com/RustCrypto/traits | program | block-buffer-0.10.4-LICENSE-APACHE digest-0.10.7-LICENSE-MIT |
| digest | 0.11.3 | MIT OR Apache-2.0 | https://github.com/RustCrypto/traits | program | block-buffer-0.10.4-LICENSE-APACHE digest-0.11.3-LICENSE-MIT |
| directories | 6.0.0 | MIT OR Apache-2.0 | https://github.com/soc/directories-rs | program | directories-6.0.0-LICENSE-APACHE directories-6.0.0-LICENSE-MIT |
| dirs-sys | 0.5.0 | MIT OR Apache-2.0 | https://github.com/dirs-dev/dirs-sys-rs | program | directories-6.0.0-LICENSE-APACHE dirs-sys-0.5.0-LICENSE-MIT |
| displaydoc | 0.2.5 | MIT OR Apache-2.0 | https://github.com/yaahc/displaydoc | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| displaydoc | 0.2.5 | MIT OR Apache-2.0 | https://github.com/yaahc/displaydoc | web UI | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| dlib | 0.5.3 | MIT | https://github.com/elinorbgr/dlib | program | dlib-0.5.3-LICENSE.txt |
| document-features | 0.2.12 | MIT OR Apache-2.0 | https://github.com/slint-ui/document-features | program | document-features-0.2.12-LICENSE-APACHE document-features-0.2.12-LICENSE-MIT |
| document-features | 0.2.12 | MIT OR Apache-2.0 | https://github.com/slint-ui/document-features | web UI | document-features-0.2.12-LICENSE-APACHE document-features-0.2.12-LICENSE-MIT |
| dotenvy | 0.15.7 | MIT | https://github.com/allan2/dotenvy | program | dotenvy-0.15.7-LICENSE |
| downcast-rs | 1.2.1 | MIT/Apache-2.0 | https://github.com/marcianx/downcast-rs | program | bit-set-0.9.1-LICENSE-APACHE downcast-rs-1.2.1-LICENSE-MIT |
| dpi | 0.1.2 | Apache-2.0 AND MIT | https://github.com/rust-windowing/winit | program | dpi-0.1.2-LICENSE dpi-0.1.2-LICENSE-LIBM-MIT |
| easyfft | 0.4.2 | MIT OR Apache-2.0 | https://github.com/WalterSmuts/easyfft | program | anstream-1.0.0-LICENSE-APACHE easyfft-0.4.2-LICENSE-MIT |
| ebur128 | 0.1.10 | MIT | https://github.com/sdroege/ebur128 | program | ebur128-0.1.10-LICENSE |
| ecolor | 0.34.3 | MIT OR Apache-2.0 | https://github.com/emilk/egui | program | no text in the crate |
| ecolor | 0.34.3 | MIT OR Apache-2.0 | https://github.com/emilk/egui | web UI | no text in the crate |
| efp | 0.4.0 | MIT | https://github.com/Eyevinn/efp | program | efp-sys-0.4.0-LICENSE |
| efp-sys | 0.4.0 | MIT | https://github.com/Eyevinn/efp | program | efp-sys-0.4.0-LICENSE |
| eframe | 0.34.3 | MIT OR Apache-2.0 | https://github.com/emilk/egui/tree/main/crates/eframe | program | no text in the crate |
| eframe | 0.34.3 | MIT OR Apache-2.0 | https://github.com/emilk/egui/tree/main/crates/eframe | web UI | no text in the crate |
| egui | 0.34.3 | MIT OR Apache-2.0 | https://github.com/emilk/egui | program | no text in the crate |
| egui | 0.34.3 | MIT OR Apache-2.0 | https://github.com/emilk/egui | web UI | no text in the crate |
| egui_extras | 0.34.3 | MIT OR Apache-2.0 | https://github.com/emilk/egui | program | no text in the crate |
| egui_extras | 0.34.3 | MIT OR Apache-2.0 | https://github.com/emilk/egui | web UI | no text in the crate |
| egui_glow | 0.34.3 | MIT OR Apache-2.0 | https://github.com/emilk/egui/tree/main/crates/egui_glow | program | no text in the crate |
| egui_glow | 0.34.3 | MIT OR Apache-2.0 | https://github.com/emilk/egui/tree/main/crates/egui_glow | web UI | no text in the crate |
| egui-phosphor | 0.12.0 | MIT OR Apache-2.0 | https://github.com/amPerl/egui-phosphor | program | atomic_refcell-0.1.14-LICENSE.APACHE egui-phosphor-0.12.0-LICENSE-MIT |
| egui-phosphor | 0.12.0 | MIT OR Apache-2.0 | https://github.com/amPerl/egui-phosphor | web UI | atomic_refcell-0.1.14-LICENSE.APACHE egui-phosphor-0.12.0-LICENSE-MIT |
| egui_plot | 0.35.0 | MIT OR Apache-2.0 | https://github.com/emilk/egui_plot | program | no text in the crate |
| egui_plot | 0.35.0 | MIT OR Apache-2.0 | https://github.com/emilk/egui_plot | web UI | no text in the crate |
| egui-wgpu | 0.34.3 | MIT OR Apache-2.0 | https://github.com/emilk/egui/tree/main/crates/egui-wgpu | program | no text in the crate |
| egui-winit | 0.34.3 | MIT OR Apache-2.0 | https://github.com/emilk/egui/tree/main/crates/egui-winit | program | no text in the crate |
| either | 1.15.0 | MIT OR Apache-2.0 | https://github.com/rayon-rs/either | libgstmxl | bitflags-2.10.0-LICENSE-APACHE either-1.15.0-LICENSE-MIT |
| either | 1.15.0 | MIT OR Apache-2.0 | https://github.com/rayon-rs/either | program | ahash-0.8.12-LICENSE-APACHE either-1.15.0-LICENSE-MIT |
| emath | 0.34.3 | MIT OR Apache-2.0 | https://github.com/emilk/egui/tree/main/crates/emath | program | no text in the crate |
| emath | 0.34.3 | MIT OR Apache-2.0 | https://github.com/emilk/egui/tree/main/crates/emath | web UI | no text in the crate |
| encoding_rs | 0.8.35 | (Apache-2.0 OR MIT) AND BSD-3-Clause | https://github.com/hsivonen/encoding_rs | program | as-raw-xcb-connection-1.0.1-LICENSE-APACHE encoding_rs-0.8.35-LICENSE-MIT encoding_rs-0.8.35-LICENSE-WHATWG |
| endi | 1.1.1 | MIT | https://github.com/zeenix/endi | program | adler2-2.0.1-LICENSE-MIT |
| enumflags2 | 0.7.12 | MIT OR Apache-2.0 | https://github.com/meithecatte/enumflags2 | program | enumflags2-0.7.12-LICENSE-APACHE enumflags2-0.7.12-LICENSE-MIT |
| enumflags2_derive | 0.7.12 | MIT OR Apache-2.0 | https://github.com/meithecatte/enumflags2 | program | enumflags2_derive-0.7.12-LICENSE-APACHE enumflags2_derive-0.7.12-LICENSE-MIT |
| enum-map | 2.7.3 | MIT OR Apache-2.0 | https://codeberg.org/xfix/enum-map | program | no text in the crate |
| enum-map | 2.7.3 | MIT OR Apache-2.0 | https://codeberg.org/xfix/enum-map | web UI | no text in the crate |
| enum-map-derive | 0.17.0 | MIT OR Apache-2.0 | https://codeberg.org/xfix/enum-map | program | no text in the crate |
| enum-map-derive | 0.17.0 | MIT OR Apache-2.0 | https://codeberg.org/xfix/enum-map | web UI | no text in the crate |
| enumn | 0.1.14 | MIT OR Apache-2.0 | https://github.com/dtolnay/enumn | program | anyhow-1.0.102-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| enumn | 0.1.14 | MIT OR Apache-2.0 | https://github.com/dtolnay/enumn | web UI | anyhow-1.0.102-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| epaint | 0.34.3 | MIT OR Apache-2.0 | https://github.com/emilk/egui/tree/main/crates/epaint | program | no text in the crate |
| epaint | 0.34.3 | MIT OR Apache-2.0 | https://github.com/emilk/egui/tree/main/crates/epaint | web UI | no text in the crate |
| epaint_default_fonts | 0.34.3 | (MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0 | https://github.com/emilk/egui/tree/main/crates/epaint_default_fonts | program | no text in the crate |
| epaint_default_fonts | 0.34.3 | (MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0 | https://github.com/emilk/egui/tree/main/crates/epaint_default_fonts | web UI | no text in the crate |
| equivalent | 1.0.2 | Apache-2.0 OR MIT | https://github.com/indexmap-rs/equivalent | libgstmxl | bitflags-2.10.0-LICENSE-APACHE equivalent-1.0.2-LICENSE-MIT |
| equivalent | 1.0.2 | Apache-2.0 OR MIT | https://github.com/indexmap-rs/equivalent | program | ahash-0.8.12-LICENSE-APACHE equivalent-1.0.2-LICENSE-MIT |
| errno | 0.3.14 | MIT OR Apache-2.0 | https://github.com/lambda-fairy/rust-errno | program | ahash-0.8.12-LICENSE-APACHE errno-0.3.14-LICENSE-MIT |
| event-listener | 5.4.1 | Apache-2.0 OR MIT | https://github.com/smol-rs/event-listener | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| event-listener-strategy | 0.5.4 | Apache-2.0 OR MIT | https://github.com/smol-rs/event-listener-strategy | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| fastrand | 2.4.1 | Apache-2.0 OR MIT | https://github.com/smol-rs/fastrand | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| fdeflate | 0.3.7 | MIT OR Apache-2.0 | https://github.com/image-rs/fdeflate | program | arboard-3.6.1-LICENSE-APACHE.txt fdeflate-0.3.7-LICENSE-MIT |
| fdeflate | 0.3.7 | MIT OR Apache-2.0 | https://github.com/image-rs/fdeflate | web UI | arboard-3.6.1-LICENSE-APACHE.txt fdeflate-0.3.7-LICENSE-MIT |
| fearless_simd | 0.3.0 | Apache-2.0 OR MIT | https://github.com/linebender/fearless_simd | program | color-0.3.3-LICENSE-APACHE fearless_simd-0.3.0-LICENSE-MIT |
| fearless_simd | 0.3.0 | Apache-2.0 OR MIT | https://github.com/linebender/fearless_simd | web UI | color-0.3.3-LICENSE-APACHE fearless_simd-0.3.0-LICENSE-MIT |
| figment | 0.10.19 | MIT OR Apache-2.0 | https://github.com/SergioBenitez/Figment | program | anyhow-1.0.102-LICENSE-APACHE figment-0.10.19-LICENSE-MIT |
| flate2 | 1.1.9 | MIT OR Apache-2.0 | https://github.com/rust-lang/flate2-rs | program | ahash-0.8.12-LICENSE-APACHE flate2-1.1.9-LICENSE-MIT |
| flate2 | 1.1.9 | MIT OR Apache-2.0 | https://github.com/rust-lang/flate2-rs | web UI | ahash-0.8.12-LICENSE-APACHE flate2-1.1.9-LICENSE-MIT |
| flume | 0.12.0 | Apache-2.0/MIT | https://github.com/zesterer/flume | program | flume-0.12.0-LICENSE-APACHE async-recursion-1.1.1-LICENSE-MIT |
| fmt | 11.0.2#1 | MIT | https://github.com/microsoft/vcpkg/tree/master/ports/fmt | libmxl | fmt-copyright |
| fnv | 1.0.7 | Apache-2.0 / MIT | https://github.com/servo/rust-fnv | program | ahash-0.8.12-LICENSE-APACHE fnv-1.0.7-LICENSE-MIT |
| foldhash | 0.1.5 | Zlib | https://github.com/orlp/foldhash | program | foldhash-0.1.5-LICENSE |
| foldhash | 0.2.0 | Zlib | https://github.com/orlp/foldhash | program | foldhash-0.1.5-LICENSE |
| foldhash | 0.2.0 | Zlib | https://github.com/orlp/foldhash | web UI | foldhash-0.1.5-LICENSE |
| font-types | 0.11.3 | MIT OR Apache-2.0 | https://github.com/googlefonts/fontations | program | font-types-0.11.3-LICENSE-APACHE font-types-0.11.3-LICENSE-MIT |
| font-types | 0.11.3 | MIT OR Apache-2.0 | https://github.com/googlefonts/fontations | web UI | font-types-0.11.3-LICENSE-APACHE font-types-0.11.3-LICENSE-MIT |
| form_urlencoded | 1.2.2 | MIT OR Apache-2.0 | https://github.com/servo/rust-url | program | ahash-0.8.12-LICENSE-APACHE form_urlencoded-1.2.2-LICENSE-MIT |
| form_urlencoded | 1.2.2 | MIT OR Apache-2.0 | https://github.com/servo/rust-url | web UI | ahash-0.8.12-LICENSE-APACHE form_urlencoded-1.2.2-LICENSE-MIT |
| fs-err | 3.3.0 | MIT OR Apache-2.0 | https://github.com/andrewhickman/fs-err | program | fs-err-3.3.0-LICENSE-APACHE allocator-api2-0.2.21-LICENSE-MIT |
| futures | 0.3.32 | MIT OR Apache-2.0 | https://github.com/rust-lang/futures-rs | program | futures-channel-0.3.32-LICENSE-APACHE futures-channel-0.3.32-LICENSE-MIT |
| futures-channel | 0.3.31 | MIT OR Apache-2.0 | https://github.com/rust-lang/futures-rs | libgstmxl | futures-channel-0.3.31-LICENSE-APACHE futures-channel-0.3.31-LICENSE-MIT |
| futures-channel | 0.3.32 | MIT OR Apache-2.0 | https://github.com/rust-lang/futures-rs | program | futures-channel-0.3.32-LICENSE-APACHE futures-channel-0.3.32-LICENSE-MIT |
| futures-channel | 0.3.32 | MIT OR Apache-2.0 | https://github.com/rust-lang/futures-rs | web UI | futures-channel-0.3.32-LICENSE-APACHE futures-channel-0.3.32-LICENSE-MIT |
| futures-core | 0.3.31 | MIT OR Apache-2.0 | https://github.com/rust-lang/futures-rs | libgstmxl | futures-channel-0.3.31-LICENSE-APACHE futures-channel-0.3.31-LICENSE-MIT |
| futures-core | 0.3.32 | MIT OR Apache-2.0 | https://github.com/rust-lang/futures-rs | program | futures-channel-0.3.32-LICENSE-APACHE futures-channel-0.3.32-LICENSE-MIT |
| futures-core | 0.3.32 | MIT OR Apache-2.0 | https://github.com/rust-lang/futures-rs | web UI | futures-channel-0.3.32-LICENSE-APACHE futures-channel-0.3.32-LICENSE-MIT |
| futures-executor | 0.3.31 | MIT OR Apache-2.0 | https://github.com/rust-lang/futures-rs | libgstmxl | futures-channel-0.3.31-LICENSE-APACHE futures-channel-0.3.31-LICENSE-MIT |
| futures-executor | 0.3.32 | MIT OR Apache-2.0 | https://github.com/rust-lang/futures-rs | program | futures-channel-0.3.32-LICENSE-APACHE futures-channel-0.3.32-LICENSE-MIT |
| futures-intrusive | 0.5.0 | MIT OR Apache-2.0 | https://github.com/Matthias247/futures-intrusive | program | futures-intrusive-0.5.0-LICENSE-APACHE futures-intrusive-0.5.0-LICENSE-MIT |
| futures-io | 0.3.32 | MIT OR Apache-2.0 | https://github.com/rust-lang/futures-rs | program | futures-channel-0.3.32-LICENSE-APACHE futures-channel-0.3.32-LICENSE-MIT |
| futures-lite | 2.6.1 | Apache-2.0 OR MIT | https://github.com/smol-rs/futures-lite | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT atomic-waker-1.1.2-LICENSE-THIRD-PARTY |
| futures-macro | 0.3.31 | MIT OR Apache-2.0 | https://github.com/rust-lang/futures-rs | libgstmxl | futures-channel-0.3.31-LICENSE-APACHE futures-channel-0.3.31-LICENSE-MIT |
| futures-macro | 0.3.32 | MIT OR Apache-2.0 | https://github.com/rust-lang/futures-rs | program | futures-channel-0.3.32-LICENSE-APACHE futures-channel-0.3.32-LICENSE-MIT |
| futures-sink | 0.3.32 | MIT OR Apache-2.0 | https://github.com/rust-lang/futures-rs | program | futures-channel-0.3.32-LICENSE-APACHE futures-channel-0.3.32-LICENSE-MIT |
| futures-sink | 0.3.32 | MIT OR Apache-2.0 | https://github.com/rust-lang/futures-rs | web UI | futures-channel-0.3.32-LICENSE-APACHE futures-channel-0.3.32-LICENSE-MIT |
| futures-task | 0.3.31 | MIT OR Apache-2.0 | https://github.com/rust-lang/futures-rs | libgstmxl | futures-channel-0.3.31-LICENSE-APACHE futures-channel-0.3.31-LICENSE-MIT |
| futures-task | 0.3.32 | MIT OR Apache-2.0 | https://github.com/rust-lang/futures-rs | program | futures-channel-0.3.32-LICENSE-APACHE futures-channel-0.3.32-LICENSE-MIT |
| futures-task | 0.3.32 | MIT OR Apache-2.0 | https://github.com/rust-lang/futures-rs | web UI | futures-channel-0.3.32-LICENSE-APACHE futures-channel-0.3.32-LICENSE-MIT |
| futures-util | 0.3.31 | MIT OR Apache-2.0 | https://github.com/rust-lang/futures-rs | libgstmxl | futures-channel-0.3.31-LICENSE-APACHE futures-channel-0.3.31-LICENSE-MIT |
| futures-util | 0.3.32 | MIT OR Apache-2.0 | https://github.com/rust-lang/futures-rs | program | futures-channel-0.3.32-LICENSE-APACHE futures-channel-0.3.32-LICENSE-MIT |
| futures-util | 0.3.32 | MIT OR Apache-2.0 | https://github.com/rust-lang/futures-rs | web UI | futures-channel-0.3.32-LICENSE-APACHE futures-channel-0.3.32-LICENSE-MIT |
| garde | 0.23.0 | MIT OR Apache-2.0 | https://github.com/jprochazk/garde | program | no text in the crate |
| garde_derive | 0.23.0 | MIT OR Apache-2.0 | https://github.com/jprochazk/garde | program | no text in the crate |
| generic-array | 0.14.7 | MIT | https://github.com/fizyk20/generic-array.git | program | generic-array-0.14.7-LICENSE |
| generic_singleton | 0.5.3 | MIT OR Apache-2.0 | https://github.com/WalterSmuts/generic_singleton | program | anstream-1.0.0-LICENSE-APACHE easyfft-0.4.2-LICENSE-MIT |
| gethostname | 1.1.0 | Apache-2.0 | https://codeberg.org/swsnr/gethostname.rs.git | program | ahash-0.8.12-LICENSE-APACHE |
| getrandom | 0.2.17 | MIT OR Apache-2.0 | https://github.com/rust-random/getrandom | program | getrandom-0.2.17-LICENSE-APACHE getrandom-0.2.17-LICENSE-MIT |
| getrandom | 0.3.4 | MIT OR Apache-2.0 | https://github.com/rust-random/getrandom | libgstmxl | getrandom-0.3.4-LICENSE-APACHE getrandom-0.3.4-LICENSE-MIT |
| getrandom | 0.3.4 | MIT OR Apache-2.0 | https://github.com/rust-random/getrandom | program | getrandom-0.2.17-LICENSE-APACHE getrandom-0.3.4-LICENSE-MIT |
| getrandom | 0.4.2 | MIT OR Apache-2.0 | https://github.com/rust-random/getrandom | program | getrandom-0.2.17-LICENSE-APACHE getrandom-0.4.2-LICENSE-MIT |
| gio | 0.22.8 | MIT | https://github.com/gtk-rs/gtk-rs-core | program | cairo-rs-0.22.9-LICENSE |
| gio-sys | 0.21.5 | MIT | https://github.com/gtk-rs/gtk-rs-core | libgstmxl | gio-sys-0.21.5-LICENSE |
| gio-sys | 0.22.0 | MIT | https://github.com/gtk-rs/gtk-rs-core | program | cairo-rs-0.22.9-LICENSE |
| glib | 0.21.5 | MIT | https://github.com/gtk-rs/gtk-rs-core | libgstmxl | gio-sys-0.21.5-LICENSE |
| glib | 0.22.7 | MIT | https://github.com/gtk-rs/gtk-rs-core | program | cairo-rs-0.22.9-LICENSE |
| glib-macros | 0.21.5 | MIT | https://github.com/gtk-rs/gtk-rs-core | libgstmxl | gio-sys-0.21.5-LICENSE |
| glib-macros | 0.22.6 | MIT | https://github.com/gtk-rs/gtk-rs-core | program | cairo-rs-0.22.9-LICENSE |
| glib-sys | 0.21.5 | MIT | https://github.com/gtk-rs/gtk-rs-core | libgstmxl | gio-sys-0.21.5-LICENSE |
| glib-sys | 0.22.6 | MIT | https://github.com/gtk-rs/gtk-rs-core | program | cairo-rs-0.22.9-LICENSE |
| gloo-net | 0.7.0 | MIT OR Apache-2.0 | https://github.com/rustwasm/gloo | web UI | no text in the crate |
| gloo-timers | 0.4.0 | MIT OR Apache-2.0 | https://github.com/rustwasm/gloo/tree/master/crates/timers | web UI | no text in the crate |
| gloo-utils | 0.3.0 | MIT OR Apache-2.0 | https://github.com/rustwasm/gloo/tree/master/crates/utils | web UI | no text in the crate |
| glow | 0.17.0 | MIT OR Apache-2.0 OR Zlib | https://github.com/grovesNL/glow | program | glow-0.17.0-LICENSE-APACHE glow-0.17.0-LICENSE-MIT glow-0.17.0-LICENSE-ZLIB |
| glow | 0.17.0 | MIT OR Apache-2.0 OR Zlib | https://github.com/grovesNL/glow | web UI | glow-0.17.0-LICENSE-APACHE glow-0.17.0-LICENSE-MIT glow-0.17.0-LICENSE-ZLIB |
| glutin | 0.32.3 | Apache-2.0 | https://github.com/rust-windowing/glutin | program | glutin_egl_sys-0.7.1-LICENSE |
| glutin_egl_sys | 0.7.1 | Apache-2.0 | https://github.com/rust-windowing/glutin | program | glutin_egl_sys-0.7.1-LICENSE |
| glutin_glx_sys | 0.6.1 | Apache-2.0 | https://github.com/rust-windowing/glutin | program | glutin_egl_sys-0.7.1-LICENSE |
| glutin-winit | 0.5.0 | MIT | https://github.com/rust-windowing/glutin | program | glutin-winit-0.5.0-LICENSE |
| gobject-sys | 0.21.5 | MIT | https://github.com/gtk-rs/gtk-rs-core | libgstmxl | gio-sys-0.21.5-LICENSE |
| gobject-sys | 0.22.6 | MIT | https://github.com/gtk-rs/gtk-rs-core | program | cairo-rs-0.22.9-LICENSE |
| gpu-allocator | 0.28.0 | MIT OR Apache-2.0 | https://github.com/Traverse-Research/gpu-allocator | program | gpu-allocator-0.28.0-LICENSE-APACHE gpu-allocator-0.28.0-LICENSE-MIT |
| gpu-descriptor | 0.3.2 | MIT OR Apache-2.0 | https://github.com/zakarumych/gpu-descriptor | program | no text in the crate |
| gpu-descriptor-types | 0.2.0 | MIT OR Apache-2.0 | https://github.com/zakarumych/gpu-descriptor | program | no text in the crate |
| gst-plugin-audiofx | 0.15.2 | MPL-2.0 | https://gitlab.freedesktop.org/gstreamer/gst-plugins-rs | program | gst-plugin-audiofx-0.15.2-LICENSE-MPL-2.0 |
| gst-plugin-efp | 0.4.0 | MIT | https://github.com/Eyevinn/efp | program | efp-sys-0.4.0-LICENSE |
| gst-plugin-inter | 0.15.2 | MPL-2.0 | https://gitlab.freedesktop.org/gstreamer/gst-plugins-rs | program | gst-plugin-audiofx-0.15.2-LICENSE-MPL-2.0 |
| gst-plugin-rtp | 0.15.3 | MPL-2.0 | https://gitlab.freedesktop.org/gstreamer/gst-plugins-rs | program | gst-plugin-audiofx-0.15.2-LICENSE-MPL-2.0 |
| gst-plugins-lsp | 1.3.1 | LGPL-3.0-or-later | https://github.com/srperens/lsp-plugins-rs | program | gst-plugins-lsp-1.3.1-LICENSE |
| gst-plugin-webrtc | 0.15.2 | MPL-2.0 | https://gitlab.freedesktop.org/gstreamer/gst-plugins-rs | program | gst-plugin-audiofx-0.15.2-LICENSE-MPL-2.0 |
| gst-plugin-webrtchttp | 0.15.0 | MPL-2.0 | https://gitlab.freedesktop.org/gstreamer/gst-plugins-rs | program | no text in the crate |
| gst-plugin-webrtc-signalling | 0.15.2 | MPL-2.0 | https://gitlab.freedesktop.org/gstreamer/gst-plugins-rs | program | no text in the crate |
| gst-plugin-webrtc-signalling-protocol | 0.15.0 | MPL-2.0 | https://gitlab.freedesktop.org/gstreamer/gst-plugins-rs | program | no text in the crate |
| gstreamer | 0.24.4 | MIT OR Apache-2.0 | https://gitlab.freedesktop.org/gstreamer/gstreamer-rs | libgstmxl | bitflags-2.10.0-LICENSE-APACHE gstreamer-audio-sys-0.24.5-LICENSE |
| gstreamer | 0.25.3 | MIT OR Apache-2.0 | https://gitlab.freedesktop.org/gstreamer/gstreamer-rs | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| gstreamer-app | 0.25.2 | MIT OR Apache-2.0 | https://gitlab.freedesktop.org/gstreamer/gstreamer-rs | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| gstreamer-app-sys | 0.25.0 | MIT | https://gitlab.freedesktop.org/gstreamer/gstreamer-rs | program | adler2-2.0.1-LICENSE-MIT |
| gstreamer-audio | 0.24.5 | MIT OR Apache-2.0 | https://gitlab.freedesktop.org/gstreamer/gstreamer-rs | libgstmxl | bitflags-2.10.0-LICENSE-APACHE gstreamer-audio-sys-0.24.5-LICENSE |
| gstreamer-audio | 0.25.2 | MIT OR Apache-2.0 | https://gitlab.freedesktop.org/gstreamer/gstreamer-rs | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| gstreamer-audio-sys | 0.24.5 | MIT | https://gitlab.freedesktop.org/gstreamer/gstreamer-rs | libgstmxl | gstreamer-audio-sys-0.24.5-LICENSE |
| gstreamer-audio-sys | 0.25.2 | MIT | https://gitlab.freedesktop.org/gstreamer/gstreamer-rs | program | adler2-2.0.1-LICENSE-MIT |
| gstreamer-base | 0.24.5 | MIT OR Apache-2.0 | https://gitlab.freedesktop.org/gstreamer/gstreamer-rs | libgstmxl | bitflags-2.10.0-LICENSE-APACHE gstreamer-audio-sys-0.24.5-LICENSE |
| gstreamer-base | 0.25.2 | MIT OR Apache-2.0 | https://gitlab.freedesktop.org/gstreamer/gstreamer-rs | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| gstreamer-base-sys | 0.24.5 | MIT | https://gitlab.freedesktop.org/gstreamer/gstreamer-rs | libgstmxl | gstreamer-audio-sys-0.24.5-LICENSE |
| gstreamer-base-sys | 0.25.0 | MIT | https://gitlab.freedesktop.org/gstreamer/gstreamer-rs | program | adler2-2.0.1-LICENSE-MIT |
| gstreamer-controller | 0.25.2 | MIT OR Apache-2.0 | https://gitlab.freedesktop.org/gstreamer/gstreamer-rs | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| gstreamer-controller-sys | 0.25.0 | MIT | https://gitlab.freedesktop.org/gstreamer/gstreamer-rs | program | adler2-2.0.1-LICENSE-MIT |
| gstreamer-gl | 0.25.2 | MIT OR Apache-2.0 | https://gitlab.freedesktop.org/gstreamer/gstreamer-rs | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| gstreamer-gl-sys | 0.25.0 | MIT | https://gitlab.freedesktop.org/gstreamer/gstreamer-rs | program | adler2-2.0.1-LICENSE-MIT |
| gstreamer-net | 0.25.0 | MIT OR Apache-2.0 | https://gitlab.freedesktop.org/gstreamer/gstreamer-rs | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| gstreamer-net-sys | 0.25.0 | MIT | https://gitlab.freedesktop.org/gstreamer/gstreamer-rs | program | adler2-2.0.1-LICENSE-MIT |
| gstreamer-pbutils | 0.25.2 | MIT OR Apache-2.0 | https://gitlab.freedesktop.org/gstreamer/gstreamer-rs | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| gstreamer-pbutils-sys | 0.25.2 | MIT | https://gitlab.freedesktop.org/gstreamer/gstreamer-rs | program | adler2-2.0.1-LICENSE-MIT |
| gstreamer-rtp | 0.25.0 | MIT OR Apache-2.0 | https://gitlab.freedesktop.org/gstreamer/gstreamer-rs | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| gstreamer-rtp-sys | 0.25.0 | MIT | https://gitlab.freedesktop.org/gstreamer/gstreamer-rs | program | adler2-2.0.1-LICENSE-MIT |
| gstreamer-sdp | 0.25.2 | MIT OR Apache-2.0 | https://gitlab.freedesktop.org/gstreamer/gstreamer-rs | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| gstreamer-sdp-sys | 0.25.0 | MIT | https://gitlab.freedesktop.org/gstreamer/gstreamer-rs | program | adler2-2.0.1-LICENSE-MIT |
| gstreamer-sys | 0.24.4 | MIT | https://gitlab.freedesktop.org/gstreamer/gstreamer-rs | libgstmxl | gstreamer-audio-sys-0.24.5-LICENSE |
| gstreamer-sys | 0.25.2 | MIT | https://gitlab.freedesktop.org/gstreamer/gstreamer-rs | program | adler2-2.0.1-LICENSE-MIT |
| gstreamer-utils | 0.25.0 | MIT/Apache-2.0 | https://gitlab.freedesktop.org/gstreamer/gstreamer-rs | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| gstreamer-video | 0.25.3 | MIT OR Apache-2.0 | https://gitlab.freedesktop.org/gstreamer/gstreamer-rs | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| gstreamer-video-sys | 0.25.2 | MIT | https://gitlab.freedesktop.org/gstreamer/gstreamer-rs | program | adler2-2.0.1-LICENSE-MIT |
| gstreamer-webrtc | 0.25.2 | MIT OR Apache-2.0 | https://gitlab.freedesktop.org/gstreamer/gstreamer-rs | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| gstreamer-webrtc-sys | 0.25.0 | MIT | https://gitlab.freedesktop.org/gstreamer/gstreamer-rs | program | adler2-2.0.1-LICENSE-MIT |
| h2 | 0.4.14 | MIT | https://github.com/hyperium/h2 | program | h2-0.4.14-LICENSE |
| half | 2.7.1 | MIT OR Apache-2.0 | https://github.com/VoidStarKat/half-rs | program | color-0.3.3-LICENSE-APACHE color-0.3.3-LICENSE-MIT |
| hashbrown | 0.15.5 | MIT OR Apache-2.0 | https://github.com/rust-lang/hashbrown | program | ahash-0.8.12-LICENSE-APACHE hashbrown-0.15.5-LICENSE-MIT |
| hashbrown | 0.16.1 | MIT OR Apache-2.0 | https://github.com/rust-lang/hashbrown | libgstmxl | bitflags-2.10.0-LICENSE-APACHE hashbrown-0.16.1-LICENSE-MIT |
| hashbrown | 0.16.1 | MIT OR Apache-2.0 | https://github.com/rust-lang/hashbrown | program | ahash-0.8.12-LICENSE-APACHE hashbrown-0.15.5-LICENSE-MIT |
| hashbrown | 0.16.1 | MIT OR Apache-2.0 | https://github.com/rust-lang/hashbrown | web UI | ahash-0.8.12-LICENSE-APACHE hashbrown-0.15.5-LICENSE-MIT |
| hashbrown | 0.17.1 | MIT OR Apache-2.0 | https://github.com/rust-lang/hashbrown | program | ahash-0.8.12-LICENSE-APACHE hashbrown-0.15.5-LICENSE-MIT |
| hashlink | 0.10.0 | MIT OR Apache-2.0 | https://github.com/kyren/hashlink | program | hashlink-0.10.0-LICENSE-APACHE hashlink-0.10.0-LICENSE-MIT |
| headers | 0.4.1 | MIT | https://github.com/hyperium/headers | program | headers-0.4.1-LICENSE |
| headers-core | 0.3.0 | MIT | https://github.com/hyperium/headers | program | headers-core-0.3.0-LICENSE |
| heck | 0.5.0 | MIT OR Apache-2.0 | https://github.com/withoutboats/heck | libgstmxl | bitflags-2.10.0-LICENSE-APACHE heck-0.5.0-LICENSE-MIT |
| heck | 0.5.0 | MIT OR Apache-2.0 | https://github.com/withoutboats/heck | program | ahash-0.8.12-LICENSE-APACHE heck-0.5.0-LICENSE-MIT |
| hex | 0.4.3 | MIT OR Apache-2.0 | https://github.com/KokaKiwi/rust-hex | program | anstream-1.0.0-LICENSE-APACHE hex-0.4.3-LICENSE-MIT |
| hexf-parse | 0.2.1 | CC0-1.0 | https://github.com/lifthrasiir/hexf | program | no text in the crate |
| hkdf | 0.12.4 | MIT OR Apache-2.0 | https://github.com/RustCrypto/KDFs/ | program | hkdf-0.12.4-LICENSE-APACHE hkdf-0.12.4-LICENSE-MIT |
| hmac | 0.12.1 | MIT OR Apache-2.0 | https://github.com/RustCrypto/MACs | program | block-buffer-0.10.4-LICENSE-APACHE digest-0.10.7-LICENSE-MIT |
| home | 0.5.12 | MIT OR Apache-2.0 | https://github.com/rust-lang/cargo | program | adler2-2.0.1-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| hostname | 0.4.2 | MIT | https://github.com/djc/hostname | program | hostname-0.4.2-LICENSE |
| hrtf | 0.8.1 | MIT | https://github.com/mrDIMAS/hrtf | program | hrtf-0.8.1-LICENSE |
| http | 1.4.0 | MIT OR Apache-2.0 | https://github.com/hyperium/http | program | http-1.4.0-LICENSE-APACHE http-1.4.0-LICENSE-MIT |
| http | 1.4.0 | MIT OR Apache-2.0 | https://github.com/hyperium/http | web UI | http-1.4.0-LICENSE-APACHE http-1.4.0-LICENSE-MIT |
| httparse | 1.10.1 | MIT OR Apache-2.0 | https://github.com/seanmonstar/httparse | program | ahash-0.8.12-LICENSE-APACHE httparse-1.10.1-LICENSE-MIT |
| http-body | 1.0.1 | MIT | https://github.com/hyperium/http-body | program | http-body-1.0.1-LICENSE |
| http-body-util | 0.1.5 | MIT | https://github.com/hyperium/http-body | program | http-body-util-0.1.5-LICENSE |
| httpdate | 1.0.3 | MIT OR Apache-2.0 | https://github.com/pyfisch/httpdate | program | httpdate-1.0.3-LICENSE-APACHE httpdate-1.0.3-LICENSE-MIT |
| human_bytes | 0.4.3 | BSD-2-Clause | https://git.sr.ht/~nkeor/human_bytes | program | human_bytes-0.4.3-LICENSE |
| hybrid-array | 0.4.12 | MIT OR Apache-2.0 | https://github.com/RustCrypto/hybrid-array | program | block-buffer-0.10.4-LICENSE-APACHE hybrid-array-0.4.12-LICENSE-MIT |
| hyper | 1.9.0 | MIT | https://github.com/hyperium/hyper | program | hyper-1.9.0-LICENSE |
| hyper-rustls | 0.27.9 | Apache-2.0 OR ISC OR MIT | https://github.com/rustls/hyper-rustls | program | ahash-0.8.12-LICENSE-APACHE hyper-rustls-0.27.9-LICENSE-ISC hyper-rustls-0.27.9-LICENSE-MIT |
| hyper-util | 0.1.20 | MIT | https://github.com/hyperium/hyper-util | program | hyper-util-0.1.20-LICENSE |
| iana-time-zone | 0.1.65 | MIT OR Apache-2.0 | https://github.com/strawlab/iana-time-zone | program | iana-time-zone-0.1.65-LICENSE-APACHE iana-time-zone-0.1.65-LICENSE-MIT |
| icu_collections | 2.2.0 | Unicode-3.0 | https://github.com/unicode-org/icu4x | program | icu_collections-2.2.0-LICENSE |
| icu_collections | 2.2.0 | Unicode-3.0 | https://github.com/unicode-org/icu4x | web UI | icu_collections-2.2.0-LICENSE |
| icu_locale_core | 2.2.0 | Unicode-3.0 | https://github.com/unicode-org/icu4x | program | icu_collections-2.2.0-LICENSE |
| icu_locale_core | 2.2.0 | Unicode-3.0 | https://github.com/unicode-org/icu4x | web UI | icu_collections-2.2.0-LICENSE |
| icu_normalizer | 2.2.0 | Unicode-3.0 | https://github.com/unicode-org/icu4x | program | icu_collections-2.2.0-LICENSE |
| icu_normalizer | 2.2.0 | Unicode-3.0 | https://github.com/unicode-org/icu4x | web UI | icu_collections-2.2.0-LICENSE |
| icu_normalizer_data | 2.2.0 | Unicode-3.0 | https://github.com/unicode-org/icu4x | program | icu_collections-2.2.0-LICENSE |
| icu_normalizer_data | 2.2.0 | Unicode-3.0 | https://github.com/unicode-org/icu4x | web UI | icu_collections-2.2.0-LICENSE |
| icu_properties | 2.2.0 | Unicode-3.0 | https://github.com/unicode-org/icu4x | program | icu_collections-2.2.0-LICENSE |
| icu_properties | 2.2.0 | Unicode-3.0 | https://github.com/unicode-org/icu4x | web UI | icu_collections-2.2.0-LICENSE |
| icu_properties_data | 2.2.0 | Unicode-3.0 | https://github.com/unicode-org/icu4x | program | icu_collections-2.2.0-LICENSE |
| icu_properties_data | 2.2.0 | Unicode-3.0 | https://github.com/unicode-org/icu4x | web UI | icu_collections-2.2.0-LICENSE |
| icu_provider | 2.2.0 | Unicode-3.0 | https://github.com/unicode-org/icu4x | program | icu_collections-2.2.0-LICENSE |
| icu_provider | 2.2.0 | Unicode-3.0 | https://github.com/unicode-org/icu4x | web UI | icu_collections-2.2.0-LICENSE |
| ident_case | 1.0.1 | MIT/Apache-2.0 | https://github.com/TedDriggs/ident_case | program | color-0.3.3-LICENSE-MIT |
| idna | 1.1.0 | MIT OR Apache-2.0 | https://github.com/servo/rust-url/ | program | ahash-0.8.12-LICENSE-APACHE idna-1.1.0-LICENSE-MIT |
| idna | 1.1.0 | MIT OR Apache-2.0 | https://github.com/servo/rust-url/ | web UI | ahash-0.8.12-LICENSE-APACHE idna-1.1.0-LICENSE-MIT |
| idna_adapter | 1.2.2 | Apache-2.0 OR MIT | https://github.com/hsivonen/idna_adapter | program | ahash-0.8.12-LICENSE-APACHE idna_adapter-1.2.2-LICENSE-MIT |
| idna_adapter | 1.2.2 | Apache-2.0 OR MIT | https://github.com/hsivonen/idna_adapter | web UI | ahash-0.8.12-LICENSE-APACHE idna_adapter-1.2.2-LICENSE-MIT |
| if-addrs | 0.15.0 | MIT OR BSD-3-Clause | https://github.com/messense/if-addrs | program | if-addrs-0.15.0-LICENSE-BSD if-addrs-0.15.0-LICENSE-MIT |
| image | 0.25.10 | MIT OR Apache-2.0 | https://github.com/image-rs/image | program | arboard-3.6.1-LICENSE-APACHE.txt fdeflate-0.3.7-LICENSE-MIT |
| image | 0.25.10 | MIT OR Apache-2.0 | https://github.com/image-rs/image | web UI | arboard-3.6.1-LICENSE-APACHE.txt fdeflate-0.3.7-LICENSE-MIT |
| indexmap | 2.12.1 | Apache-2.0 OR MIT | https://github.com/indexmap-rs/indexmap | libgstmxl | bitflags-2.10.0-LICENSE-APACHE indexmap-2.12.1-LICENSE-MIT |
| indexmap | 2.14.0 | Apache-2.0 OR MIT | https://github.com/indexmap-rs/indexmap | program | ahash-0.8.12-LICENSE-APACHE indexmap-2.14.0-LICENSE-MIT |
| inlinable_string | 0.1.15 | Apache-2.0/MIT | https://github.com/fitzgen/inlinable_string | program | ahash-0.8.12-LICENSE-APACHE heck-0.5.0-LICENSE-MIT |
| inotify | 0.11.1 | ISC | https://github.com/hannobraun/inotify | program | inotify-0.11.1-LICENSE |
| inotify-sys | 0.1.5 | ISC | https://github.com/hannobraun/inotify-sys | program | inotify-sys-0.1.5-LICENSE |
| inout | 0.2.2 | MIT OR Apache-2.0 | https://github.com/RustCrypto/utils | program | block-buffer-0.10.4-LICENSE-APACHE inout-0.2.2-LICENSE-MIT |
| instant | 0.1.13 | BSD-3-Clause | https://github.com/sebcrozet/instant | program | instant-0.1.13-LICENSE |
| instant | 0.1.13 | BSD-3-Clause | https://github.com/sebcrozet/instant | web UI | instant-0.1.13-LICENSE |
| ipnet | 2.12.0 | MIT OR Apache-2.0 | https://github.com/krisprice/ipnet | program | ipnet-2.12.0-LICENSE-APACHE ipnet-2.12.0-LICENSE-MIT |
| is_terminal_polyfill | 1.70.2 | MIT OR Apache-2.0 | https://github.com/polyfill-rs/is_terminal_polyfill | program | anstream-1.0.0-LICENSE-APACHE anstream-1.0.0-LICENSE-MIT |
| itertools | 0.14.0 | MIT OR Apache-2.0 | https://github.com/rust-itertools/itertools | libgstmxl | bitflags-2.10.0-LICENSE-APACHE either-1.15.0-LICENSE-MIT |
| itertools | 0.14.0 | MIT OR Apache-2.0 | https://github.com/rust-itertools/itertools | program | ahash-0.8.12-LICENSE-APACHE either-1.15.0-LICENSE-MIT |
| itertools | 0.15.0 | MIT OR Apache-2.0 | https://github.com/rust-itertools/itertools | program | ahash-0.8.12-LICENSE-APACHE either-1.15.0-LICENSE-MIT |
| itoa | 1.0.15 | MIT OR Apache-2.0 | https://github.com/dtolnay/itoa | libgstmxl | itoa-1.0.15-LICENSE-APACHE gstreamer-audio-sys-0.24.5-LICENSE |
| itoa | 1.0.18 | MIT OR Apache-2.0 | https://github.com/dtolnay/itoa | program | anyhow-1.0.102-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| itoa | 1.0.18 | MIT OR Apache-2.0 | https://github.com/dtolnay/itoa | web UI | anyhow-1.0.102-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| js-sys | 0.3.98 | MIT OR Apache-2.0 | https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/js-sys | web UI | ahash-0.8.12-LICENSE-APACHE cfg-if-1.0.4-LICENSE-MIT |
| khronos-egl | 6.0.0 | MIT/Apache-2.0 | https://github.com/timothee-haudebourg/khronos-egl | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| kstring | 2.0.2 | MIT OR Apache-2.0 | https://github.com/cobalt-org/kstring | libgstmxl | kstring-2.0.2-LICENSE-APACHE kstring-2.0.2-LICENSE-MIT |
| kstring | 2.0.2 | MIT OR Apache-2.0 | https://github.com/cobalt-org/kstring | program | anstream-1.0.0-LICENSE-APACHE anstream-1.0.0-LICENSE-MIT |
| kurbo | 0.13.1 | Apache-2.0 OR MIT | https://github.com/linebender/kurbo | program | as-raw-xcb-connection-1.0.1-LICENSE-APACHE fearless_simd-0.3.0-LICENSE-MIT |
| kurbo | 0.13.1 | Apache-2.0 OR MIT | https://github.com/linebender/kurbo | web UI | as-raw-xcb-connection-1.0.1-LICENSE-APACHE fearless_simd-0.3.0-LICENSE-MIT |
| lazy_static | 1.5.0 | MIT OR Apache-2.0 | https://github.com/rust-lang-nursery/lazy-static.rs | libgstmxl | bitflags-2.10.0-LICENSE-APACHE lazy_static-1.5.0-LICENSE-MIT |
| lazy_static | 1.5.0 | MIT OR Apache-2.0 | https://github.com/rust-lang-nursery/lazy-static.rs | program | ahash-0.8.12-LICENSE-APACHE lazy_static-1.5.0-LICENSE-MIT |
| lazy_static | 1.5.0 | MIT OR Apache-2.0 | https://github.com/rust-lang-nursery/lazy-static.rs | web UI | ahash-0.8.12-LICENSE-APACHE lazy_static-1.5.0-LICENSE-MIT |
| libc | 0.2.178 | MIT OR Apache-2.0 | https://github.com/rust-lang/libc | libgstmxl | itoa-1.0.15-LICENSE-APACHE libc-0.2.178-LICENSE-MIT |
| libc | 0.2.189 | MIT OR Apache-2.0 | https://github.com/rust-lang/libc | program | anyhow-1.0.102-LICENSE-APACHE libc-0.2.189-LICENSE-MIT |
| libloading | 0.8.9 | ISC | https://github.com/nagisa/rust_libloading/ | libgstmxl | libloading-0.8.9-LICENSE |
| libloading | 0.8.9 | ISC | https://github.com/nagisa/rust_libloading/ | program | libloading-0.8.9-LICENSE |
| libm | 0.2.16 | MIT | https://github.com/rust-lang/compiler-builtins | program | libm-0.2.16-LICENSE.txt |
| linebender_resource_handle | 0.1.1 | Apache-2.0 OR MIT | https://github.com/linebender/raw_resource_handle | program | color-0.3.3-LICENSE-APACHE color-0.3.3-LICENSE-MIT |
| linebender_resource_handle | 0.1.1 | Apache-2.0 OR MIT | https://github.com/linebender/raw_resource_handle | web UI | color-0.3.3-LICENSE-APACHE color-0.3.3-LICENSE-MIT |
| linux-raw-sys | 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | https://github.com/sunfishcode/linux-raw-sys | program | ahash-0.8.12-LICENSE-APACHE linux-raw-sys-0.12.1-LICENSE-Apache-2.0_WITH_LLVM-exception adler2-2.0.1-LICENSE-MIT |
| linux-raw-sys | 0.4.15 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | https://github.com/sunfishcode/linux-raw-sys | program | ahash-0.8.12-LICENSE-APACHE linux-raw-sys-0.12.1-LICENSE-Apache-2.0_WITH_LLVM-exception adler2-2.0.1-LICENSE-MIT |
| litemap | 0.8.2 | Unicode-3.0 | https://github.com/unicode-org/icu4x | program | icu_collections-2.2.0-LICENSE |
| litemap | 0.8.2 | Unicode-3.0 | https://github.com/unicode-org/icu4x | web UI | icu_collections-2.2.0-LICENSE |
| litrs | 1.0.0 | MIT OR Apache-2.0 | https://github.com/LukasKalbertodt/litrs | program | anyhow-1.0.102-LICENSE-APACHE litrs-1.0.0-LICENSE-MIT |
| litrs | 1.0.0 | MIT OR Apache-2.0 | https://github.com/LukasKalbertodt/litrs | web UI | anyhow-1.0.102-LICENSE-APACHE litrs-1.0.0-LICENSE-MIT |
| lock_api | 0.4.14 | MIT OR Apache-2.0 | https://github.com/Amanieu/parking_lot | program | ahash-0.8.12-LICENSE-APACHE lock_api-0.4.14-LICENSE-MIT |
| lock_api | 0.4.14 | MIT OR Apache-2.0 | https://github.com/Amanieu/parking_lot | web UI | ahash-0.8.12-LICENSE-APACHE lock_api-0.4.14-LICENSE-MIT |
| log | 0.4.29 | MIT OR Apache-2.0 | https://github.com/rust-lang/log | libgstmxl | bitflags-2.10.0-LICENSE-APACHE bitflags-2.10.0-LICENSE-MIT |
| log | 0.4.29 | MIT OR Apache-2.0 | https://github.com/rust-lang/log | program | ahash-0.8.12-LICENSE-APACHE bitflags-1.3.2-LICENSE-MIT |
| log | 0.4.29 | MIT OR Apache-2.0 | https://github.com/rust-lang/log | web UI | ahash-0.8.12-LICENSE-APACHE bitflags-1.3.2-LICENSE-MIT |
| lsp-dsp-lib | 1.3.1 | LGPL-3.0-or-later | https://github.com/srperens/lsp-plugins-rs | program | gst-plugins-lsp-1.3.1-LICENSE |
| lsp-dsp-units | 1.3.1 | LGPL-3.0-or-later | https://github.com/srperens/lsp-plugins-rs | program | gst-plugins-lsp-1.3.1-LICENSE |
| matchers | 0.2.0 | MIT | https://github.com/hawkw/matchers | libgstmxl | matchers-0.2.0-LICENSE |
| matchers | 0.2.0 | MIT | https://github.com/hawkw/matchers | program | matchers-0.2.0-LICENSE |
| matchit | 0.8.4 | MIT AND BSD-3-Clause | https://github.com/ibraheemdev/matchit | program | matchit-0.8.4-LICENSE matchit-0.8.4-LICENSE.httprouter |
| md-5 | 0.10.6 | MIT OR Apache-2.0 | https://github.com/RustCrypto/hashes | program | block-buffer-0.10.4-LICENSE-APACHE md-5-0.10.6-LICENSE-MIT |
| mdns-sd | 0.21.0 | Apache-2.0 OR MIT | https://github.com/keepsimple1/mdns-sd | program | mdns-sd-0.21.0-LICENSE-APACHE mdns-sd-0.21.0-LICENSE-MIT |
| memchr | 2.8.0 | Unlicense OR MIT | https://github.com/BurntSushi/memchr | libgstmxl | aho-corasick-1.1.4-LICENSE-MIT aho-corasick-1.1.4-COPYING aho-corasick-1.1.4-UNLICENSE |
| memchr | 2.8.0 | Unlicense OR MIT | https://github.com/BurntSushi/memchr | program | aho-corasick-1.1.4-LICENSE-MIT aho-corasick-1.1.4-COPYING aho-corasick-1.1.4-UNLICENSE |
| memchr | 2.8.0 | Unlicense OR MIT | https://github.com/BurntSushi/memchr | web UI | aho-corasick-1.1.4-LICENSE-MIT aho-corasick-1.1.4-COPYING aho-corasick-1.1.4-UNLICENSE |
| memmap2 | 0.9.10 | MIT OR Apache-2.0 | https://github.com/RazrFalcon/memmap2-rs | program | memmap2-0.9.10-LICENSE-APACHE memmap2-0.9.10-LICENSE-MIT |
| memoffset | 0.9.1 | MIT | https://github.com/Gilnaa/memoffset | program | memoffset-0.9.1-LICENSE |
| memoffset | 0.9.1 | MIT | https://github.com/Gilnaa/memoffset | web UI | memoffset-0.9.1-LICENSE |
| mime | 0.3.17 | MIT OR Apache-2.0 | https://github.com/hyperium/mime | program | ahash-0.8.12-LICENSE-APACHE mime-0.3.17-LICENSE-MIT |
| mime | 0.3.17 | MIT OR Apache-2.0 | https://github.com/hyperium/mime | web UI | ahash-0.8.12-LICENSE-APACHE mime-0.3.17-LICENSE-MIT |
| mime_guess | 2.0.5 | MIT | https://github.com/abonander/mime_guess | program | mime_guess-2.0.5-LICENSE |
| mime_guess | 2.0.5 | MIT | https://github.com/abonander/mime_guess | web UI | mime_guess-2.0.5-LICENSE |
| mime_guess2 | 2.3.1 | MIT | https://github.com/ttys3/mime_guess2 | program | mime_guess2-2.3.1-LICENSE |
| mime_guess2 | 2.3.1 | MIT | https://github.com/ttys3/mime_guess2 | web UI | mime_guess2-2.3.1-LICENSE |
| miniz_oxide | 0.8.9 | MIT OR Zlib OR Apache-2.0 | https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide | program | miniz_oxide-0.8.9-LICENSE arboard-3.6.1-LICENSE-APACHE.txt miniz_oxide-0.8.9-LICENSE-MIT.md miniz_oxide-0.8.9-LICENSE-ZLIB.md |
| miniz_oxide | 0.8.9 | MIT OR Zlib OR Apache-2.0 | https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide | web UI | miniz_oxide-0.8.9-LICENSE arboard-3.6.1-LICENSE-APACHE.txt miniz_oxide-0.8.9-LICENSE-MIT.md miniz_oxide-0.8.9-LICENSE-ZLIB.md |
| mio | 1.2.0 | MIT | https://github.com/tokio-rs/mio | program | mio-1.2.0-LICENSE |
| moxcms | 0.8.1 | BSD-3-Clause OR Apache-2.0 | https://github.com/awxkee/moxcms.git | program | moxcms-0.8.1-LICENSE-APACHE.md moxcms-0.8.1-LICENSE.md |
| moxcms | 0.8.1 | BSD-3-Clause OR Apache-2.0 | https://github.com/awxkee/moxcms.git | web UI | moxcms-0.8.1-LICENSE-APACHE.md moxcms-0.8.1-LICENSE.md |
| ms-gsl | 4.2.0 | MIT | https://github.com/microsoft/vcpkg/tree/master/ports/ms-gsl | libmxl | ms-gsl-copyright |
| muldiv | 1.0.1 | MIT | https://github.com/sdroege/rust-muldiv | libgstmxl | muldiv-1.0.1-LICENSE |
| muldiv | 1.0.1 | MIT | https://github.com/sdroege/rust-muldiv | program | byte-slice-cast-1.2.3-LICENSE |
| multer | 3.1.0 | MIT | https://github.com/rwf2/multer | program | multer-3.1.0-LICENSE |
| multiversion | 0.8.0 | MIT OR Apache-2.0 | https://github.com/calebzulawski/multiversion | program | as-raw-xcb-connection-1.0.1-LICENSE-APACHE multiversion-macros-0.8.0-LICENSE-MIT |
| multiversion-macros | 0.8.0 | MIT OR Apache-2.0 | https://github.com/calebzulawski/multiversion | program | as-raw-xcb-connection-1.0.1-LICENSE-APACHE multiversion-macros-0.8.0-LICENSE-MIT |
| naga | 29.0.3 | MIT OR Apache-2.0 | https://github.com/gfx-rs/wgpu | program | color-0.3.3-LICENSE-APACHE naga-29.0.3-LICENSE.MIT |
| network-interface | 2.0.5 | MIT OR Apache-2.0 | https://github.com/EstebanBorai/network-interface | program | network-interface-2.0.5-LICENSE-APACHE network-interface-2.0.5-LICENSE-MIT |
| nix | 0.31.3 | MIT | https://github.com/nix-rust/nix | program | nix-0.31.3-LICENSE |
| nnnoiseless | 0.5.2 | BSD-3-Clause | https://github.com/jneem/nnnoiseless | program | nnnoiseless-0.5.2-COPYING |
| nohash-hasher | 0.2.0 | Apache-2.0 OR MIT | https://github.com/paritytech/nohash-hasher | program | as-raw-xcb-connection-1.0.1-LICENSE-APACHE nohash-hasher-0.2.0-LICENSE-MIT |
| nohash-hasher | 0.2.0 | Apache-2.0 OR MIT | https://github.com/paritytech/nohash-hasher | web UI | as-raw-xcb-connection-1.0.1-LICENSE-APACHE nohash-hasher-0.2.0-LICENSE-MIT |
| no_std_io2 | 0.9.3 | Apache-2.0 OR MIT | https://github.com/wcampbell0x2a/no-std-io2 | libgstmxl | kstring-2.0.2-LICENSE-APACHE no_std_io2-0.9.3-LICENSE-MIT |
| no_std_io2 | 0.9.4 | Apache-2.0 OR MIT | https://github.com/wcampbell0x2a/no-std-io2 | program | anstream-1.0.0-LICENSE-APACHE no_std_io2-0.9.4-LICENSE-MIT |
| notify | 8.2.0 | CC0-1.0 | https://github.com/notify-rs/notify.git | program | notify-8.2.0-LICENSE-CC0 |
| notify-types | 2.1.0 | MIT OR Apache-2.0 | https://github.com/notify-rs/notify.git | program | notify-types-2.1.0-LICENSE-APACHE notify-types-2.1.0-LICENSE-MIT |
| nu-ansi-term | 0.50.3 | MIT | https://github.com/nushell/nu-ansi-term | libgstmxl | nu-ansi-term-0.50.3-LICENSE |
| nu-ansi-term | 0.50.3 | MIT | https://github.com/nushell/nu-ansi-term | program | nu-ansi-term-0.50.3-LICENSE |
| num-complex | 0.4.6 | MIT OR Apache-2.0 | https://github.com/rust-num/num-complex | program | ahash-0.8.12-LICENSE-APACHE bitflags-1.3.2-LICENSE-MIT |
| num-conv | 0.2.2 | MIT OR Apache-2.0 | https://github.com/jhpratt/num-conv | program | arboard-3.6.1-LICENSE-APACHE.txt num-conv-0.2.2-LICENSE-MIT |
| num-integer | 0.1.46 | MIT OR Apache-2.0 | https://github.com/rust-num/num-integer | libgstmxl | bitflags-2.10.0-LICENSE-APACHE bitflags-2.10.0-LICENSE-MIT |
| num-integer | 0.1.46 | MIT OR Apache-2.0 | https://github.com/rust-num/num-integer | program | ahash-0.8.12-LICENSE-APACHE bitflags-1.3.2-LICENSE-MIT |
| num-rational | 0.4.2 | MIT OR Apache-2.0 | https://github.com/rust-num/num-rational | libgstmxl | bitflags-2.10.0-LICENSE-APACHE bitflags-2.10.0-LICENSE-MIT |
| num-rational | 0.4.2 | MIT OR Apache-2.0 | https://github.com/rust-num/num-rational | program | ahash-0.8.12-LICENSE-APACHE bitflags-1.3.2-LICENSE-MIT |
| num_threads | 0.1.7 | MIT OR Apache-2.0 | https://github.com/jhpratt/num_threads | program | num_threads-0.1.7-LICENSE-Apache num_threads-0.1.7-LICENSE-MIT |
| num-traits | 0.2.19 | MIT OR Apache-2.0 | https://github.com/rust-num/num-traits | libgstmxl | bitflags-2.10.0-LICENSE-APACHE bitflags-2.10.0-LICENSE-MIT |
| num-traits | 0.2.19 | MIT OR Apache-2.0 | https://github.com/rust-num/num-traits | program | ahash-0.8.12-LICENSE-APACHE bitflags-1.3.2-LICENSE-MIT |
| num-traits | 0.2.19 | MIT OR Apache-2.0 | https://github.com/rust-num/num-traits | web UI | ahash-0.8.12-LICENSE-APACHE bitflags-1.3.2-LICENSE-MIT |
| nvml-wrapper | 0.12.1 | MIT OR Apache-2.0 | https://github.com/Cldfire/nvml-wrapper | program | nvml-wrapper-sys-0.9.1-LICENSE-APACHE nvml-wrapper-sys-0.9.1-LICENSE-MIT |
| nvml-wrapper-sys | 0.9.1 | MIT OR Apache-2.0 | https://github.com/Cldfire/nvml-wrapper | program | nvml-wrapper-sys-0.9.1-LICENSE-APACHE nvml-wrapper-sys-0.9.1-LICENSE-MIT |
| once_cell | 1.21.3 | MIT OR Apache-2.0 | https://github.com/matklad/once_cell | libgstmxl | bitflags-2.10.0-LICENSE-APACHE gstreamer-audio-sys-0.24.5-LICENSE |
| once_cell | 1.21.4 | MIT OR Apache-2.0 | https://github.com/matklad/once_cell | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| once_cell | 1.21.4 | MIT OR Apache-2.0 | https://github.com/matklad/once_cell | web UI | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| openssl-probe | 0.2.1 | MIT OR Apache-2.0 | https://github.com/rustls/openssl-probe | program | ahash-0.8.12-LICENSE-APACHE cfg-if-1.0.4-LICENSE-MIT |
| option-ext | 0.2.0 | MPL-2.0 | https://github.com/soc/option-ext.git | program | option-ext-0.2.0-LICENSE.txt |
| option-operations | 0.6.1 | MIT/Apache-2.0 | https://github.com/fengalin/option-operations | libgstmxl | bitflags-2.10.0-LICENSE-APACHE gstreamer-audio-sys-0.24.5-LICENSE |
| option-operations | 0.6.1 | MIT/Apache-2.0 | https://github.com/fengalin/option-operations | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| ordered-float | 5.3.0 | MIT | https://github.com/reem/rust-ordered-float | program | ordered-float-5.3.0-LICENSE-MIT |
| ordered-stream | 0.2.0 | MIT OR Apache-2.0 | https://github.com/danieldg/ordered-stream | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| parking | 2.2.1 | Apache-2.0 OR MIT | https://github.com/smol-rs/parking | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT parking-2.2.1-LICENSE-THIRD-PARTY |
| parking_lot | 0.12.5 | MIT OR Apache-2.0 | https://github.com/Amanieu/parking_lot | program | ahash-0.8.12-LICENSE-APACHE lock_api-0.4.14-LICENSE-MIT |
| parking_lot | 0.12.5 | MIT OR Apache-2.0 | https://github.com/Amanieu/parking_lot | web UI | ahash-0.8.12-LICENSE-APACHE lock_api-0.4.14-LICENSE-MIT |
| parking_lot_core | 0.9.12 | MIT OR Apache-2.0 | https://github.com/Amanieu/parking_lot | program | ahash-0.8.12-LICENSE-APACHE lock_api-0.4.14-LICENSE-MIT |
| parking_lot_core | 0.9.12 | MIT OR Apache-2.0 | https://github.com/Amanieu/parking_lot | web UI | ahash-0.8.12-LICENSE-APACHE lock_api-0.4.14-LICENSE-MIT |
| parse_link_header | 0.4.1 | MIT | https://github.com/g1eny0ung/parse_link_header | program | parse_link_header-0.4.1-LICENSE |
| pastey | 0.2.1 | MIT OR Apache-2.0 | https://github.com/as1100k/pastey | libgstmxl | itoa-1.0.15-LICENSE-APACHE gstreamer-audio-sys-0.24.5-LICENSE |
| pastey | 0.2.2 | MIT OR Apache-2.0 | https://github.com/as1100k/pastey | program | anyhow-1.0.102-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| pear | 0.2.9 | MIT OR Apache-2.0 | https://github.com/SergioBenitez/Pear | program | no text in the crate |
| pear_codegen | 0.2.9 | MIT OR Apache-2.0 | https://github.com/SergioBenitez/Pear | program | no text in the crate |
| peniko | 0.6.1 | Apache-2.0 OR MIT | https://github.com/linebender/peniko | program | peniko-0.6.1-LICENSE-APACHE fearless_simd-0.3.0-LICENSE-MIT |
| peniko | 0.6.1 | Apache-2.0 OR MIT | https://github.com/linebender/peniko | web UI | peniko-0.6.1-LICENSE-APACHE fearless_simd-0.3.0-LICENSE-MIT |
| percent-encoding | 2.3.2 | MIT OR Apache-2.0 | https://github.com/servo/rust-url/ | program | ahash-0.8.12-LICENSE-APACHE idna-1.1.0-LICENSE-MIT |
| percent-encoding | 2.3.2 | MIT OR Apache-2.0 | https://github.com/servo/rust-url/ | web UI | ahash-0.8.12-LICENSE-APACHE idna-1.1.0-LICENSE-MIT |
| phf | 0.13.1 | MIT | https://github.com/rust-phf/rust-phf | program | phf_generator-0.13.1-LICENSE |
| phf_generator | 0.13.1 | MIT | https://github.com/rust-phf/rust-phf | program | phf_generator-0.13.1-LICENSE |
| phf_macros | 0.13.1 | MIT | https://github.com/rust-phf/rust-phf | program | phf_generator-0.13.1-LICENSE |
| phf_shared | 0.13.1 | MIT | https://github.com/rust-phf/rust-phf | program | phf_generator-0.13.1-LICENSE |
| picojson | 1.3.0#3 | BSD-2-Clause | https://github.com/microsoft/vcpkg/tree/master/ports/picojson | libmxl | picojson-copyright |
| pin-project | 1.1.13 | Apache-2.0 OR MIT | https://github.com/taiki-e/pin-project | program | arboard-3.6.1-LICENSE-APACHE.txt adler2-2.0.1-LICENSE-MIT |
| pin-project | 1.1.13 | Apache-2.0 OR MIT | https://github.com/taiki-e/pin-project | web UI | arboard-3.6.1-LICENSE-APACHE.txt adler2-2.0.1-LICENSE-MIT |
| pin-project-internal | 1.1.13 | Apache-2.0 OR MIT | https://github.com/taiki-e/pin-project | program | arboard-3.6.1-LICENSE-APACHE.txt adler2-2.0.1-LICENSE-MIT |
| pin-project-internal | 1.1.13 | Apache-2.0 OR MIT | https://github.com/taiki-e/pin-project | web UI | arboard-3.6.1-LICENSE-APACHE.txt adler2-2.0.1-LICENSE-MIT |
| pin-project-lite | 0.2.16 | Apache-2.0 OR MIT | https://github.com/taiki-e/pin-project-lite | libgstmxl | pin-project-lite-0.2.16-LICENSE-APACHE gstreamer-audio-sys-0.24.5-LICENSE |
| pin-project-lite | 0.2.17 | Apache-2.0 OR MIT | https://github.com/taiki-e/pin-project-lite | program | arboard-3.6.1-LICENSE-APACHE.txt adler2-2.0.1-LICENSE-MIT |
| pin-project-lite | 0.2.17 | Apache-2.0 OR MIT | https://github.com/taiki-e/pin-project-lite | web UI | arboard-3.6.1-LICENSE-APACHE.txt adler2-2.0.1-LICENSE-MIT |
| pin-utils | 0.1.0 | MIT OR Apache-2.0 | https://github.com/rust-lang-nursery/pin-utils | libgstmxl | pin-utils-0.1.0-LICENSE-APACHE pin-utils-0.1.0-LICENSE-MIT |
| piper | 0.2.5 | MIT OR Apache-2.0 | https://github.com/smol-rs/piper | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| png | 0.18.1 | MIT OR Apache-2.0 | https://github.com/image-rs/image-png | program | ahash-0.8.12-LICENSE-APACHE png-0.18.1-LICENSE-MIT |
| png | 0.18.1 | MIT OR Apache-2.0 | https://github.com/image-rs/image-png | web UI | ahash-0.8.12-LICENSE-APACHE png-0.18.1-LICENSE-MIT |
| polling | 3.11.0 | Apache-2.0 OR MIT | https://github.com/smol-rs/polling | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| pollster | 0.4.0 | Apache-2.0/MIT | https://github.com/zesterer/pollster | program | ahash-0.8.12-LICENSE-APACHE pollster-0.4.0-LICENSE-MIT |
| polycool | 0.4.0 | MIT OR Apache-2.0 | https://github.com/linebender/kurbo | program | as-raw-xcb-connection-1.0.1-LICENSE-APACHE fearless_simd-0.3.0-LICENSE-MIT |
| polycool | 0.4.0 | MIT OR Apache-2.0 | https://github.com/linebender/kurbo | web UI | as-raw-xcb-connection-1.0.1-LICENSE-APACHE fearless_simd-0.3.0-LICENSE-MIT |
| potential_utf | 0.1.5 | Unicode-3.0 | https://github.com/unicode-org/icu4x | program | icu_collections-2.2.0-LICENSE |
| potential_utf | 0.1.5 | Unicode-3.0 | https://github.com/unicode-org/icu4x | web UI | icu_collections-2.2.0-LICENSE |
| powerfmt | 0.2.0 | MIT OR Apache-2.0 | https://github.com/jhpratt/powerfmt | program | powerfmt-0.2.0-LICENSE-Apache powerfmt-0.2.0-LICENSE-MIT |
| ppv-lite86 | 0.2.21 | MIT OR Apache-2.0 | https://github.com/cryptocorrosion/cryptocorrosion | program | ppv-lite86-0.2.21-LICENSE-APACHE ppv-lite86-0.2.21-LICENSE-MIT |
| presser | 0.3.1 | MIT OR Apache-2.0 | https://github.com/EmbarkStudios/presser | program | bit-set-0.9.1-LICENSE-APACHE presser-0.3.1-LICENSE-MIT |
| primal-check | 0.3.4 | MIT OR Apache-2.0 | https://github.com/huonw/primal | program | ahash-0.8.12-LICENSE-APACHE primal-check-0.3.4-LICENSE-MIT |
| proc-macro2 | 1.0.103 | MIT OR Apache-2.0 | https://github.com/dtolnay/proc-macro2 | libgstmxl | itoa-1.0.15-LICENSE-APACHE gstreamer-audio-sys-0.24.5-LICENSE |
| proc-macro2 | 1.0.106 | MIT OR Apache-2.0 | https://github.com/dtolnay/proc-macro2 | program | anyhow-1.0.102-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| proc-macro2 | 1.0.106 | MIT OR Apache-2.0 | https://github.com/dtolnay/proc-macro2 | web UI | anyhow-1.0.102-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| proc-macro2-diagnostics | 0.10.1 | MIT/Apache-2.0 | https://github.com/SergioBenitez/proc-macro2-diagnostics | program | anyhow-1.0.102-LICENSE-APACHE proc-macro2-diagnostics-0.10.1-LICENSE-MIT |
| proc-macro-crate | 3.4.0 | MIT OR Apache-2.0 | https://github.com/bkchr/proc-macro-crate | libgstmxl | proc-macro-crate-3.4.0-LICENSE-APACHE gstreamer-audio-sys-0.24.5-LICENSE |
| proc-macro-crate | 3.5.0 | MIT OR Apache-2.0 | https://github.com/bkchr/proc-macro-crate | program | adler2-2.0.1-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| profiling | 1.0.18 | MIT OR Apache-2.0 | https://github.com/aclysma/profiling | program | no text in the crate |
| profiling | 1.0.18 | MIT OR Apache-2.0 | https://github.com/aclysma/profiling | web UI | no text in the crate |
| pxfm | 0.1.29 | BSD-3-Clause OR Apache-2.0 | https://github.com/awxkee/pxfm | program | moxcms-0.8.1-LICENSE-APACHE.md moxcms-0.8.1-LICENSE.md |
| pxfm | 0.1.29 | BSD-3-Clause OR Apache-2.0 | https://github.com/awxkee/pxfm | web UI | moxcms-0.8.1-LICENSE-APACHE.md moxcms-0.8.1-LICENSE.md |
| qrcodegen | 1.8.0 | MIT | https://github.com/nayuki/QR-Code-generator | program | no text in the crate |
| qrcodegen | 1.8.0 | MIT | https://github.com/nayuki/QR-Code-generator | web UI | no text in the crate |
| quick-xml | 0.39.4 | MIT | https://github.com/tafia/quick-xml | program | quick-xml-0.39.4-LICENSE-MIT.md |
| quote | 1.0.42 | MIT OR Apache-2.0 | https://github.com/dtolnay/quote | libgstmxl | itoa-1.0.15-LICENSE-APACHE gstreamer-audio-sys-0.24.5-LICENSE |
| quote | 1.0.45 | MIT OR Apache-2.0 | https://github.com/dtolnay/quote | program | anyhow-1.0.102-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| quote | 1.0.45 | MIT OR Apache-2.0 | https://github.com/dtolnay/quote | web UI | anyhow-1.0.102-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| rand | 0.10.1 | MIT OR Apache-2.0 | https://github.com/rust-random/rand | program | rand_chacha-0.9.0-LICENSE-APACHE rand_chacha-0.3.1-LICENSE-MIT |
| rand | 0.8.6 | MIT OR Apache-2.0 | https://github.com/rust-random/rand | program | rand_chacha-0.9.0-LICENSE-APACHE rand_chacha-0.3.1-LICENSE-MIT |
| rand | 0.9.4 | MIT OR Apache-2.0 | https://github.com/rust-random/rand | program | rand_chacha-0.9.0-LICENSE-APACHE rand_chacha-0.3.1-LICENSE-MIT |
| rand_chacha | 0.3.1 | MIT OR Apache-2.0 | https://github.com/rust-random/rand | program | getrandom-0.2.17-LICENSE-APACHE rand_chacha-0.3.1-LICENSE-MIT |
| rand_chacha | 0.9.0 | MIT OR Apache-2.0 | https://github.com/rust-random/rand | program | rand_chacha-0.9.0-LICENSE-APACHE rand_chacha-0.3.1-LICENSE-MIT |
| rand_core | 0.10.1 | MIT OR Apache-2.0 | https://github.com/rust-random/rand_core | program | rand_core-0.10.1-LICENSE-APACHE rand_core-0.10.1-LICENSE-MIT |
| rand_core | 0.6.4 | MIT OR Apache-2.0 | https://github.com/rust-random/rand | program | rand_core-0.10.1-LICENSE-APACHE rand_chacha-0.3.1-LICENSE-MIT |
| rand_core | 0.9.5 | MIT OR Apache-2.0 | https://github.com/rust-random/rand | program | rand_core-0.10.1-LICENSE-APACHE rand_chacha-0.3.1-LICENSE-MIT |
| raw-window-handle | 0.6.2 | MIT OR Apache-2.0 OR Zlib | https://github.com/rust-windowing/raw-window-handle | program | arboard-3.6.1-LICENSE-APACHE.txt raw-window-handle-0.6.2-LICENSE-MIT.md raw-window-handle-0.6.2-LICENSE-ZLIB.md |
| raw-window-handle | 0.6.2 | MIT OR Apache-2.0 OR Zlib | https://github.com/rust-windowing/raw-window-handle | web UI | arboard-3.6.1-LICENSE-APACHE.txt raw-window-handle-0.6.2-LICENSE-MIT.md raw-window-handle-0.6.2-LICENSE-ZLIB.md |
| rayon | 1.12.0 | MIT OR Apache-2.0 | https://github.com/rayon-rs/rayon | program | ahash-0.8.12-LICENSE-APACHE lazy_static-1.5.0-LICENSE-MIT |
| rayon-core | 1.13.0 | MIT OR Apache-2.0 | https://github.com/rayon-rs/rayon | program | ahash-0.8.12-LICENSE-APACHE lazy_static-1.5.0-LICENSE-MIT |
| read-fonts | 0.37.0 | MIT OR Apache-2.0 | https://github.com/googlefonts/fontations | program | font-types-0.11.3-LICENSE-APACHE font-types-0.11.3-LICENSE-MIT |
| read-fonts | 0.37.0 | MIT OR Apache-2.0 | https://github.com/googlefonts/fontations | web UI | font-types-0.11.3-LICENSE-APACHE font-types-0.11.3-LICENSE-MIT |
| realfft | 3.5.0 | MIT | https://github.com/HEnquist/realfft | program | no text in the crate |
| regex | 1.12.2 | MIT OR Apache-2.0 | https://github.com/rust-lang/regex | libgstmxl | bitflags-2.10.0-LICENSE-APACHE bitflags-2.10.0-LICENSE-MIT |
| regex | 1.12.3 | MIT OR Apache-2.0 | https://github.com/rust-lang/regex | program | ahash-0.8.12-LICENSE-APACHE bitflags-1.3.2-LICENSE-MIT |
| regex-automata | 0.4.13 | MIT OR Apache-2.0 | https://github.com/rust-lang/regex | libgstmxl | bitflags-2.10.0-LICENSE-APACHE bitflags-2.10.0-LICENSE-MIT |
| regex-automata | 0.4.14 | MIT OR Apache-2.0 | https://github.com/rust-lang/regex | program | ahash-0.8.12-LICENSE-APACHE bitflags-1.3.2-LICENSE-MIT |
| regex-syntax | 0.8.10 | MIT OR Apache-2.0 | https://github.com/rust-lang/regex | program | ahash-0.8.12-LICENSE-APACHE bitflags-1.3.2-LICENSE-MIT |
| regex-syntax | 0.8.8 | MIT OR Apache-2.0 | https://github.com/rust-lang/regex | libgstmxl | bitflags-2.10.0-LICENSE-APACHE bitflags-2.10.0-LICENSE-MIT |
| renderdoc-sys | 1.1.0 | MIT OR Apache-2.0 | https://github.com/ebkalderon/renderdoc-rs | program | ahash-0.8.12-LICENSE-APACHE renderdoc-sys-1.1.0-LICENSE-MIT |
| reqwest | 0.12.28 | MIT OR Apache-2.0 | https://github.com/seanmonstar/reqwest | program | reqwest-0.12.28-LICENSE-APACHE reqwest-0.12.28-LICENSE-MIT |
| reqwest | 0.13.4 | MIT OR Apache-2.0 | https://github.com/seanmonstar/reqwest | program | reqwest-0.12.28-LICENSE-APACHE reqwest-0.13.4-LICENSE-MIT |
| reqwest | 0.13.4 | MIT OR Apache-2.0 | https://github.com/seanmonstar/reqwest | web UI | reqwest-0.12.28-LICENSE-APACHE reqwest-0.13.4-LICENSE-MIT |
| ring | 0.17.14 | Apache-2.0 AND ISC | https://github.com/briansmith/ring | program | ring-0.17.14-LICENSE ring-0.17.14-LICENSE-BoringSSL ring-0.17.14-LICENSE-other-bits |
| ron | 0.12.1 | MIT OR Apache-2.0 | https://github.com/ron-rs/ron | program | ahash-0.8.12-LICENSE-APACHE ron-0.12.1-LICENSE-MIT |
| ron | 0.12.1 | MIT OR Apache-2.0 | https://github.com/ron-rs/ron | web UI | ahash-0.8.12-LICENSE-APACHE ron-0.12.1-LICENSE-MIT |
| rtcp-types | 0.3.0 | MIT OR Apache-2.0 | https://github.com/ystreet/rtcp-types | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| rtp-types | 0.1.2 | MIT OR Apache-2.0 | https://github.com/ystreet/rtp-types | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| rubato | 0.14.1 | MIT | https://github.com/HEnquist/rubato | program | rubato-0.14.1-LICENSE.txt |
| rustc-hash | 1.1.0 | Apache-2.0/MIT | https://github.com/rust-lang-nursery/rustc-hash | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| rustc-hash | 2.1.2 | Apache-2.0 OR MIT | https://github.com/rust-lang/rustc-hash | program | rustc-hash-2.1.2-LICENSE-APACHE async-recursion-1.1.1-LICENSE-MIT |
| rust-embed | 8.12.0 | MIT | https://pyrossh.dev/repos/rust-embed | program | rust-embed-impl-8.12.0-LICENSE |
| rust-embed-impl | 8.12.0 | MIT | https://pyrossh.dev/repos/rust-embed | program | rust-embed-impl-8.12.0-LICENSE |
| rust-embed-utils | 8.12.0 | MIT | https://pyrossh.dev/repos/rust-embed | program | rust-embed-impl-8.12.0-LICENSE |
| rustfft | 6.4.1 | MIT OR Apache-2.0 | https://github.com/ejmahler/RustFFT | program | rustfft-6.4.1-LICENSE-APACHE rustfft-6.4.1-LICENSE-MIT |
| rustix | 0.38.44 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | https://github.com/bytecodealliance/rustix | program | ahash-0.8.12-LICENSE-APACHE linux-raw-sys-0.12.1-LICENSE-Apache-2.0_WITH_LLVM-exception adler2-2.0.1-LICENSE-MIT |
| rustix | 1.1.4 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | https://github.com/bytecodealliance/rustix | program | ahash-0.8.12-LICENSE-APACHE linux-raw-sys-0.12.1-LICENSE-Apache-2.0_WITH_LLVM-exception adler2-2.0.1-LICENSE-MIT |
| rustls | 0.23.41 | Apache-2.0 OR ISC OR MIT | https://github.com/rustls/rustls | program | ahash-0.8.12-LICENSE-APACHE hyper-rustls-0.27.9-LICENSE-ISC hyper-rustls-0.27.9-LICENSE-MIT |
| rustls-native-certs | 0.8.3 | Apache-2.0 OR ISC OR MIT | https://github.com/rustls/rustls-native-certs | program | rustls-native-certs-0.8.3-LICENSE ahash-0.8.12-LICENSE-APACHE hyper-rustls-0.27.9-LICENSE-ISC hyper-rustls-0.27.9-LICENSE-MIT |
| rustls-pki-types | 1.14.1 | MIT OR Apache-2.0 | https://github.com/rustls/pki-types | program | rustls-pki-types-1.14.1-LICENSE-APACHE rustls-pki-types-1.14.1-LICENSE-MIT |
| rustls-platform-verifier | 0.7.0 | MIT OR Apache-2.0 | https://github.com/rustls/rustls-platform-verifier | program | atomic_refcell-0.1.14-LICENSE.APACHE rustls-platform-verifier-0.7.0-LICENSE-MIT |
| rustls-webpki | 0.103.13 | ISC | https://github.com/rustls/webpki | program | rustls-webpki-0.103.13-LICENSE |
| rustversion | 1.0.22 | MIT OR Apache-2.0 | https://github.com/dtolnay/rustversion | program | anyhow-1.0.102-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| ryu | 1.0.20 | Apache-2.0 OR BSL-1.0 | https://github.com/dtolnay/ryu | libgstmxl | itoa-1.0.15-LICENSE-APACHE ryu-1.0.20-LICENSE-BOOST |
| ryu | 1.0.23 | Apache-2.0 OR BSL-1.0 | https://github.com/dtolnay/ryu | program | anyhow-1.0.102-LICENSE-APACHE ryu-1.0.23-LICENSE-BOOST |
| same-file | 1.0.6 | Unlicense/MIT | https://github.com/BurntSushi/same-file | program | same-file-1.0.6-LICENSE-MIT aho-corasick-1.1.4-COPYING aho-corasick-1.1.4-UNLICENSE |
| scoped-tls | 1.0.1 | MIT/Apache-2.0 | https://github.com/alexcrichton/scoped-tls | program | ahash-0.8.12-LICENSE-APACHE cfg-if-1.0.4-LICENSE-MIT |
| scopeguard | 1.2.0 | MIT OR Apache-2.0 | https://github.com/bluss/scopeguard | program | ahash-0.8.12-LICENSE-APACHE scopeguard-1.2.0-LICENSE-MIT |
| scopeguard | 1.2.0 | MIT OR Apache-2.0 | https://github.com/bluss/scopeguard | web UI | ahash-0.8.12-LICENSE-APACHE scopeguard-1.2.0-LICENSE-MIT |
| self_cell | 1.2.2 | Apache-2.0 OR GPL-2.0-only | https://github.com/Voultapher/self_cell | program | atomic_refcell-0.1.14-LICENSE.APACHE self_cell-1.2.2-LICENSE-GPLv2 |
| self_cell | 1.2.2 | Apache-2.0 OR GPL-2.0-only | https://github.com/Voultapher/self_cell | web UI | atomic_refcell-0.1.14-LICENSE.APACHE self_cell-1.2.2-LICENSE-GPLv2 |
| serde | 1.0.228 | MIT OR Apache-2.0 | https://github.com/serde-rs/serde | libgstmxl | itoa-1.0.15-LICENSE-APACHE gstreamer-audio-sys-0.24.5-LICENSE |
| serde | 1.0.228 | MIT OR Apache-2.0 | https://github.com/serde-rs/serde | program | anyhow-1.0.102-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| serde | 1.0.228 | MIT OR Apache-2.0 | https://github.com/serde-rs/serde | web UI | anyhow-1.0.102-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| serde_bytes | 0.11.19 | MIT OR Apache-2.0 | https://github.com/serde-rs/bytes | program | anyhow-1.0.102-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| serde_core | 1.0.228 | MIT OR Apache-2.0 | https://github.com/serde-rs/serde | libgstmxl | itoa-1.0.15-LICENSE-APACHE gstreamer-audio-sys-0.24.5-LICENSE |
| serde_core | 1.0.228 | MIT OR Apache-2.0 | https://github.com/serde-rs/serde | program | anyhow-1.0.102-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| serde_core | 1.0.228 | MIT OR Apache-2.0 | https://github.com/serde-rs/serde | web UI | anyhow-1.0.102-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| serde_derive | 1.0.228 | MIT OR Apache-2.0 | https://github.com/serde-rs/serde | libgstmxl | itoa-1.0.15-LICENSE-APACHE gstreamer-audio-sys-0.24.5-LICENSE |
| serde_derive | 1.0.228 | MIT OR Apache-2.0 | https://github.com/serde-rs/serde | program | anyhow-1.0.102-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| serde_derive | 1.0.228 | MIT OR Apache-2.0 | https://github.com/serde-rs/serde | web UI | anyhow-1.0.102-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| serde_json | 1.0.145 | MIT OR Apache-2.0 | https://github.com/serde-rs/json | libgstmxl | itoa-1.0.15-LICENSE-APACHE gstreamer-audio-sys-0.24.5-LICENSE |
| serde_json | 1.0.150 | MIT OR Apache-2.0 | https://github.com/serde-rs/json | program | anyhow-1.0.102-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| serde_json | 1.0.150 | MIT OR Apache-2.0 | https://github.com/serde-rs/json | web UI | anyhow-1.0.102-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| serde_path_to_error | 0.1.20 | MIT OR Apache-2.0 | https://github.com/dtolnay/path-to-error | program | anyhow-1.0.102-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| serde_repr | 0.1.20 | MIT OR Apache-2.0 | https://github.com/dtolnay/serde-repr | program | anyhow-1.0.102-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| serde_spanned | 0.6.9 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml | program | anstream-1.0.0-LICENSE-APACHE anstream-1.0.0-LICENSE-MIT |
| serde_urlencoded | 0.7.1 | MIT/Apache-2.0 | https://github.com/nox/serde_urlencoded | program | anyhow-1.0.102-LICENSE-APACHE serde_urlencoded-0.7.1-LICENSE-MIT |
| sha1 | 0.10.6 | MIT OR Apache-2.0 | https://github.com/RustCrypto/hashes | program | block-buffer-0.10.4-LICENSE-APACHE md-5-0.10.6-LICENSE-MIT |
| sha1_smol | 1.0.1 | BSD-3-Clause | https://github.com/mitsuhiko/sha1-smol | program | sha1_smol-1.0.1-LICENSE |
| sha1_smol | 1.0.1 | BSD-3-Clause | https://github.com/mitsuhiko/sha1-smol | web UI | sha1_smol-1.0.1-LICENSE |
| sha2 | 0.10.9 | MIT OR Apache-2.0 | https://github.com/RustCrypto/hashes | program | block-buffer-0.10.4-LICENSE-APACHE md-5-0.10.6-LICENSE-MIT |
| sha2 | 0.11.0 | MIT OR Apache-2.0 | https://github.com/RustCrypto/hashes | program | block-buffer-0.10.4-LICENSE-APACHE sha2-0.11.0-LICENSE-MIT |
| sharded-slab | 0.1.7 | MIT | https://github.com/hawkw/sharded-slab | libgstmxl | sharded-slab-0.1.7-LICENSE |
| sharded-slab | 0.1.7 | MIT | https://github.com/hawkw/sharded-slab | program | sharded-slab-0.1.7-LICENSE |
| sharded-slab | 0.1.7 | MIT | https://github.com/hawkw/sharded-slab | web UI | sharded-slab-0.1.7-LICENSE |
| signal-hook | 0.3.18 | Apache-2.0/MIT | https://github.com/vorner/signal-hook | program | ahash-0.8.12-LICENSE-APACHE signal-hook-mio-0.2.5-LICENSE-MIT |
| signal-hook-mio | 0.2.5 | MIT OR Apache-2.0 | https://github.com/vorner/signal-hook | program | ahash-0.8.12-LICENSE-APACHE signal-hook-mio-0.2.5-LICENSE-MIT |
| signal-hook-registry | 1.4.8 | MIT OR Apache-2.0 | https://github.com/vorner/signal-hook | program | ahash-0.8.12-LICENSE-APACHE signal-hook-mio-0.2.5-LICENSE-MIT |
| simd-adler32 | 0.3.9 | MIT | https://github.com/mcountryman/simd-adler32 | program | simd-adler32-0.3.9-LICENSE.md |
| simd-adler32 | 0.3.9 | MIT | https://github.com/mcountryman/simd-adler32 | web UI | simd-adler32-0.3.9-LICENSE.md |
| siphasher | 1.0.3 | MIT/Apache-2.0 | https://github.com/jedisct1/rust-siphash | program | siphasher-1.0.3-COPYING |
| skrifa | 0.40.0 | MIT OR Apache-2.0 | https://github.com/googlefonts/fontations | program | font-types-0.11.3-LICENSE-APACHE font-types-0.11.3-LICENSE-MIT |
| skrifa | 0.40.0 | MIT OR Apache-2.0 | https://github.com/googlefonts/fontations | web UI | font-types-0.11.3-LICENSE-APACHE font-types-0.11.3-LICENSE-MIT |
| slab | 0.4.11 | MIT | https://github.com/tokio-rs/slab | libgstmxl | slab-0.4.11-LICENSE |
| slab | 0.4.12 | MIT | https://github.com/tokio-rs/slab | program | slab-0.4.12-LICENSE |
| slab | 0.4.12 | MIT | https://github.com/tokio-rs/slab | web UI | slab-0.4.12-LICENSE |
| slotmap | 1.1.1 | Zlib | https://github.com/orlp/slotmap | web UI | slotmap-1.1.1-LICENSE |
| smallvec | 1.15.1 | MIT OR Apache-2.0 | https://github.com/servo/rust-smallvec | libgstmxl | bitflags-2.10.0-LICENSE-APACHE smallvec-1.15.1-LICENSE-MIT |
| smallvec | 1.15.1 | MIT OR Apache-2.0 | https://github.com/servo/rust-smallvec | program | ahash-0.8.12-LICENSE-APACHE smallvec-1.15.1-LICENSE-MIT |
| smallvec | 1.15.1 | MIT OR Apache-2.0 | https://github.com/servo/rust-smallvec | web UI | ahash-0.8.12-LICENSE-APACHE smallvec-1.15.1-LICENSE-MIT |
| smithay-client-toolkit | 0.19.2 | MIT | https://github.com/smithay/client-toolkit | program | smithay-client-toolkit-0.19.2-LICENSE.txt |
| smithay-client-toolkit | 0.20.0 | MIT | https://github.com/smithay/client-toolkit | program | smithay-client-toolkit-0.19.2-LICENSE.txt |
| smithay-clipboard | 0.7.3 | MIT | https://github.com/smithay/smithay-clipboard | program | smithay-clipboard-0.7.3-LICENSE |
| smol_str | 0.2.2 | MIT OR Apache-2.0 | https://github.com/rust-analyzer/smol_str | program | ahash-0.8.12-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| socket2 | 0.6.4 | MIT OR Apache-2.0 | https://github.com/rust-lang/socket2 | program | ahash-0.8.12-LICENSE-APACHE cfg-if-1.0.4-LICENSE-MIT |
| socket-pktinfo | 0.4.1 | MIT | https://github.com/pixsper/socket-pktinfo | program | socket-pktinfo-0.4.1-LICENSE |
| spdlog | 1.15.3 | MIT | https://github.com/microsoft/vcpkg/tree/master/ports/spdlog | libmxl | spdlog-copyright |
| spin | 0.9.8 | MIT | https://github.com/mvdnes/spin-rs.git | program | spin-0.9.8-LICENSE |
| spirv | 0.4.0+sdk-1.4.341.0 | Apache-2.0 | https://github.com/gfx-rs/rspirv | program | no text in the crate |
| sqlx | 0.8.6 | MIT OR Apache-2.0 | https://github.com/launchbadge/sqlx | program | sqlx-core-0.8.6-LICENSE-APACHE sqlx-core-0.8.6-LICENSE-MIT |
| sqlx-core | 0.8.6 | MIT OR Apache-2.0 | https://github.com/launchbadge/sqlx | program | sqlx-core-0.8.6-LICENSE-APACHE sqlx-core-0.8.6-LICENSE-MIT |
| sqlx-macros | 0.8.6 | MIT OR Apache-2.0 | https://github.com/launchbadge/sqlx | program | sqlx-core-0.8.6-LICENSE-APACHE sqlx-core-0.8.6-LICENSE-MIT |
| sqlx-macros-core | 0.8.6 | MIT OR Apache-2.0 | https://github.com/launchbadge/sqlx | program | sqlx-core-0.8.6-LICENSE-APACHE sqlx-core-0.8.6-LICENSE-MIT |
| sqlx-postgres | 0.8.6 | MIT OR Apache-2.0 | https://github.com/launchbadge/sqlx | program | sqlx-core-0.8.6-LICENSE-APACHE sqlx-core-0.8.6-LICENSE-MIT |
| stable_deref_trait | 1.2.1 | MIT OR Apache-2.0 | https://github.com/storyyeller/stable_deref_trait | program | ahash-0.8.12-LICENSE-APACHE stable_deref_trait-1.2.1-LICENSE-MIT |
| stable_deref_trait | 1.2.1 | MIT OR Apache-2.0 | https://github.com/storyyeller/stable_deref_trait | web UI | ahash-0.8.12-LICENSE-APACHE stable_deref_trait-1.2.1-LICENSE-MIT |
| static_assertions | 1.1.0 | MIT OR Apache-2.0 | https://github.com/nvzqz/static-assertions-rs | libgstmxl | MXL-LICENSE.txt static_assertions-1.1.0-LICENSE-MIT |
| static_assertions | 1.1.0 | MIT OR Apache-2.0 | https://github.com/nvzqz/static-assertions-rs | program | as-raw-xcb-connection-1.0.1-LICENSE-APACHE static_assertions-1.1.0-LICENSE-MIT |
| static_assertions | 1.1.0 | MIT OR Apache-2.0 | https://github.com/nvzqz/static-assertions-rs | web UI | as-raw-xcb-connection-1.0.1-LICENSE-APACHE static_assertions-1.1.0-LICENSE-MIT |
| stduuid | 1.2.3 | MIT | https://github.com/microsoft/vcpkg/tree/master/ports/stduuid | libmxl | stduuid-copyright |
| strength_reduce | 0.2.4 | MIT OR Apache-2.0 | http://github.com/ejmahler/strength_reduce | program | rustfft-6.4.1-LICENSE-APACHE rustfft-6.4.1-LICENSE-MIT |
| stringprep | 0.1.5 | MIT/Apache-2.0 | https://github.com/sfackler/rust-stringprep | program | anstream-1.0.0-LICENSE-APACHE stringprep-0.1.5-LICENSE-MIT |
| strsim | 0.11.1 | MIT | https://github.com/rapidfuzz/strsim-rs | program | strsim-0.11.1-LICENSE |
| subtle | 2.6.1 | BSD-3-Clause | https://github.com/dalek-cryptography/subtle | program | subtle-2.6.1-LICENSE |
| symlink | 0.1.0 | MIT/Apache-2.0 | https://gitlab.com/chris-morgan/symlink | program | ahash-0.8.12-LICENSE-APACHE symlink-0.1.0-LICENSE-MIT |
| syn | 2.0.117 | MIT OR Apache-2.0 | https://github.com/dtolnay/syn | libgstmxl | itoa-1.0.15-LICENSE-APACHE gstreamer-audio-sys-0.24.5-LICENSE |
| syn | 2.0.117 | MIT OR Apache-2.0 | https://github.com/dtolnay/syn | program | anyhow-1.0.102-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| syn | 2.0.117 | MIT OR Apache-2.0 | https://github.com/dtolnay/syn | web UI | anyhow-1.0.102-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| syn | 3.0.4 | MIT OR Apache-2.0 | https://github.com/dtolnay/syn | program | anyhow-1.0.102-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| syn | 3.0.4 | MIT OR Apache-2.0 | https://github.com/dtolnay/syn | web UI | anyhow-1.0.102-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| sync_wrapper | 1.0.2 | Apache-2.0 | https://github.com/Actyx/sync_wrapper | program | arboard-3.6.1-LICENSE-APACHE.txt |
| sync_wrapper | 1.0.2 | Apache-2.0 | https://github.com/Actyx/sync_wrapper | web UI | arboard-3.6.1-LICENSE-APACHE.txt |
| synstructure | 0.13.2 | MIT | https://github.com/mystor/synstructure | program | synstructure-0.13.2-LICENSE |
| synstructure | 0.13.2 | MIT | https://github.com/mystor/synstructure | web UI | synstructure-0.13.2-LICENSE |
| sysinfo | 0.39.6 | MIT | https://github.com/GuillaumeGomez/sysinfo | program | sysinfo-0.39.6-LICENSE |
| target-features | 0.1.6 | MIT OR Apache-2.0 | https://github.com/calebzulawski/target-features | program | as-raw-xcb-connection-1.0.1-LICENSE-APACHE target-features-0.1.6-LICENSE-MIT |
| tempfile | 3.27.0 | MIT OR Apache-2.0 | https://github.com/Stebalien/tempfile | program | ahash-0.8.12-LICENSE-APACHE tempfile-3.27.0-LICENSE-MIT |
| test-log | 0.2.20 | Apache-2.0 OR MIT | https://github.com/d-e-s-o/test-log.git | program | getrandom-0.2.17-LICENSE-APACHE test-log-core-0.2.20-LICENSE-MIT |
| test-log-core | 0.2.20 | Apache-2.0 OR MIT | https://github.com/d-e-s-o/test-log.git | program | getrandom-0.2.17-LICENSE-APACHE test-log-core-0.2.20-LICENSE-MIT |
| test-log-macros | 0.2.20 | Apache-2.0 OR MIT | https://github.com/d-e-s-o/test-log.git | program | getrandom-0.2.17-LICENSE-APACHE test-log-core-0.2.20-LICENSE-MIT |
| thiserror | 1.0.69 | MIT OR Apache-2.0 | https://github.com/dtolnay/thiserror | program | anyhow-1.0.102-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| thiserror | 2.0.17 | MIT OR Apache-2.0 | https://github.com/dtolnay/thiserror | libgstmxl | itoa-1.0.15-LICENSE-APACHE gstreamer-audio-sys-0.24.5-LICENSE |
| thiserror | 2.0.20 | MIT OR Apache-2.0 | https://github.com/dtolnay/thiserror | program | anyhow-1.0.102-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| thiserror | 2.0.20 | MIT OR Apache-2.0 | https://github.com/dtolnay/thiserror | web UI | anyhow-1.0.102-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| thiserror-impl | 1.0.69 | MIT OR Apache-2.0 | https://github.com/dtolnay/thiserror | program | anyhow-1.0.102-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| thiserror-impl | 2.0.17 | MIT OR Apache-2.0 | https://github.com/dtolnay/thiserror | libgstmxl | itoa-1.0.15-LICENSE-APACHE gstreamer-audio-sys-0.24.5-LICENSE |
| thiserror-impl | 2.0.20 | MIT OR Apache-2.0 | https://github.com/dtolnay/thiserror | program | anyhow-1.0.102-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| thiserror-impl | 2.0.20 | MIT OR Apache-2.0 | https://github.com/dtolnay/thiserror | web UI | anyhow-1.0.102-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| thread_local | 1.1.9 | MIT OR Apache-2.0 | https://github.com/Amanieu/thread_local-rs | libgstmxl | bitflags-2.10.0-LICENSE-APACHE thread_local-1.1.9-LICENSE-MIT |
| thread_local | 1.1.9 | MIT OR Apache-2.0 | https://github.com/Amanieu/thread_local-rs | program | ahash-0.8.12-LICENSE-APACHE lock_api-0.4.14-LICENSE-MIT |
| thread_local | 1.1.9 | MIT OR Apache-2.0 | https://github.com/Amanieu/thread_local-rs | web UI | ahash-0.8.12-LICENSE-APACHE lock_api-0.4.14-LICENSE-MIT |
| thread-priority | 3.1.1 | MIT | https://github.com/iddm/thread-priority | program | thread-priority-3.1.1-LICENSE |
| time | 0.3.51 | MIT OR Apache-2.0 | https://github.com/time-rs/time | program | arboard-3.6.1-LICENSE-APACHE.txt time-core-0.1.9-LICENSE-MIT |
| time-core | 0.1.9 | MIT OR Apache-2.0 | https://github.com/time-rs/time | program | arboard-3.6.1-LICENSE-APACHE.txt time-core-0.1.9-LICENSE-MIT |
| time-macros | 0.2.30 | MIT OR Apache-2.0 | https://github.com/time-rs/time | program | arboard-3.6.1-LICENSE-APACHE.txt time-core-0.1.9-LICENSE-MIT |
| tinystr | 0.8.3 | Unicode-3.0 | https://github.com/unicode-org/icu4x | program | icu_collections-2.2.0-LICENSE |
| tinystr | 0.8.3 | Unicode-3.0 | https://github.com/unicode-org/icu4x | web UI | icu_collections-2.2.0-LICENSE |
| tinyvec | 1.11.0 | Zlib OR Apache-2.0 OR MIT | https://github.com/Lokathor/tinyvec | program | as-raw-xcb-connection-1.0.1-LICENSE-APACHE tinyvec-1.11.0-LICENSE-MIT.md bytemuck_derive-1.10.2-LICENSE-ZLIB |
| tinyvec_macros | 0.1.1 | MIT OR Apache-2.0 OR Zlib | https://github.com/Soveu/tinyvec_macros | program | tinyvec_macros-0.1.1-LICENSE-APACHE.md tinyvec_macros-0.1.1-LICENSE-MIT.md tinyvec_macros-0.1.1-LICENSE-ZLIB.md |
| tokio | 1.52.3 | MIT | https://github.com/tokio-rs/tokio | program | tokio-stream-0.1.18-LICENSE |
| tokio-macros | 2.7.0 | MIT | https://github.com/tokio-rs/tokio | program | tokio-macros-2.7.0-LICENSE |
| tokio-rustls | 0.26.4 | MIT OR Apache-2.0 | https://github.com/rustls/tokio-rustls | program | tokio-rustls-0.26.4-LICENSE-APACHE tokio-rustls-0.26.4-LICENSE-MIT |
| tokio-stream | 0.1.18 | MIT | https://github.com/tokio-rs/tokio | program | tokio-stream-0.1.18-LICENSE |
| tokio-tungstenite | 0.29.0 | MIT | https://github.com/snapview/tokio-tungstenite | program | tokio-tungstenite-0.29.0-LICENSE |
| tokio-util | 0.7.18 | MIT | https://github.com/tokio-rs/tokio | program | tokio-stream-0.1.18-LICENSE |
| toml | 0.8.23 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml | program | anstream-1.0.0-LICENSE-APACHE anstream-1.0.0-LICENSE-MIT |
| toml_datetime | 0.6.11 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml | program | anstream-1.0.0-LICENSE-APACHE anstream-1.0.0-LICENSE-MIT |
| toml_datetime | 0.7.4+spec-1.0.0 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml | libgstmxl | kstring-2.0.2-LICENSE-APACHE kstring-2.0.2-LICENSE-MIT |
| toml_datetime | 1.1.1+spec-1.1.0 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml | program | anstream-1.0.0-LICENSE-APACHE anstream-1.0.0-LICENSE-MIT |
| toml_edit | 0.22.27 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml | program | anstream-1.0.0-LICENSE-APACHE anstream-1.0.0-LICENSE-MIT |
| toml_edit | 0.23.10+spec-1.0.0 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml | libgstmxl | kstring-2.0.2-LICENSE-APACHE kstring-2.0.2-LICENSE-MIT |
| toml_edit | 0.25.11+spec-1.1.0 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml | program | anstream-1.0.0-LICENSE-APACHE anstream-1.0.0-LICENSE-MIT |
| toml_parser | 1.0.5+spec-1.0.0 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml | libgstmxl | kstring-2.0.2-LICENSE-APACHE kstring-2.0.2-LICENSE-MIT |
| toml_parser | 1.1.2+spec-1.1.0 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml | program | anstream-1.0.0-LICENSE-APACHE anstream-1.0.0-LICENSE-MIT |
| toml_write | 0.1.2 | MIT OR Apache-2.0 | https://github.com/toml-rs/toml | program | anstream-1.0.0-LICENSE-APACHE anstream-1.0.0-LICENSE-MIT |
| tower | 0.5.3 | MIT | https://github.com/tower-rs/tower | program | tower-layer-0.3.3-LICENSE |
| tower-cookies | 0.11.0 | MIT | https://github.com/imbolc/tower-cookies | program | tower-cookies-0.11.0-LICENSE |
| tower-http | 0.6.11 | MIT | https://github.com/tower-rs/tower-http | program | tower-http-0.6.11-LICENSE |
| tower-http | 0.7.0 | MIT | https://github.com/tower-rs/tower-http | program | tower-http-0.6.11-LICENSE |
| tower-layer | 0.3.3 | MIT | https://github.com/tower-rs/tower | program | tower-layer-0.3.3-LICENSE |
| tower-service | 0.3.3 | MIT | https://github.com/tower-rs/tower | program | tower-layer-0.3.3-LICENSE |
| tower-sessions | 0.15.0 | MIT | https://github.com/maxcountryman/tower-sessions | program | tower-sessions-0.15.0-LICENSE |
| tower-sessions-core | 0.15.0 | MIT | https://github.com/maxcountryman/tower-sessions | program | no text in the crate |
| tower-sessions-memory-store | 0.15.0 | MIT | https://github.com/maxcountryman/tower-sessions | program | no text in the crate |
| tracing | 0.1.43 | MIT | https://github.com/tokio-rs/tracing | libgstmxl | tracing-attributes-0.1.31-LICENSE |
| tracing | 0.1.44 | MIT | https://github.com/tokio-rs/tracing | program | tracing-appender-0.2.5-LICENSE |
| tracing | 0.1.44 | MIT | https://github.com/tokio-rs/tracing | web UI | tracing-appender-0.2.5-LICENSE |
| tracing-appender | 0.2.5 | MIT | https://github.com/tokio-rs/tracing | program | tracing-appender-0.2.5-LICENSE |
| tracing-attributes | 0.1.31 | MIT | https://github.com/tokio-rs/tracing | libgstmxl | tracing-attributes-0.1.31-LICENSE |
| tracing-attributes | 0.1.31 | MIT | https://github.com/tokio-rs/tracing | program | tracing-appender-0.2.5-LICENSE |
| tracing-attributes | 0.1.31 | MIT | https://github.com/tokio-rs/tracing | web UI | tracing-appender-0.2.5-LICENSE |
| tracing-core | 0.1.35 | MIT | https://github.com/tokio-rs/tracing | libgstmxl | tracing-attributes-0.1.31-LICENSE |
| tracing-core | 0.1.36 | MIT | https://github.com/tokio-rs/tracing | program | tracing-appender-0.2.5-LICENSE |
| tracing-core | 0.1.36 | MIT | https://github.com/tokio-rs/tracing | web UI | tracing-appender-0.2.5-LICENSE |
| tracing-log | 0.2.0 | MIT | https://github.com/tokio-rs/tracing | libgstmxl | tracing-attributes-0.1.31-LICENSE |
| tracing-log | 0.2.0 | MIT | https://github.com/tokio-rs/tracing | program | tracing-appender-0.2.5-LICENSE |
| tracing-serde | 0.2.0 | MIT | https://github.com/tokio-rs/tracing | program | tracing-appender-0.2.5-LICENSE |
| tracing-subscriber | 0.3.22 | MIT | https://github.com/tokio-rs/tracing | libgstmxl | tracing-attributes-0.1.31-LICENSE |
| tracing-subscriber | 0.3.23 | MIT | https://github.com/tokio-rs/tracing | program | tracing-appender-0.2.5-LICENSE |
| tracing-subscriber | 0.3.23 | MIT | https://github.com/tokio-rs/tracing | web UI | tracing-appender-0.2.5-LICENSE |
| tracing-test | 0.2.5 | MIT | https://github.com/dbrgn/tracing-test | libgstmxl | itoa-1.0.15-LICENSE-APACHE tracing-test-macro-0.2.5-LICENSE-MIT |
| tracing-test-macro | 0.2.5 | MIT | https://github.com/dbrgn/tracing-test | libgstmxl | itoa-1.0.15-LICENSE-APACHE tracing-test-macro-0.2.5-LICENSE-MIT |
| tracing-wasm | 0.2.1 | MIT OR Apache-2.0 | https://github.com/storyai/tracing-wasm | web UI | ahash-0.8.12-LICENSE-APACHE tracing-wasm-0.2.1-LICENSE-MIT |
| transpose | 0.2.3 | MIT OR Apache-2.0 | https://github.com/ejmahler/transpose | program | transpose-0.2.3-LICENSE-APACHE transpose-0.2.3-LICENSE-MIT |
| try-lock | 0.2.5 | MIT | https://github.com/seanmonstar/try-lock | program | try-lock-0.2.5-LICENSE |
| tungstenite | 0.29.0 | MIT OR Apache-2.0 | https://github.com/snapview/tungstenite-rs | program | ahash-0.8.12-LICENSE-APACHE tungstenite-0.29.0-LICENSE-MIT |
| typeid | 1.0.3 | MIT OR Apache-2.0 | https://github.com/dtolnay/typeid | program | anyhow-1.0.102-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| typeid | 1.0.3 | MIT OR Apache-2.0 | https://github.com/dtolnay/typeid | web UI | anyhow-1.0.102-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT |
| type-map | 0.5.1 | MIT/Apache-2.0 | https://github.com/kardeiz/type-map | program | type-map-0.5.1-LICENSE-APACHE type-map-0.5.1-LICENSE-MIT |
| typenum | 1.20.0 | MIT OR Apache-2.0 | https://github.com/paholg/typenum | program | typenum-1.20.0-LICENSE typenum-1.20.0-LICENSE-APACHE typenum-1.20.0-LICENSE-MIT |
| uncased | 0.9.10 | MIT OR Apache-2.0 | https://github.com/SergioBenitez/uncased | program | anyhow-1.0.102-LICENSE-APACHE figment-0.10.19-LICENSE-MIT |
| unicase | 2.9.0 | MIT OR Apache-2.0 | https://github.com/seanmonstar/unicase | program | ahash-0.8.12-LICENSE-APACHE unicase-2.9.0-LICENSE-MIT |
| unicase | 2.9.0 | MIT OR Apache-2.0 | https://github.com/seanmonstar/unicase | web UI | ahash-0.8.12-LICENSE-APACHE unicase-2.9.0-LICENSE-MIT |
| unicode-bidi | 0.3.18 | MIT OR Apache-2.0 | https://github.com/servo/unicode-bidi | program | ahash-0.8.12-LICENSE-APACHE heck-0.5.0-LICENSE-MIT |
| unicode-ident | 1.0.22 | (MIT OR Apache-2.0) AND Unicode-3.0 | https://github.com/dtolnay/unicode-ident | libgstmxl | itoa-1.0.15-LICENSE-APACHE gstreamer-audio-sys-0.24.5-LICENSE unicode-ident-1.0.22-LICENSE-UNICODE |
| unicode-ident | 1.0.24 | (MIT OR Apache-2.0) AND Unicode-3.0 | https://github.com/dtolnay/unicode-ident | program | anyhow-1.0.102-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT unicode-ident-1.0.24-LICENSE-UNICODE |
| unicode-ident | 1.0.24 | (MIT OR Apache-2.0) AND Unicode-3.0 | https://github.com/dtolnay/unicode-ident | web UI | anyhow-1.0.102-LICENSE-APACHE adler2-2.0.1-LICENSE-MIT unicode-ident-1.0.24-LICENSE-UNICODE |
| unicode-normalization | 0.1.25 | MIT OR Apache-2.0 | https://github.com/unicode-rs/unicode-normalization | program | ahash-0.8.12-LICENSE-APACHE heck-0.5.0-LICENSE-MIT |
| unicode-properties | 0.1.4 | MIT/Apache-2.0 | https://github.com/unicode-rs/unicode-properties | program | ahash-0.8.12-LICENSE-APACHE heck-0.5.0-LICENSE-MIT |
| unicode-segmentation | 1.13.2 | MIT OR Apache-2.0 | https://github.com/unicode-rs/unicode-segmentation | program | ahash-0.8.12-LICENSE-APACHE heck-0.5.0-LICENSE-MIT |
| unicode-segmentation | 1.13.2 | MIT OR Apache-2.0 | https://github.com/unicode-rs/unicode-segmentation | web UI | ahash-0.8.12-LICENSE-APACHE heck-0.5.0-LICENSE-MIT |
| unicode-width | 0.2.2 | MIT OR Apache-2.0 | https://github.com/unicode-rs/unicode-width | program | ahash-0.8.12-LICENSE-APACHE heck-0.5.0-LICENSE-MIT |
| untrusted | 0.9.0 | ISC | https://github.com/briansmith/untrusted | program | untrusted-0.9.0-LICENSE.txt |
| url | 2.5.8 | MIT OR Apache-2.0 | https://github.com/servo/rust-url | program | ahash-0.8.12-LICENSE-APACHE idna-1.1.0-LICENSE-MIT |
| url | 2.5.8 | MIT OR Apache-2.0 | https://github.com/servo/rust-url | web UI | ahash-0.8.12-LICENSE-APACHE idna-1.1.0-LICENSE-MIT |
| urlencoding | 2.1.3 | MIT | https://github.com/kornelski/rust_urlencoding | program | urlencoding-2.1.3-LICENSE |
| urlencoding | 2.1.3 | MIT | https://github.com/kornelski/rust_urlencoding | web UI | urlencoding-2.1.3-LICENSE |
| utf8_iter | 1.0.4 | Apache-2.0 OR MIT | https://github.com/hsivonen/utf8_iter | program | as-raw-xcb-connection-1.0.1-LICENSE-APACHE encoding_rs-0.8.35-LICENSE-MIT |
| utf8_iter | 1.0.4 | Apache-2.0 OR MIT | https://github.com/hsivonen/utf8_iter | web UI | as-raw-xcb-connection-1.0.1-LICENSE-APACHE encoding_rs-0.8.35-LICENSE-MIT |
| utf8parse | 0.2.2 | Apache-2.0 OR MIT | https://github.com/alacritty/vte | program | anyhow-1.0.102-LICENSE-APACHE utf8parse-0.2.2-LICENSE-MIT |
| utoipa | 5.5.0 | MIT OR Apache-2.0 | https://github.com/juhaku/utoipa | program | utoipa-gen-5.5.0-LICENSE-APACHE utoipa-gen-5.5.0-LICENSE-MIT |
| utoipa-gen | 5.5.0 | MIT OR Apache-2.0 | https://github.com/juhaku/utoipa | program | utoipa-gen-5.5.0-LICENSE-APACHE utoipa-gen-5.5.0-LICENSE-MIT |
| utoipa-swagger-ui | 9.0.2 | MIT OR Apache-2.0 | https://github.com/juhaku/utoipa | program | utoipa-gen-5.5.0-LICENSE-APACHE utoipa-gen-5.5.0-LICENSE-MIT |
| uuid | 1.19.0 | Apache-2.0 OR MIT | https://github.com/uuid-rs/uuid | libgstmxl | bitflags-2.10.0-LICENSE-APACHE uuid-1.19.0-LICENSE-MIT |
| uuid | 1.23.4 | Apache-2.0 OR MIT | https://github.com/uuid-rs/uuid | program | ahash-0.8.12-LICENSE-APACHE uuid-1.23.4-LICENSE-MIT |
| uuid | 1.23.4 | Apache-2.0 OR MIT | https://github.com/uuid-rs/uuid | web UI | ahash-0.8.12-LICENSE-APACHE uuid-1.23.4-LICENSE-MIT |
| vello_common | 0.0.6 | Apache-2.0 OR MIT | https://github.com/linebender/vello | program | color-0.3.3-LICENSE-APACHE vello_common-0.0.6-LICENSE-MIT |
| vello_common | 0.0.6 | Apache-2.0 OR MIT | https://github.com/linebender/vello | web UI | color-0.3.3-LICENSE-APACHE vello_common-0.0.6-LICENSE-MIT |
| vello_cpu | 0.0.6 | Apache-2.0 OR MIT | https://github.com/linebender/vello | program | color-0.3.3-LICENSE-APACHE vello_common-0.0.6-LICENSE-MIT |
| vello_cpu | 0.0.6 | Apache-2.0 OR MIT | https://github.com/linebender/vello | web UI | color-0.3.3-LICENSE-APACHE vello_common-0.0.6-LICENSE-MIT |
| walkdir | 2.5.0 | Unlicense/MIT | https://github.com/BurntSushi/walkdir | program | aho-corasick-1.1.4-LICENSE-MIT aho-corasick-1.1.4-COPYING aho-corasick-1.1.4-UNLICENSE |
| want | 0.3.1 | MIT | https://github.com/seanmonstar/want | program | want-0.3.1-LICENSE |
| warp | 0.4.3 | MIT | https://github.com/seanmonstar/warp | program | warp-0.4.3-LICENSE |
| wasm-bindgen | 0.2.121 | MIT OR Apache-2.0 | https://github.com/wasm-bindgen/wasm-bindgen | web UI | ahash-0.8.12-LICENSE-APACHE cfg-if-1.0.4-LICENSE-MIT |
| wasm-bindgen-futures | 0.4.71 | MIT OR Apache-2.0 | https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/futures | web UI | ahash-0.8.12-LICENSE-APACHE cfg-if-1.0.4-LICENSE-MIT |
| wasm-bindgen-macro | 0.2.121 | MIT OR Apache-2.0 | https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/macro | web UI | ahash-0.8.12-LICENSE-APACHE cfg-if-1.0.4-LICENSE-MIT |
| wasm-bindgen-macro-support | 0.2.121 | MIT OR Apache-2.0 | https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/macro-support | web UI | ahash-0.8.12-LICENSE-APACHE cfg-if-1.0.4-LICENSE-MIT |
| wasm-bindgen-shared | 0.2.121 | MIT OR Apache-2.0 | https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/shared | web UI | ahash-0.8.12-LICENSE-APACHE cfg-if-1.0.4-LICENSE-MIT |
| wayland-backend | 0.3.15 | MIT | https://github.com/smithay/wayland-rs | program | wayland-backend-0.3.15-LICENSE.txt |
| wayland-client | 0.31.14 | MIT | https://github.com/smithay/wayland-rs | program | wayland-backend-0.3.15-LICENSE.txt |
| wayland-csd-frame | 0.3.0 | MIT | https://github.com/rust-windowing/wayland-csd-frame | program | cursor-icon-1.2.0-LICENSE-MIT |
| wayland-cursor | 0.31.14 | MIT | https://github.com/smithay/wayland-rs | program | wayland-backend-0.3.15-LICENSE.txt |
| wayland-protocols | 0.32.12 | MIT | https://github.com/smithay/wayland-rs | program | wayland-backend-0.3.15-LICENSE.txt |
| wayland-protocols-experimental | 20250721.0.1 | MIT | https://github.com/smithay/wayland-rs | program | wayland-backend-0.3.15-LICENSE.txt |
| wayland-protocols-misc | 0.3.12 | MIT | https://github.com/smithay/wayland-rs | program | wayland-backend-0.3.15-LICENSE.txt |
| wayland-protocols-plasma | 0.3.12 | MIT | https://github.com/smithay/wayland-rs | program | wayland-backend-0.3.15-LICENSE.txt |
| wayland-protocols-wlr | 0.3.12 | MIT | https://github.com/smithay/wayland-rs | program | wayland-backend-0.3.15-LICENSE.txt |
| wayland-scanner | 0.31.10 | MIT | https://github.com/smithay/wayland-rs | program | wayland-backend-0.3.15-LICENSE.txt |
| wayland-sys | 0.31.11 | MIT | https://github.com/smithay/wayland-rs | program | wayland-backend-0.3.15-LICENSE.txt |
| webbrowser | 1.2.1 | MIT OR Apache-2.0 | https://github.com/amodm/webbrowser-rs | program | webbrowser-1.2.1-LICENSE-APACHE webbrowser-1.2.1-LICENSE-MIT |
| webpki-roots | 0.26.11 | CDLA-Permissive-2.0 | https://github.com/rustls/webpki-roots | program | webpki-roots-0.26.11-LICENSE |
| webpki-roots | 1.0.7 | CDLA-Permissive-2.0 | https://github.com/rustls/webpki-roots | program | webpki-roots-0.26.11-LICENSE |
| web-sys | 0.3.98 | MIT OR Apache-2.0 | https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/web-sys | web UI | ahash-0.8.12-LICENSE-APACHE cfg-if-1.0.4-LICENSE-MIT |
| web-time | 1.1.0 | MIT OR Apache-2.0 | https://github.com/daxpedda/web-time | program | web-time-1.1.0-LICENSE-APACHE web-time-1.1.0-LICENSE-MIT |
| web-time | 1.1.0 | MIT OR Apache-2.0 | https://github.com/daxpedda/web-time | web UI | web-time-1.1.0-LICENSE-APACHE web-time-1.1.0-LICENSE-MIT |
| wgpu | 29.0.3 | MIT OR Apache-2.0 | https://github.com/gfx-rs/wgpu | program | color-0.3.3-LICENSE-APACHE naga-29.0.3-LICENSE.MIT |
| wgpu-core | 29.0.3 | MIT OR Apache-2.0 | https://github.com/gfx-rs/wgpu | program | color-0.3.3-LICENSE-APACHE naga-29.0.3-LICENSE.MIT |
| wgpu-core-deps-windows-linux-android | 29.0.3 | MIT OR Apache-2.0 | https://github.com/gfx-rs/wgpu | program | color-0.3.3-LICENSE-APACHE naga-29.0.3-LICENSE.MIT |
| wgpu-hal | 29.0.3 | MIT OR Apache-2.0 | https://github.com/gfx-rs/wgpu | program | color-0.3.3-LICENSE-APACHE naga-29.0.3-LICENSE.MIT |
| wgpu-naga-bridge | 29.0.3 | MIT OR Apache-2.0 | https://github.com/gfx-rs/wgpu | program | color-0.3.3-LICENSE-APACHE naga-29.0.3-LICENSE.MIT |
| wgpu-types | 29.0.3 | MIT OR Apache-2.0 | https://github.com/gfx-rs/wgpu | program | color-0.3.3-LICENSE-APACHE naga-29.0.3-LICENSE.MIT |
| whoami | 1.6.1 | Apache-2.0 OR BSL-1.0 OR MIT | https://github.com/ardaku/whoami | program | anyhow-1.0.102-LICENSE-APACHE ryu-1.0.23-LICENSE-BOOST color-0.3.3-LICENSE-MIT |
| winit | 0.30.13 | Apache-2.0 | https://github.com/rust-windowing/winit | program | dpi-0.1.2-LICENSE |
| winnow | 0.7.14 | MIT | https://github.com/winnow-rs/winnow | libgstmxl | winnow-0.7.14-LICENSE-MIT |
| winnow | 0.7.15 | MIT | https://github.com/winnow-rs/winnow | program | winnow-0.7.15-LICENSE-MIT |
| winnow | 1.0.3 | MIT | https://github.com/winnow-rs/winnow | program | winnow-0.7.15-LICENSE-MIT |
| wrapcenum-derive | 0.4.1 | MIT/Apache-2.0 | https://github.com/Cldfire/wrapcenum-derive | program | wrapcenum-derive-0.4.1-LICENSE-APACHE wrapcenum-derive-0.4.1-LICENSE-MIT |
| writeable | 0.6.3 | Unicode-3.0 | https://github.com/unicode-org/icu4x | program | icu_collections-2.2.0-LICENSE |
| writeable | 0.6.3 | Unicode-3.0 | https://github.com/unicode-org/icu4x | web UI | icu_collections-2.2.0-LICENSE |
| x11-dl | 2.21.0 | MIT | https://github.com/AltF02/x11-rs.git | program | adler2-2.0.1-LICENSE-MIT |
| x11rb | 0.13.2 | MIT OR Apache-2.0 | https://github.com/psychon/x11rb | program | as-raw-xcb-connection-1.0.1-LICENSE-APACHE x11rb-protocol-0.13.2-LICENSE-MIT |
| x11rb-protocol | 0.13.2 | MIT OR Apache-2.0 | https://github.com/psychon/x11rb | program | as-raw-xcb-connection-1.0.1-LICENSE-APACHE x11rb-protocol-0.13.2-LICENSE-MIT |
| xcursor | 0.3.10 | MIT | https://github.com/esposm03/xcursor-rs | program | xcursor-0.3.10-LICENSE |
| xkbcommon-dl | 0.4.2 | MIT | https://github.com/rust-windowing/xkbcommon-dl | program | xkbcommon-dl-0.4.2-LICENSE |
| xkeysym | 0.2.1 | MIT OR Apache-2.0 OR Zlib | https://github.com/notgull/xkeysym | program | xkeysym-0.2.1-LICENSE-APACHE xkeysym-0.2.1-LICENSE-MIT xkeysym-0.2.1-LICENSE-ZLIB |
| yansi | 1.0.1 | MIT OR Apache-2.0 | https://github.com/SergioBenitez/yansi | program | yansi-1.0.1-LICENSE-APACHE yansi-1.0.1-LICENSE-MIT |
| yoke | 0.8.2 | Unicode-3.0 | https://github.com/unicode-org/icu4x | program | icu_collections-2.2.0-LICENSE |
| yoke | 0.8.2 | Unicode-3.0 | https://github.com/unicode-org/icu4x | web UI | icu_collections-2.2.0-LICENSE |
| yoke-derive | 0.8.2 | Unicode-3.0 | https://github.com/unicode-org/icu4x | program | icu_collections-2.2.0-LICENSE |
| yoke-derive | 0.8.2 | Unicode-3.0 | https://github.com/unicode-org/icu4x | web UI | icu_collections-2.2.0-LICENSE |
| zbus | 5.15.0 | MIT | https://github.com/z-galaxy/zbus/ | program | zbus_macros-5.15.0-LICENSE |
| zbus-lockstep | 0.5.2 | MIT | https://github.com/luukvanderduim/zbus-lockstep | program | adler2-2.0.1-LICENSE-MIT |
| zbus-lockstep-macros | 0.5.2 | MIT | https://github.com/luukvanderduim/zbus-lockstep | program | adler2-2.0.1-LICENSE-MIT |
| zbus_macros | 5.15.0 | MIT | https://github.com/z-galaxy/zbus/ | program | zbus_macros-5.15.0-LICENSE |
| zbus_names | 4.3.2 | MIT | https://github.com/z-galaxy/zbus/ | program | zbus_macros-5.15.0-LICENSE |
| zbus_xml | 5.1.1 | MIT | https://github.com/z-galaxy/zbus/ | program | zbus_macros-5.15.0-LICENSE |
| zerocopy | 0.8.48 | BSD-2-Clause OR Apache-2.0 OR MIT | https://github.com/google/zerocopy | program | zerocopy-derive-0.8.48-LICENSE-APACHE zerocopy-derive-0.8.48-LICENSE-BSD zerocopy-derive-0.8.48-LICENSE-MIT |
| zerocopy | 0.8.48 | BSD-2-Clause OR Apache-2.0 OR MIT | https://github.com/google/zerocopy | web UI | zerocopy-derive-0.8.48-LICENSE-APACHE zerocopy-derive-0.8.48-LICENSE-BSD zerocopy-derive-0.8.48-LICENSE-MIT |
| zerocopy-derive | 0.8.48 | BSD-2-Clause OR Apache-2.0 OR MIT | https://github.com/google/zerocopy | program | zerocopy-derive-0.8.48-LICENSE-APACHE zerocopy-derive-0.8.48-LICENSE-BSD zerocopy-derive-0.8.48-LICENSE-MIT |
| zerofrom | 0.1.8 | Unicode-3.0 | https://github.com/unicode-org/icu4x | program | icu_collections-2.2.0-LICENSE |
| zerofrom | 0.1.8 | Unicode-3.0 | https://github.com/unicode-org/icu4x | web UI | icu_collections-2.2.0-LICENSE |
| zerofrom-derive | 0.1.7 | Unicode-3.0 | https://github.com/unicode-org/icu4x | program | icu_collections-2.2.0-LICENSE |
| zerofrom-derive | 0.1.7 | Unicode-3.0 | https://github.com/unicode-org/icu4x | web UI | icu_collections-2.2.0-LICENSE |
| zeroize | 1.8.2 | Apache-2.0 OR MIT | https://github.com/RustCrypto/utils | program | as-raw-xcb-connection-1.0.1-LICENSE-APACHE zeroize-1.8.2-LICENSE-MIT |
| zerotrie | 0.2.4 | Unicode-3.0 | https://github.com/unicode-org/icu4x | program | icu_collections-2.2.0-LICENSE |
| zerotrie | 0.2.4 | Unicode-3.0 | https://github.com/unicode-org/icu4x | web UI | icu_collections-2.2.0-LICENSE |
| zerovec | 0.11.6 | Unicode-3.0 | https://github.com/unicode-org/icu4x | program | icu_collections-2.2.0-LICENSE |
| zerovec | 0.11.6 | Unicode-3.0 | https://github.com/unicode-org/icu4x | web UI | icu_collections-2.2.0-LICENSE |
| zerovec-derive | 0.11.3 | Unicode-3.0 | https://github.com/unicode-org/icu4x | program | icu_collections-2.2.0-LICENSE |
| zerovec-derive | 0.11.3 | Unicode-3.0 | https://github.com/unicode-org/icu4x | web UI | icu_collections-2.2.0-LICENSE |
| zmij | 1.0.21 | MIT | https://github.com/dtolnay/zmij | program | adler2-2.0.1-LICENSE-MIT |
| zmij | 1.0.21 | MIT | https://github.com/dtolnay/zmij | web UI | adler2-2.0.1-LICENSE-MIT |
| zune-core | 0.5.1 | MIT OR Apache-2.0 OR Zlib | https://github.com/etemesi254/zune-image | program | atomic_refcell-0.1.14-LICENSE.APACHE zune-core-0.5.1-LICENSE-MIT zune-core-0.5.1-LICENSE-ZLIB |
| zune-core | 0.5.1 | MIT OR Apache-2.0 OR Zlib | https://github.com/etemesi254/zune-image | web UI | atomic_refcell-0.1.14-LICENSE.APACHE zune-core-0.5.1-LICENSE-MIT zune-core-0.5.1-LICENSE-ZLIB |
| zune-jpeg | 0.5.15 | MIT OR Apache-2.0 OR Zlib | https://github.com/etemesi254/zune-image/tree/dev/crates/zune-jpeg | program | atomic_refcell-0.1.14-LICENSE.APACHE zune-core-0.5.1-LICENSE-MIT zune-core-0.5.1-LICENSE-ZLIB |
| zune-jpeg | 0.5.15 | MIT OR Apache-2.0 OR Zlib | https://github.com/etemesi254/zune-image/tree/dev/crates/zune-jpeg | web UI | atomic_refcell-0.1.14-LICENSE.APACHE zune-core-0.5.1-LICENSE-MIT zune-core-0.5.1-LICENSE-ZLIB |
| zvariant | 5.11.0 | MIT | https://github.com/z-galaxy/zbus/ | program | zbus_macros-5.15.0-LICENSE |
| zvariant_derive | 5.11.0 | MIT | https://github.com/z-galaxy/zbus/ | program | zbus_macros-5.15.0-LICENSE |
| zvariant_utils | 3.3.1 | MIT | https://github.com/z-galaxy/zbus/ | program | adler2-2.0.1-LICENSE-MIT |
