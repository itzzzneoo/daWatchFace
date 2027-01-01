# Third-party notices for daWatchFace 1.1.0

This file is the consolidated third-party notice file for daWatchFace 1.1.0.
It ships with the source tree, is distributed alongside the release
executables, and is the single notice file referenced by `README.md`.

It covers:

- the fonts bundled or embedded by the application;
- all 515 external registry packages recorded in `Cargo.lock` (the four
  first-party `dawatchface-*` workspace crates are not third-party works);
- additional third-party notices supplied with dependency sources, reproduced
  verbatim in the Additional third-party notices section;
- the full licence texts in Appendix A.

The release executables link a subset of these crates on each platform;
Windows builds use `native-tls`/SChannel while Linux builds use `rustls`
with `aws-lc-rs` and `webpki-roots`. Every external package in `Cargo.lock`,
including test-only and other-platform packages, is listed here for
completeness. The "Elected licence" for each crate is the GPLv3-compatible
option chosen from its declared licence expression. Fonts remain separate
assets under the font licences reproduced in Appendix A, which permit
bundling and embedding with software.

## Bundled fonts

### Google Sans Regular, Medium and Bold

- Files: `assets/fonts/GoogleSans-Regular.ttf`,
  `assets/fonts/GoogleSans-Medium.ttf`, and
  `assets/fonts/GoogleSans-Bold.ttf`. They are compiled into `daWatchFace.exe`
  and are also present in the source tree.
- Source: official Google Sans v14.000 release,
  https://github.com/googlefonts/googlesans/releases/tag/v14.000
- Copyright: Copyright 2025 The Google Sans Project Authors
  (https://github.com/googlefonts/googlesans).
- Licence: SIL Open Font License, Version 1.1.
- Trademark notice from the fonts: "Google" and "Google Sans" are trademarks
  of Google LLC.
- The full licence text is shipped verbatim as `assets/fonts/OFL.txt`, is
  included in release distributions as `licences/OFL-GoogleSans.txt`, and
  is reproduced in Appendix A.

Glyph masks displayed by the application are rasterised at runtime from these
fonts. Google Sans is bundled as a font asset under the OFL and is not
relicensed as source code.

### Fonts embedded by the `epaint_default_fonts` crate

`epaint_default_fonts` 0.38.1 is licensed under the crate expression
`(MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0`. This distribution
elects MIT for the crate code together with OFL-1.1 and Ubuntu Font Licence
1.0 for its font assets. The current eframe feature set enables the
crate's `default` feature only, so the fonts compiled into the executable are:

- **Hack Regular** (`Hack-Regular.ttf`): Copyright 2018 Source Foundry
  Authors, under the MIT License; the work in the DejaVu project was
  committed to the public domain; Bitstream Vera Sans Mono is Copyright 2003
  Bitstream Inc. and licensed under the Bitstream Vera License. The complete
  bundled notice is reproduced in Appendix A.
- **Ubuntu Light** (`Ubuntu-Light.ttf`): Copyright 2011 Canonical Ltd.,
  licensed under the Ubuntu Font Licence 1.0. The complete licence text is
  reproduced in Appendix A.
- **egui-icons** (`egui-icons.ttf`): a five-glyph subset of
  `emoji-icon-font.ttf` (https://github.com/jslegers/emoji-icon-font),
  Copyright (c) 2014 John Slegers, under the MIT License. The subset notice
  and the full MIT licence text are reproduced in Appendix A.

The crate also contains Noto Emoji Regular and the full emoji-icon-font,
but `monochrome_emoji_fonts` is not enabled, so those two font files are not
embedded in the current executables. Noto Emoji is Copyright 2013 Google
Inc. and is supplied by the crate under SIL OFL 1.1; the OFL-1.1 text is
reproduced in Appendix A.

The OFL-1.1 text in Appendix A is the text shipped as `assets/fonts/OFL.txt`
with the Google Sans copyright notice. The `epaint_default_fonts` copy of
`fonts/OFL.txt` contains the same SIL OFL 1.1 terms and the preamble "This
Font Software is licensed under the SIL Open Font License, Version 1.1."

### User-imported fonts

Fonts imported by a user into a project are copied into that project's
`assets` folder. They are not part of the daWatchFace source tree or release
executables, and remain the user's responsibility to license.

## Rust crates

The table lists all 515 external crates from `Cargo.lock`, including
test-only and other-platform crates. "Elected" is the GPLv3-compatible
licence chosen from the package's declared SPDX expression; full licence
texts are in Appendix A. Copyright and author notices are taken from each
package's metadata and licence files; the crate link points to its source
repository. "Notices" refers to the verbatim additional notice numbers in
the next section.

| Crate | Elected licence (declared expression) | Copyright and authors | Notices |
| --- | --- | --- | --- |
| [`ab_glyph` 0.2.33](https://github.com/alexheretic/ab-glyph) | Apache-2.0 | Authors: Alex Butler &lt;alexheretic@gmail.com&gt; | - |
| [`ab_glyph_rasterizer` 0.1.10](https://github.com/alexheretic/ab-glyph) | Apache-2.0 | Authors: Alex Butler &lt;alexheretic@gmail.com&gt; | - |
| [`accesskit` 0.25.2](https://github.com/AccessKit/accesskit) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: The AccessKit contributors | - |
| [`accesskit_atspi_common` 0.21.2](https://github.com/AccessKit/accesskit) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: The AccessKit contributors | - |
| [`accesskit_consumer` 0.39.3](https://github.com/AccessKit/accesskit) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: The AccessKit contributors | - |
| [`accesskit_ios` 0.3.0](https://github.com/AccessKit/accesskit) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: The AccessKit contributors | - |
| [`accesskit_macos` 0.27.3](https://github.com/AccessKit/accesskit) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: The AccessKit contributors | - |
| [`accesskit_unix` 0.24.2](https://github.com/AccessKit/accesskit) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: The AccessKit contributors | - |
| [`accesskit_windows` 0.35.3](https://github.com/AccessKit/accesskit) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: The AccessKit contributors | - |
| [`accesskit_winit` 0.34.3](https://github.com/AccessKit/accesskit) | Apache-2.0 | Authors: The AccessKit contributors | - |
| [`adler2` 2.0.1](https://github.com/oyvindln/adler2) | MIT<br>declared: `0BSD OR MIT OR Apache-2.0` | Copyright: Copyright (C) Jonas Schievink &lt;jonasschievink@gmail.com&gt;<br>Authors: Jonas Schievink &lt;jonasschievink@gmail.com&gt;; oyvindln &lt;oyvindln@users.noreply.github.com&gt; | - |
| [`ahash` 0.8.17](https://github.com/tkaitchuck/ahash) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2018 Tom Kaitchuck<br>Authors: Tom Kaitchuck &lt;Tom.Kaitchuck@gmail.com&gt; | - |
| [`aho-corasick` 1.1.5](https://github.com/BurntSushi/aho-corasick) | MIT<br>declared: `Unlicense OR MIT` | Copyright: Copyright (c) 2015 Andrew Gallant<br>Authors: Andrew Gallant &lt;jamslam@gmail.com&gt; | N1 |
| [`allocator-api2` 0.2.22](https://github.com/zakarumych/allocator-api2) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: Zakarum &lt;zaq.dev@icloud.com&gt; | - |
| [`android-activity` 0.6.1](https://github.com/rust-mobile/android-activity) | MIT<br>declared: `MIT OR Apache-2.0` | Authors and contributors of the package (not separately declared in its packaged files). | N2 |
| [`android-properties` 0.2.2](https://github.com/miklelappo/android-properties) | MIT | Copyright: Copyright (c) 2020 Mikhail Lappo<br>Authors: Mikhail Lappo &lt;mikhail.lappo@esrlabs.com&gt; | - |
| [`android_system_properties` 0.1.7](https://github.com/nical/android_system_properties) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright 2016 Nicolas Silva; Copyright (c) 2013 Nicolas Silva<br>Authors: Nicolas Silva &lt;nical@fastmail.com&gt; | N3 |
| [`anstream` 1.0.1](https://github.com/rust-cli/anstyle.git) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Individual contributors | - |
| [`anstyle` 1.0.15](https://github.com/rust-cli/anstyle.git) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Individual contributors | - |
| [`anstyle-parse` 1.0.1](https://github.com/rust-cli/anstyle.git) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Individual contributors | - |
| [`anstyle-query` 1.1.6](https://github.com/rust-cli/anstyle.git) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Individual contributors | - |
| [`anstyle-wincon` 3.0.12](https://github.com/rust-cli/anstyle.git) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Individual contributors | - |
| [`anyhow` 1.0.105](https://github.com/dtolnay/anyhow) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: David Tolnay &lt;dtolnay@gmail.com&gt; | - |
| [`arboard` 3.7.0](https://github.com/1Password/arboard) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2022 The Arboard contributors | - |
| [`arrayref` 0.3.9](https://github.com/droundy/arrayref) | BSD-2-Clause | Copyright: Copyright (c) 2015 David Roundy &lt;roundyd@physics.oregonstate.edu&gt;<br>Authors: David Roundy &lt;roundyd@physics.oregonstate.edu&gt; | - |
| [`arrayvec` 0.7.9](https://github.com/bluss/arrayvec) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Ulrik Sverdrup "bluss" 2015-2023<br>Authors: bluss | - |
| [`as-raw-xcb-connection` 1.0.1](https://github.com/psychon/as-raw-xcb-connection) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright 2019 as-raw-xcb-connection Contributers | - |
| [`ash` 0.38.0+1.3.281](https://github.com/ash-rs/ash) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2016 ASH<br>Authors: Maik Klein &lt;maikklein@googlemail.com&gt;; Benjamin Saunders &lt;ben.e.saunders@gmail.com&gt;; Marijn Suijten &lt;marijn@traverseresearch.nl&gt; | - |
| [`async-broadcast` 0.7.2](https://github.com/smol-rs/async-broadcast) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2020 Yoshua Wuyts<br>Authors: Stjepan Glavina &lt;stjepang@gmail.com&gt;; Yoshua Wuyts &lt;yoshuawuyts@gmail.com&gt;; Zeeshan Ali Khan &lt;zeeshanak@gnome.org&gt; | - |
| [`async-channel` 2.5.0](https://github.com/smol-rs/async-channel) | MIT<br>declared: `Apache-2.0 OR MIT` | Authors: Stjepan Glavina &lt;stjepang@gmail.com&gt; | - |
| [`async-executor` 1.14.1](https://github.com/smol-rs/async-executor) | MIT<br>declared: `Apache-2.0 OR MIT` | Authors: Stjepan Glavina &lt;stjepang@gmail.com&gt;; John Nunley &lt;dev@notgull.net&gt; | - |
| [`async-io` 2.7.0](https://github.com/smol-rs/async-io) | MIT<br>declared: `Apache-2.0 OR MIT` | Authors: Stjepan Glavina &lt;stjepang@gmail.com&gt; | - |
| [`async-lock` 3.5.0](https://github.com/smol-rs/async-lock) | MIT<br>declared: `Apache-2.0 OR MIT` | Authors: Stjepan Glavina &lt;stjepang@gmail.com&gt; | - |
| [`async-process` 2.6.0](https://github.com/smol-rs/async-process) | MIT<br>declared: `Apache-2.0 OR MIT` | Authors: Stjepan Glavina &lt;stjepang@gmail.com&gt; | - |
| [`async-recursion` 1.2.0](https://github.com/dcchut/async-recursion) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: Robert Usher &lt;266585+dcchut@users.noreply.github.com&gt; | - |
| [`async-signal` 0.2.15](https://github.com/smol-rs/async-signal) | MIT<br>declared: `Apache-2.0 OR MIT` | Authors: John Nunley &lt;dev@notgull.net&gt; | - |
| [`async-task` 4.8.0](https://github.com/smol-rs/async-task) | MIT<br>declared: `Apache-2.0 OR MIT` | Authors: Stjepan Glavina &lt;stjepang@gmail.com&gt; | - |
| [`async-trait` 0.1.92](https://github.com/dtolnay/async-trait) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: David Tolnay &lt;dtolnay@gmail.com&gt; | - |
| [`atomic-waker` 1.1.2](https://github.com/smol-rs/atomic-waker) | MIT<br>declared: `Apache-2.0 OR MIT` | Copyright: Copyright (c) 2016 Alex Crichton; Copyright (c) 2017 The Tokio Authors<br>Authors: Stjepan Glavina &lt;stjepang@gmail.com&gt;; Contributors to futures-rs | N4 |
| [`atspi` 0.29.0](https://github.com/odilia-app/atspi) | MIT<br>declared: `Apache-2.0 OR MIT` | Copyright: Copyright (c) 2022 Tait Hoyem &lt;tait@tait.tech&gt;<br>Authors: Alberto Tirla &lt;albertotirla@gmail.com&gt;; DataTriny &lt;datatriny@gmail.com&gt;; Luuk van der Duim &lt;luukvanderduim@gmail.com&gt;; Michael Connor Buchan &lt;mikey@blindcomputing.org&gt;; Tait Hoyem &lt;tait@tait.tech&gt; | - |
| [`atspi-common` 0.13.0](https://github.com/odilia-app/atspi) | MIT<br>declared: `Apache-2.0 OR MIT` | Copyright: Copyright (c) 2022 Tait Hoyem &lt;tait@tait.tech&gt; | - |
| [`atspi-proxies` 0.13.0](https://github.com/odilia-app/atspi) | MIT<br>declared: `Apache-2.0 OR MIT` | Copyright: Copyright (c) 2022 Tait Hoyem &lt;tait@tait.tech&gt; | - |
| [`autocfg` 1.5.2](https://github.com/cuviper/autocfg) | MIT<br>declared: `Apache-2.0 OR MIT` | Copyright: Copyright (c) 2018 Josh Stone<br>Authors: Josh Stone &lt;cuviper@gmail.com&gt; | - |
| [`aws-lc-rs` 1.20.0](https://github.com/aws/aws-lc-rs) | ISC<br>declared: `ISC AND (Apache-2.0 OR ISC)` | Copyright: Copyright Amazon.com, Inc. or its affiliates.<br>Authors: AWS-LibCrypto | - |
| [`aws-lc-sys` 0.48.0](https://github.com/aws/aws-lc-rs) | Apache-2.0, BSD-3-Clause, ISC, MIT<br>declared: `ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0)` | Copyright: Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.; Copyright (c) 2014-2024 Google Inc.; Brian Smith (Copyright 2016); Robert Nagy (Copyright 2022); Arm Ltd (Copyright 2020); Copyright (c) 2025-2026 Google Inc.; Copyright (c) 1998-2011 The OpenSSL Project. All rights reserved.; Copyright (c) 1995-1998 Eric Young (eay@cryptsoft.com). All rights reserved.; Sun Microsystems, Inc. (Copyright 2002); Nokia (Copyright 2005); Intel Corporation (Copyright 2012-2021); Copyright (c) The mlkem-native project authors.; Copyright (c) The mldsa-native project authors.; Copyright (c) 2015-2020 the fiat-crypto authors.; Copyright (C) 2017 - 2025, Stephan Mueller &lt;smueller@chronox.de&gt;.; Copyright 2008 Google Inc.; Copyright (c) The Go Authors. All rights reserved.<br>Authors: AWS-LC | N30, N31 |
| [`base64` 0.23.1](https://github.com/marshallpierce/rust-base64) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2025 Alice Maz, Marshall Pierce<br>Authors: Marshall Pierce &lt;marshall@mpierce.org&gt; | - |
| [`base64ct` 1.8.3](https://github.com/RustCrypto/formats) | MIT<br>declared: `Apache-2.0 OR MIT` | Copyright: Copyright (c) 2014 Steve "Sc00bz" Thomas (steve at tobtu dot com); Copyright (c) 2021-2025 The RustCrypto Project Developers<br>Authors: RustCrypto Developers | - |
| [`bit-set` 0.10.0](https://github.com/contain-rs/bit-set) | MIT<br>declared: `Apache-2.0 OR MIT` | Copyright: Copyright (c) 2026 The Rust Project Developers<br>Authors: Alexis Beingessner &lt;a.beingessner@gmail.com&gt; | - |
| [`bit-set` 0.11.1](https://github.com/contain-rs/bit-vec) | MIT<br>declared: `Apache-2.0 OR MIT` | Copyright: Copyright (c) 2023 The Rust Project Developers<br>Authors: Alexis Beingessner &lt;a.beingessner@gmail.com&gt; | - |
| [`bit-vec` 0.10.2](https://github.com/contain-rs/bit-vec) | MIT<br>declared: `Apache-2.0 OR MIT` | Copyright: Copyright (c) 2023 The Rust Project Developers<br>Authors: Alexis Beingessner &lt;a.beingessner@gmail.com&gt; | - |
| [`bit-vec` 0.9.1](https://github.com/contain-rs/bit-vec) | MIT<br>declared: `Apache-2.0 OR MIT` | Copyright: Copyright (c) 2023 The Rust Project Developers<br>Authors: Alexis Beingessner &lt;a.beingessner@gmail.com&gt; | - |
| [`bitflags` 1.3.2](https://github.com/bitflags/bitflags) | MIT<br>declared: `MIT/Apache-2.0` | Copyright: Copyright (c) 2014 The Rust Project Developers<br>Authors: The Rust Project Developers | - |
| [`bitflags` 2.13.2](https://github.com/bitflags/bitflags) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2014 The Rust Project Developers<br>Authors: The Rust Project Developers | - |
| [`block-buffer` 0.12.3](https://github.com/RustCrypto/utils) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2018-2025 The RustCrypto Project Developers<br>Authors: RustCrypto Developers | - |
| [`block2` 0.5.1](https://github.com/madsmtm/objc2) | MIT | Authors: Steven Sheldon; Mads Marquart &lt;mads@marquart.dk&gt; | - |
| [`block2` 0.6.2](https://github.com/madsmtm/objc2) | MIT | Authors: Mads Marquart &lt;mads@marquart.dk&gt; | - |
| [`blocking` 1.7.0](https://github.com/smol-rs/blocking) | MIT<br>declared: `Apache-2.0 OR MIT` | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`borsh` 1.9.0](https://github.com/near/borsh-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: Near Inc &lt;hello@near.org&gt; | - |
| [`borsh-derive` 1.9.0](https://github.com/near/borsh-rs) | Apache-2.0 | Authors: Near Inc &lt;hello@nearprotocol.com&gt; | - |
| [`bumpalo` 3.20.4](https://github.com/fitzgen/bumpalo) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2019 Nick Fitzgerald<br>Authors: Nick Fitzgerald &lt;fitzgen@gmail.com&gt; | - |
| [`bytemuck` 1.25.2](https://github.com/Lokathor/bytemuck) | MIT<br>declared: `Zlib OR Apache-2.0 OR MIT` | Copyright: Copyright (c) 2019 Daniel "Lokathor" Gee.<br>Authors: Lokathor &lt;zefria@gmail.com&gt; | - |
| [`bytemuck_derive` 1.12.1](https://github.com/Lokathor/bytemuck) | MIT<br>declared: `Zlib OR Apache-2.0 OR MIT` | Copyright: Copyright (c) 2019 Daniel "Lokathor" Gee.<br>Authors: Lokathor &lt;zefria@gmail.com&gt; | - |
| [`byteorder-lite` 0.1.0](https://github.com/image-rs/byteorder-lite) | MIT<br>declared: `Unlicense OR MIT` | Copyright: Copyright (c) 2015 Andrew Gallant | - |
| [`bytes` 1.12.2](https://github.com/tokio-rs/bytes) | MIT | Copyright: Copyright (c) 2018 Carl Lerche<br>Authors: Carl Lerche &lt;me@carllerche.com&gt;; Sean McArthur &lt;sean@seanmonstar.com&gt; | - |
| [`calloop` 0.13.0](https://github.com/Smithay/calloop) | MIT | Copyright: Copyright (c) 2018 Victor Berger<br>Authors: Elinor Berger &lt;elinor@safaradeg.net&gt; | - |
| [`calloop` 0.14.4](https://github.com/Smithay/calloop) | MIT | Copyright: Copyright (c) 2018 Victor Berger<br>Authors: Elinor Berger &lt;elinor@safaradeg.net&gt; | - |
| [`calloop-wayland-source` 0.3.0](https://github.com/smithay/calloop-wayland-source) | MIT | Copyright: Copyright (c) 2023 Kirill Chibisov<br>Authors: Kirill Chibisov &lt;contact@kchibisov.com&gt; | - |
| [`calloop-wayland-source` 0.4.2](https://github.com/smithay/calloop-wayland-source) | MIT | Copyright: Copyright (c) 2023 Kirill Chibisov<br>Authors: Kirill Chibisov &lt;contact@kchibisov.com&gt; | - |
| [`cc` 1.15.0](https://github.com/rust-lang/cc-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2014 Alex Crichton | - |
| [`cfg-if` 1.0.5](https://github.com/rust-lang/cfg-if) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2014 Alex Crichton<br>Authors: Alex Crichton &lt;alex@alexcrichton.com&gt; | - |
| [`cfg_aliases` 0.2.2](https://github.com/katharostech/cfg_aliases) | MIT | Copyright: Copyright (c) 2020 Katharos Technology<br>Authors: Zicklag &lt;zicklag@katharostech.com&gt; | N5 |
| [`cgl` 0.3.2](https://github.com/servo/cgl-rs) | MIT<br>declared: `MIT / Apache-2.0` | Copyright: Copyright (c) 2012-2013 Mozilla Foundation<br>Authors: The Servo Project Developers | N6 |
| [`chacha20` 0.10.2](https://github.com/RustCrypto/stream-ciphers) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2019-2026 The RustCrypto Project Developers<br>Authors: RustCrypto Developers | - |
| [`chrono` 0.4.46](https://github.com/chronotope/chrono) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2014--2026, Kang Seonghoon and contributors.; Copyright (c) 2014, Kang Seonghoon. | N7 |
| [`clipboard-win` 5.5.0](https://github.com/DoumanAsh/clipboard-win) | BSL-1.0 | Authors: Douman &lt;douman@gmx.se&gt; | - |
| [`cmake` 0.1.58](https://github.com/rust-lang/cmake-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2014 Alex Crichton<br>Authors: Alex Crichton &lt;alex@alexcrichton.com&gt; | - |
| [`codespan-reporting` 0.13.1](https://github.com/brendanzab/codespan) | Apache-2.0 | Authors: Brendan Zabarauskas &lt;bjzaba@yahoo.com.au&gt; | - |
| [`color` 0.3.3](https://github.com/linebender/color) | MIT<br>declared: `Apache-2.0 OR MIT` | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`colorchoice` 1.0.6](https://github.com/rust-cli/anstyle.git) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Individual contributors | - |
| [`concurrent-queue` 2.5.0](https://github.com/smol-rs/concurrent-queue) | MIT<br>declared: `Apache-2.0 OR MIT` | Authors: Stjepan Glavina &lt;stjepang@gmail.com&gt;; Taiki Endo &lt;te316e89@gmail.com&gt;; John Nunley &lt;dev@notgull.net&gt; | - |
| [`const-oid` 0.10.3](https://github.com/RustCrypto/formats) | MIT<br>declared: `Apache-2.0 OR MIT` | Copyright: Copyright (c) 2020-2026 The RustCrypto Project Developers<br>Authors: RustCrypto Developers | - |
| [`core-foundation` 0.10.1](https://github.com/servo/core-foundation-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2012-2013 Mozilla Foundation<br>Authors: The Servo Project Developers | - |
| [`core-foundation` 0.9.4](https://github.com/servo/core-foundation-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2012-2013 Mozilla Foundation<br>Authors: The Servo Project Developers | - |
| [`core-foundation-sys` 0.8.7](https://github.com/servo/core-foundation-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2012-2013 Mozilla Foundation<br>Authors: The Servo Project Developers | - |
| [`core-graphics` 0.23.2](https://github.com/servo/core-foundation-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2012-2013 Mozilla Foundation<br>Authors: The Servo Project Developers | N8 |
| [`core-graphics-types` 0.1.3](https://github.com/servo/core-foundation-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2012-2013 Mozilla Foundation<br>Authors: The Servo Project Developers | - |
| [`core_detect` 1.0.0](https://github.com/thomcc/core_detect) | MIT<br>declared: `MIT/Apache-2.0` | Copyright: Copyright (c) 2017-2020 The Rust Project Developers<br>Authors: Thom Chiovoloni &lt;chiovolonit@gmail.com&gt; | - |
| [`cpufeatures` 0.3.2](https://github.com/RustCrypto/utils) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2020-2026 The RustCrypto Project Developers<br>Authors: RustCrypto Developers | - |
| [`crc32fast` 1.5.6](https://github.com/srijs/rust-crc32fast) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2018 Sam Rijs, Alex Crichton and contributors<br>Authors: Sam Rijs &lt;srijs@airpost.net&gt;; Alex Crichton &lt;alex@alexcrichton.com&gt; | - |
| [`crossbeam-utils` 0.8.23](https://github.com/crossbeam-rs/crossbeam) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2019 The Crossbeam Project Developers | - |
| [`crunchy` 0.2.4](https://github.com/eira-fransham/crunchy) | MIT | Copyright: Copyright 2017-2023 Eira Fransham.<br>Authors: Eira Fransham &lt;jackefransham@gmail.com&gt; | - |
| [`crypto-common` 0.2.2](https://github.com/RustCrypto/traits) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2021-2026 RustCrypto Developers<br>Authors: RustCrypto Developers | - |
| [`cursor-icon` 1.2.0](https://github.com/rust-windowing/cursor-icon) | MIT<br>declared: `MIT OR Apache-2.0 OR Zlib` | Copyright: Copyright (c) 2023 Kirill Chibisov<br>Authors: Kirill Chibisov &lt;contact@kchibisov.com&gt; | - |
| [`der` 0.8.3](https://github.com/RustCrypto/formats) | MIT<br>declared: `Apache-2.0 OR MIT` | Copyright: Copyright (c) 2020-2026 The RustCrypto Project Developers<br>Authors: RustCrypto Developers | - |
| [`digest` 0.11.3](https://github.com/RustCrypto/traits) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2017-2025 RustCrypto Developers; Copyright (c) 2017 Artyom Pavlov<br>Authors: RustCrypto Developers | - |
| [`directories` 6.0.0](https://github.com/soc/directories-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2018 directories-rs contributors<br>Authors: Simon Ochsenreither &lt;simon@ochsenreither.de&gt; | - |
| [`dirs-sys` 0.5.0](https://github.com/dirs-dev/dirs-sys-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2018-2019 dirs-rs contributors<br>Authors: Simon Ochsenreither &lt;simon@ochsenreither.de&gt; | - |
| [`dispatch` 0.2.0](http://github.com/SSheldon/rust-dispatch) | MIT | Authors: Steven Sheldon | - |
| [`dispatch2` 0.3.1](https://github.com/madsmtm/objc2) | MIT<br>declared: `Zlib OR Apache-2.0 OR MIT` | Authors: Mads Marquart &lt;mads@marquart.dk&gt;; Mary &lt;mary@mary.zone&gt; | - |
| [`displaydoc` 0.2.7](https://github.com/yaahc/displaydoc) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: Jane Lusby &lt;jlusby@yaah.dev&gt; | - |
| [`dlib` 0.5.3](https://github.com/elinorbgr/dlib) | MIT | Copyright: Copyright (c) 2015 Victor Berger<br>Authors: Elinor Berger &lt;elinor@safaradeg.net&gt; | - |
| [`document-features` 0.2.12](https://github.com/slint-ui/document-features) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2020 Olivier Goffart &lt;ogoffart@sixtyfps.io&gt;<br>Authors: Slint Developers &lt;info@slint.dev&gt; | - |
| [`downcast-rs` 1.2.1](https://github.com/marcianx/downcast-rs) | MIT<br>declared: `MIT/Apache-2.0` | Copyright: Copyright (c) 2020 Ashish Myles and contributors<br>Authors: Ashish Myles &lt;marcianx@gmail.com&gt;; Runji Wang &lt;wangrunji0408@163.com&gt; | - |
| [`dpi` 0.1.2](https://github.com/rust-windowing/winit) | Apache-2.0, MIT<br>declared: `Apache-2.0 AND MIT` | Copyright: Copyright (c) 2018 Jorge Aparicio; Copyright © 2005-2020 Rich Felker, et al.; Copyright © 1993,2004 Sun Microsystems or; Copyright © 2003-2011 David Schultz or; Copyright © 2003-2009 Steven G. Kargl or; Copyright © 2003-2009 Bruce D. Evans or; Copyright © 2008 Stephen L. Moshier or; Copyright © 2017-2018 Arm Limited | N9 |
| [`dunce` 1.0.5](https://gitlab.com/kornelski/dunce) | Apache-2.0<br>declared: `CC0-1.0 OR MIT-0 OR Apache-2.0` | Authors: Kornel &lt;kornel@geekhood.net&gt; | N32 |
| [`ecolor` 0.38.1](https://github.com/emilk/egui) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: Emil Ernerfeldt &lt;emil.ernerfeldt@gmail.com&gt;; Andreas Reich &lt;reichandreas@gmx.de&gt; | - |
| [`eframe` 0.38.1](https://github.com/emilk/egui/tree/main/crates/eframe) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: Emil Ernerfeldt &lt;emil.ernerfeldt@gmail.com&gt; | - |
| [`egui` 0.38.1](https://github.com/emilk/egui) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: Emil Ernerfeldt &lt;emil.ernerfeldt@gmail.com&gt; | - |
| [`egui-wgpu` 0.38.1](https://github.com/emilk/egui/tree/main/crates/egui-wgpu) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: Nils Hasenbanck &lt;nils@hasenbanck.de&gt;; embotech &lt;opensource@embotech.com&gt;; Emil Ernerfeldt &lt;emil.ernerfeldt@gmail.com&gt; | - |
| [`egui-winit` 0.38.1](https://github.com/emilk/egui/tree/main/crates/egui-winit) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: Emil Ernerfeldt &lt;emil.ernerfeldt@gmail.com&gt; | - |
| [`egui_glow` 0.38.1](https://github.com/emilk/egui/tree/main/crates/egui_glow) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: Emil Ernerfeldt &lt;emil.ernerfeldt@gmail.com&gt; | - |
| [`egui_system_font_provider` 0.38.1](https://github.com/emilk/egui/tree/main/crates/egui_system_font_provider) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: Emil Ernerfeldt &lt;emil.ernerfeldt@gmail.com&gt; | - |
| [`either` 1.19.0](https://github.com/rayon-rs/either) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2015 | - |
| [`emath` 0.38.1](https://github.com/emilk/egui/tree/main/crates/emath) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: Emil Ernerfeldt &lt;emil.ernerfeldt@gmail.com&gt; | - |
| [`endi` 1.1.1](https://github.com/zeenix/endi) | MIT | Authors: Zeeshan Ali Khan &lt;zeenix@gmail.com&gt; | - |
| [`enumflags2` 0.7.12](https://github.com/meithecatte/enumflags2) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2017-2023 Maik Klein, Maja Kądziołka<br>Authors: maik klein &lt;maikklein@googlemail.com&gt;; Maja K─àdzio┼éka &lt;maya@compilercrim.es&gt; | - |
| [`enumflags2_derive` 0.7.12](https://github.com/meithecatte/enumflags2) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2017 Maik Klein<br>Authors: maik klein &lt;maikklein@googlemail.com&gt;; Maja K─àdzio┼éka &lt;maya@compilercrim.es&gt; | - |
| [`env_filter` 2.1.0](https://github.com/rust-cli/env_logger) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Individual contributors | - |
| [`env_logger` 0.11.13](https://github.com/rust-cli/env_logger) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Individual contributors | - |
| [`epaint` 0.38.1](https://github.com/emilk/egui/tree/main/crates/epaint) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: Emil Ernerfeldt &lt;emil.ernerfeldt@gmail.com&gt; | - |
| [`epaint_default_fonts` 0.38.1](https://github.com/emilk/egui/tree/main/crates/epaint_default_fonts) | MIT, OFL-1.1, Ubuntu-font-1.0<br>declared: `(MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0` | Authors: Emil Ernerfeldt &lt;emil.ernerfeldt@gmail.com&gt; | - |
| [`equivalent` 1.0.3](https://github.com/indexmap-rs/equivalent) | MIT<br>declared: `Apache-2.0 OR MIT` | Copyright: Copyright (c) 2016--2023 | - |
| [`errno` 0.3.15](https://github.com/lambda-fairy/rust-errno) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2014 Chris Wong<br>Authors: Chris Wong &lt;lambda.fairy@gmail.com&gt;; Dan Gohman &lt;dev@sunfishcode.online&gt; | - |
| [`error-code` 3.4.0](https://github.com/DoumanAsh/error-code) | BSL-1.0 | Authors: Douman &lt;douman@gmx.se&gt; | - |
| [`euclid` 0.22.14](https://github.com/servo/euclid) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2012-2013 Mozilla Foundation<br>Authors: The Servo Project Developers | N8 |
| [`event-listener` 5.4.2](https://github.com/smol-rs/event-listener) | MIT<br>declared: `Apache-2.0 OR MIT` | Authors: Stjepan Glavina &lt;stjepang@gmail.com&gt;; John Nunley &lt;dev@notgull.net&gt; | - |
| [`event-listener-strategy` 0.5.4](https://github.com/smol-rs/event-listener-strategy) | MIT<br>declared: `Apache-2.0 OR MIT` | Authors: John Nunley &lt;dev@notgull.net&gt; | - |
| [`fastrand` 2.5.0](https://github.com/smol-rs/fastrand) | MIT<br>declared: `Apache-2.0 OR MIT` | Authors: Stjepan Glavina &lt;stjepang@gmail.com&gt; | - |
| [`fax` 0.2.7](https://github.com/pdf-rs/fax) | MIT | Copyright: Copyright © 2021 The pdf-rs contributers.<br>Authors: Sebastian K &lt;s3bk@protonmail.com&gt; | - |
| [`fdeflate` 0.3.7](https://github.com/image-rs/fdeflate) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: The image-rs Developers | - |
| [`fearless_simd` 1.4.0](https://github.com/linebender/fearless_simd) | MIT<br>declared: `Apache-2.0 OR MIT` | Copyright: Copyright (c) 2018 Raph Levien<br>Authors: Raph Levien &lt;raph.levien@gmail.com&gt; | - |
| [`fearless_simd_macros` 0.1.0](https://github.com/linebender/fearless_simd) | MIT<br>declared: `Apache-2.0 OR MIT` | Copyright: Copyright (c) 2026 The Fearless SIMD authors<br>Authors: Sergey "Shnatsel" Davidoff &lt;shnatsel@gmail.com&gt; | - |
| [`find-msvc-tools` 0.1.18](https://github.com/rust-lang/cc-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2014 Alex Crichton | - |
| [`fixedbitset` 0.5.9](https://github.com/petgraph/fixedbitset) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2015-2017<br>Authors: bluss | - |
| [`flate2` 1.1.11](https://github.com/rust-lang/flate2-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2014-2026 Alex Crichton<br>Authors: Alex Crichton &lt;alex@alexcrichton.com&gt;; Josh Triplett &lt;josh@joshtriplett.org&gt; | - |
| [`fnv` 1.0.7](https://github.com/servo/rust-fnv) | MIT<br>declared: `Apache-2.0 / MIT` | Copyright: Copyright (c) 2017 Contributors<br>Authors: Alex Crichton &lt;alex@alexcrichton.com&gt; | - |
| [`foldhash` 0.1.5](https://github.com/orlp/foldhash) | Zlib | Copyright: Copyright (c) 2024 Orson Peters<br>Authors: Orson Peters &lt;orsonpeters@gmail.com&gt; | - |
| [`foldhash` 0.2.0](https://github.com/orlp/foldhash) | Zlib | Copyright: Copyright (c) 2024 Orson Peters<br>Authors: Orson Peters &lt;orsonpeters@gmail.com&gt; | - |
| [`font-types` 0.12.7](https://github.com/googlefonts/fontations) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2019 Fontations Developers | - |
| [`fontique` 0.13.0](https://github.com/linebender/parley) | MIT<br>declared: `Apache-2.0 OR MIT` | Copyright: Copyright 2024 the Parley Authors | - |
| [`foreign-types` 0.3.2](https://github.com/sfackler/foreign-types) | MIT<br>declared: `MIT/Apache-2.0` | Copyright: Copyright (c) 2017 The foreign-types Developers<br>Authors: Steven Fackler &lt;sfackler@gmail.com&gt; | - |
| [`foreign-types` 0.5.0](https://github.com/sfackler/foreign-types) | MIT<br>declared: `MIT/Apache-2.0` | Copyright: Copyright (c) 2017 The foreign-types Developers<br>Authors: Steven Fackler &lt;sfackler@gmail.com&gt; | - |
| [`foreign-types-macros` 0.2.4](https://github.com/sfackler/foreign-types) | MIT<br>declared: `MIT/Apache-2.0` | Copyright: Copyright (c) 2017 The foreign-types Developers<br>Authors: Steven Fackler &lt;sfackler@gmail.com&gt; | - |
| [`foreign-types-shared` 0.1.1](https://github.com/sfackler/foreign-types) | MIT<br>declared: `MIT/Apache-2.0` | Copyright: Copyright (c) 2017 The foreign-types Developers<br>Authors: Steven Fackler &lt;sfackler@gmail.com&gt; | - |
| [`foreign-types-shared` 0.3.1](https://github.com/sfackler/foreign-types) | MIT<br>declared: `MIT/Apache-2.0` | Copyright: Copyright (c) 2017 The foreign-types Developers<br>Authors: Steven Fackler &lt;sfackler@gmail.com&gt; | - |
| [`form_urlencoded` 1.2.3](https://github.com/servo/rust-url) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2013-2016 The rust-url developers<br>Authors: The rust-url developers | - |
| [`futures-core` 0.3.34](https://github.com/rust-lang/futures-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2016 Alex Crichton; Copyright (c) 2017 The Tokio Authors | - |
| [`futures-io` 0.3.34](https://github.com/rust-lang/futures-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2016 Alex Crichton; Copyright (c) 2017 The Tokio Authors | - |
| [`futures-lite` 2.7.0](https://github.com/smol-rs/futures-lite) | MIT<br>declared: `Apache-2.0 OR MIT` | Copyright: Copyright (c) 2016 Alex Crichton; Copyright (c) 2017 The Tokio Authors<br>Authors: Stjepan Glavina &lt;stjepang@gmail.com&gt;; Contributors to futures-rs | N4 |
| [`futures-macro` 0.3.34](https://github.com/rust-lang/futures-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2016 Alex Crichton; Copyright (c) 2017 The Tokio Authors | - |
| [`futures-task` 0.3.34](https://github.com/rust-lang/futures-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2016 Alex Crichton; Copyright (c) 2017 The Tokio Authors | - |
| [`futures-util` 0.3.34](https://github.com/rust-lang/futures-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2016 Alex Crichton; Copyright (c) 2017 The Tokio Authors | - |
| [`gethostname` 1.1.0](https://codeberg.org/swsnr/gethostname.rs.git) | Apache-2.0 | Authors: Sebastian Wiesner &lt;sebastian@swsnr.de&gt; | - |
| [`getrandom` 0.2.17](https://github.com/rust-random/getrandom) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2018-2024 The rust-random Project Developers; Copyright (c) 2014 The Rust Project Developers<br>Authors: The Rand Project Developers | - |
| [`getrandom` 0.4.4](https://github.com/rust-random/getrandom) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2018-2026 The rust-random Project Developers; Copyright (c) 2014 The Rust Project Developers<br>Authors: The Rand Project Developers | - |
| [`gl_generator` 0.14.0](https://github.com/brendanzab/gl-rs) | Apache-2.0 | Authors: Brendan Zabarauskas &lt;bjzaba@yahoo.com.au&gt;; Corey Richardson; Arseny Kapoulkine | - |
| [`glifo` 0.5.0](https://github.com/linebender/vello) | MIT<br>declared: `Apache-2.0 OR MIT` | Copyright: Copyright 2025 the Vello Authors | - |
| [`glow` 0.17.0](https://github.com/grovesNL/glow) | MIT<br>declared: `MIT OR Apache-2.0 OR Zlib` | Authors: Joshua Groves &lt;josh@joshgroves.com&gt;; Dzmitry Malyshau &lt;kvarkus@gmail.com&gt; | - |
| [`glutin` 0.32.3](https://github.com/rust-windowing/glutin) | Apache-2.0 | Authors: Kirill Chibisov &lt;contact@kchibisov.com&gt; | - |
| [`glutin-winit` 0.5.0](https://github.com/rust-windowing/glutin) | MIT | Copyright: Copyright © 2022 Kirill Chibisov<br>Authors: Kirill Chibisov &lt;contact@kchibisov.com&gt; | - |
| [`glutin_egl_sys` 0.7.1](https://github.com/rust-windowing/glutin) | Apache-2.0 | Authors: Kirill Chibisov &lt;contact@kchibisov.com&gt; | - |
| [`glutin_glx_sys` 0.6.1](https://github.com/rust-windowing/glutin) | Apache-2.0 | Authors: Kirill Chibisov &lt;contact@kchibisov.com&gt; | - |
| [`glutin_wgl_sys` 0.6.1](https://github.com/rust-windowing/glutin) | Apache-2.0 | Authors: Kirill Chibisov &lt;contact@kchibisov.com&gt; | - |
| [`gpu-allocator` 0.28.0](https://github.com/Traverse-Research/gpu-allocator) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2021 Traverse Research B.V.<br>Authors: Traverse Research &lt;opensource@traverseresearch.nl&gt; | - |
| [`guillotiere` 0.7.0](https://github.com/nical/guillotiere) | MIT<br>declared: `MIT/Apache-2.0` | Copyright: Copyright 2019 Nicolas Silva; Copyright (c) 2019 Nicolas Silva<br>Authors: Nicolas Silva &lt;nical@fastmail.com&gt; | N10 |
| [`half` 2.7.1](https://github.com/VoidStarKat/half-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: Kathryn Long &lt;squeeself@gmail.com&gt; | - |
| [`harfrust` 0.15.0](https://github.com/harfbuzz/harfrust) | MIT | Copyright: Copyright (c) HarfBuzz developers; Copyright (c) 2020 Yevhenii Reizner | - |
| [`hashbrown` 0.15.5](https://github.com/rust-lang/hashbrown) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2016 Amanieu d'Antras<br>Authors: Amanieu d'Antras &lt;amanieu@gmail.com&gt; | - |
| [`hashbrown` 0.16.1](https://github.com/rust-lang/hashbrown) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2016 Amanieu d'Antras<br>Authors: Amanieu d'Antras &lt;amanieu@gmail.com&gt; | - |
| [`hashbrown` 0.17.2](https://github.com/rust-lang/hashbrown) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2016 Amanieu d'Antras | - |
| [`hermit-abi` 0.5.3](https://github.com/hermit-os/hermit-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`hex` 0.4.3](https://github.com/KokaKiwi/rust-hex) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2013-2014 The Rust Project Developers.; Copyright (c) 2015-2020 The rust-hex Developers<br>Authors: KokaKiwi &lt;kokakiwi@kokakiwi.net&gt; | - |
| [`http` 1.6.0](https://github.com/hyperium/http) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright 2017 http-rs authors; Copyright (c) 2017 http-rs authors<br>Authors: Alex Crichton &lt;alex@alexcrichton.com&gt;; Carl Lerche &lt;me@carllerche.com&gt;; Sean McArthur &lt;sean@seanmonstar.com&gt; | - |
| [`httparse` 1.10.1](https://github.com/seanmonstar/httparse) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2015-2025 Sean McArthur<br>Authors: Sean McArthur &lt;sean@seanmonstar.com&gt; | - |
| [`hybrid-array` 0.4.16](https://github.com/RustCrypto/hybrid-array) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2022-2026 The RustCrypto Project Developers<br>Authors: RustCrypto Developers | - |
| [`iana-time-zone` 0.1.65](https://github.com/strawlab/iana-time-zone) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2020 Andrew D. Straw<br>Authors: Andrew Straw &lt;strawman@astraw.com&gt;; Ren├⌐ Kijewski &lt;rene.kijewski@fu-berlin.de&gt;; Ryan Lopopolo &lt;rjl@hyperbo.la&gt; | - |
| [`iana-time-zone-haiku` 0.1.2](https://github.com/strawlab/iana-time-zone) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2020 Andrew D. Straw<br>Authors: Ren├⌐ Kijewski &lt;crates.io@k6i.de&gt; | - |
| [`icu_collections` 2.1.1](https://github.com/unicode-org/icu4x) | Unicode-3.0 | Copyright: Copyright © 2020-2024 Unicode, Inc.<br>Authors: The ICU4X Project Developers | - |
| [`icu_locale_core` 2.1.1](https://github.com/unicode-org/icu4x) | Unicode-3.0 | Copyright: Copyright © 2020-2024 Unicode, Inc.<br>Authors: The ICU4X Project Developers | - |
| [`icu_normalizer` 2.1.1](https://github.com/unicode-org/icu4x) | Unicode-3.0 | Copyright: Copyright © 2020-2024 Unicode, Inc.<br>Authors: The ICU4X Project Developers | - |
| [`icu_normalizer_data` 2.1.1](https://github.com/unicode-org/icu4x) | Unicode-3.0 | Copyright: Copyright © 2020-2024 Unicode, Inc.<br>Authors: The ICU4X Project Developers | - |
| [`icu_properties` 2.1.2](https://github.com/unicode-org/icu4x) | Unicode-3.0 | Copyright: Copyright © 2020-2024 Unicode, Inc.<br>Authors: The ICU4X Project Developers | - |
| [`icu_properties_data` 2.1.2](https://github.com/unicode-org/icu4x) | Unicode-3.0 | Copyright: Copyright © 2020-2024 Unicode, Inc.<br>Authors: The ICU4X Project Developers | - |
| [`icu_provider` 2.1.1](https://github.com/unicode-org/icu4x) | Unicode-3.0 | Copyright: Copyright © 2020-2024 Unicode, Inc.<br>Authors: The ICU4X Project Developers | - |
| [`idna` 1.1.0](https://github.com/servo/rust-url) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2013-2025 The rust-url developers<br>Authors: The rust-url developers | - |
| [`idna_adapter` 1.2.1](https://github.com/hsivonen/idna_adapter) | MIT<br>declared: `Apache-2.0 OR MIT` | Copyright: Copyright (c) The rust-url developers<br>Authors: The rust-url developers | - |
| [`image` 0.25.10](https://github.com/image-rs/image) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: The image-rs Developers | - |
| [`image-webp` 0.2.5](https://github.com/image-rs/image-webp) | MIT<br>declared: `MIT OR Apache-2.0` | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`indexmap` 2.15.0](https://github.com/indexmap-rs/indexmap) | MIT<br>declared: `Apache-2.0 OR MIT` | Copyright: Copyright (c) 2016--2017 | - |
| [`is_terminal_polyfill` 1.70.2](https://github.com/polyfill-rs/is_terminal_polyfill) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Individual contributors | - |
| [`itertools` 0.15.0](https://github.com/rust-itertools/itertools) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2015<br>Authors: bluss | - |
| [`itoa` 1.0.19](https://github.com/dtolnay/itoa) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: David Tolnay &lt;dtolnay@gmail.com&gt; | - |
| [`jiff` 1.1.1](https://github.com/BurntSushi/jiff) | MIT<br>declared: `Unlicense OR MIT` | Copyright: Copyright (c) 2015 Andrew Gallant<br>Authors: Andrew Gallant &lt;jamslam@gmail.com&gt; | N1 |
| [`jiff-core` 1.1.1](https://github.com/BurntSushi/jiff) | MIT<br>declared: `Unlicense OR MIT` | Copyright: Copyright (c) 2015 Andrew Gallant<br>Authors: Andrew Gallant &lt;jamslam@gmail.com&gt; | N1 |
| [`jiff-static` 1.1.1](https://github.com/BurntSushi/jiff) | MIT<br>declared: `Unlicense OR MIT` | Copyright: Copyright (c) 2015 Andrew Gallant<br>Authors: Andrew Gallant &lt;jamslam@gmail.com&gt; | N1 |
| [`jni` 0.22.5](https://github.com/jni-rs/jni-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: jni team | - |
| [`jni-macros` 0.22.5](https://github.com/jni-rs/jni-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`jni-sys` 0.3.1](https://github.com/jni-rs/jni-sys) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2015 The rust-jni-sys Developers<br>Authors: Steven Fackler &lt;sfackler@gmail.com&gt; | - |
| [`jni-sys` 0.4.1](https://github.com/jni-rs/jni-sys) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2015 The rust-jni-sys Developers<br>Authors: Steven Fackler &lt;sfackler@gmail.com&gt;; Robert Bragg &lt;robert@sixbynine.org&gt; | - |
| [`jni-sys-macros` 0.4.1](https://github.com/jni-rs/jni-sys) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: Robert Bragg &lt;robert@sixbynine.org&gt; | - |
| [`jobserver` 0.1.36](https://github.com/rust-lang/jobserver-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2014 Alex Crichton<br>Authors: Alex Crichton &lt;alex@alexcrichton.com&gt; | - |
| [`js-sys` 0.3.107](https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/js-sys) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2014 Alex Crichton<br>Authors: The wasm-bindgen Developers | - |
| [`khronos-egl` 6.0.0](https://github.com/timothee-haudebourg/khronos-egl) | MIT<br>declared: `MIT/Apache-2.0` | Authors: Timoth├⌐e Haudebourg &lt;author@haudebourg.net&gt;; Sean Kerr &lt;sean@metatomic.io&gt; | - |
| [`khronos_api` 3.1.0](https://github.com/brendanzab/gl-rs) | Apache-2.0 | Authors: Brendan Zabarauskas &lt;bjzaba@yahoo.com.au&gt;; Corey Richardson; Arseny Kapoulkine; Pierre Krieger &lt;pierre.krieger1708@gmail.com&gt; | - |
| [`kurbo` 0.13.2](https://github.com/linebender/kurbo) | MIT<br>declared: `Apache-2.0 OR MIT` | Copyright: Copyright (c) 2018 Raph Levien | - |
| [`libc` 0.2.192](https://github.com/rust-lang/libc) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) The Rust Project Developers | - |
| [`libloading` 0.8.9](https://github.com/nagisa/rust_libloading) | ISC | Copyright: Copyright © 2015, Simonas Kazlauskas<br>Authors: Simonas Kazlauskas &lt;libloading@kazlauskas.me&gt; | - |
| [`libm` 0.2.16](https://github.com/rust-lang/compiler-builtins) | MIT | Copyright: Copyright (c) 2018 Jorge Aparicio; Copyright © 2005-2020 Rich Felker, et al.; Copyright © 1993,2004 Sun Microsystems or; Copyright © 2003-2011 David Schultz or; Copyright © 2003-2009 Steven G. Kargl or; Copyright © 2003-2009 Bruce D. Evans or; Copyright © 2008 Stephen L. Moshier or; Copyright © 2017-2018 Arm Limited<br>Authors: Alex Crichton &lt;alex@alexcrichton.com&gt;; Amanieu d'Antras &lt;amanieu@gmail.com&gt;; Jorge Aparicio &lt;japaricious@gmail.com&gt;; Trevor Gross &lt;tg@trevorgross.com&gt; | N11 |
| [`libredox` 0.1.25](https://gitlab.redox-os.org/redox-os/libredox.git) | MIT | Copyright: Copyright (c) 2023 4lDO2<br>Authors: 4lDO2 &lt;4lDO2@protonmail.com&gt; | - |
| [`linebender_resource_handle` 0.1.1](https://github.com/linebender/raw_resource_handle) | MIT<br>declared: `Apache-2.0 OR MIT` | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`linux-raw-sys` 0.12.1](https://github.com/sunfishcode/linux-raw-sys) | MIT<br>declared: `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | Copyright: Copyrights in the `linux-raw-sys` project are retained by their contributors.<br>Authors: Dan Gohman &lt;dev@sunfishcode.online&gt; | N12 |
| [`linux-raw-sys` 0.4.15](https://github.com/sunfishcode/linux-raw-sys) | MIT<br>declared: `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | Copyright: Copyrights in the `linux-raw-sys` project are retained by their contributors.<br>Authors: Dan Gohman &lt;dev@sunfishcode.online&gt; | N12 |
| [`litemap` 0.8.3](https://github.com/unicode-org/icu4x) | Unicode-3.0 | Copyright: Copyright © 2020-2024 Unicode, Inc.<br>Authors: The ICU4X Project Developers | - |
| [`litrs` 1.1.0](https://github.com/LukasKalbertodt/litrs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2020 Project Developers<br>Authors: Lukas Kalbertodt &lt;lukas.kalbertodt@gmail.com&gt; | - |
| [`lock_api` 0.4.14](https://github.com/Amanieu/parking_lot) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2016 The Rust Project Developers<br>Authors: Amanieu d'Antras &lt;amanieu@gmail.com&gt; | - |
| [`log` 0.4.35](https://github.com/rust-lang/log) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2014 The Rust Project Developers<br>Authors: The Rust Project Developers | - |
| [`memchr` 2.8.4](https://github.com/BurntSushi/memchr) | MIT<br>declared: `Unlicense OR MIT` | Copyright: Copyright (c) 2015 Andrew Gallant<br>Authors: Andrew Gallant &lt;jamslam@gmail.com&gt;; bluss | N1 |
| [`memmap2` 0.9.12](https://github.com/RazrFalcon/memmap2-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2020 Yevhenii Reizner; Copyright (c) 2015 Dan Burkert<br>Authors: Dan Burkert &lt;dan@danburkert.com&gt;; Yevhenii Reizner &lt;razrfalcon@gmail.com&gt;; The Contributors | - |
| [`memoffset` 0.9.1](https://github.com/Gilnaa/memoffset) | MIT | Copyright: Copyright (c) 2017 Gilad Naaman<br>Authors: Gilad Naaman &lt;gilad.naaman@gmail.com&gt; | - |
| [`miniz_oxide` 0.8.9](https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide) | MIT<br>declared: `MIT OR Zlib OR Apache-2.0` | Copyright: Copyright 2013-2014 RAD Game Tools and Valve Software; Copyright 2010-2014 Rich Geldreich and Tenacious Software LLC; Copyright (c) 2017 Frommi; Copyright (c) 2017-2024 oyvindln; Copyright (c) 2020 Frommi<br>Authors: Frommi &lt;daniil.liferenko@gmail.com&gt;; oyvindln &lt;oyvindln@users.noreply.github.com&gt;; Rich Geldreich richgel99@gmail.com | - |
| [`miniz_oxide` 0.9.1](https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide) | MIT<br>declared: `MIT OR Zlib OR Apache-2.0` | Copyright: Copyright 2013-2014 RAD Game Tools and Valve Software; Copyright 2010-2014 Rich Geldreich and Tenacious Software LLC; Copyright (c) 2017 Frommi; Copyright (c) 2017-2024 oyvindln; Copyright (c) 2020 Frommi<br>Authors: Frommi &lt;daniil.liferenko@gmail.com&gt;; oyvindln &lt;oyvindln@users.noreply.github.com&gt;; Rich Geldreich richgel99@gmail.com | - |
| [`moxcms` 0.8.2](https://github.com/awxkee/moxcms.git) | Apache-2.0<br>declared: `BSD-3-Clause OR Apache-2.0` | Copyright: Copyright (c) Radzivon Bartoshyk. All rights reserved.<br>Authors: Radzivon Bartoshyk | - |
| [`naga` 30.0.2](https://github.com/gfx-rs/wgpu) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2025 The gfx-rs developers<br>Authors: gfx-rs developers | - |
| [`naga-types` 30.0.2](https://github.com/gfx-rs/wgpu) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2025 The gfx-rs developers<br>Authors: gfx-rs developers | - |
| [`native-tls` 0.2.18](https://github.com/rust-native-tls/rust-native-tls) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2016 The rust-native-tls Developers<br>Authors: Steven Fackler &lt;sfackler@gmail.com&gt; | - |
| [`ndk` 0.9.0](https://github.com/rust-mobile/ndk) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: The Rust Mobile contributors | - |
| [`ndk-context` 0.1.1](https://github.com/rust-windowing/android-ndk-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: The Rust Windowing contributors | - |
| [`ndk-sys` 0.6.0+11769913](https://github.com/rust-mobile/ndk) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: The Rust Windowing contributors | - |
| [`nohash-hasher` 0.2.0](https://github.com/paritytech/nohash-hasher) | MIT<br>declared: `Apache-2.0 OR MIT` | Copyright: Copyright 2018 Parity Technologies (UK) Ltd.<br>Authors: Parity Technologies &lt;admin@parity.io&gt; | - |
| [`nom` 8.0.0](https://github.com/rust-bakery/nom) | MIT | Copyright: Copyright (c) 2014-2019 Geoffroy Couprie<br>Authors: contact@geoffroycouprie.com | - |
| [`num-traits` 0.2.19](https://github.com/rust-num/num-traits) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2014 The Rust Project Developers<br>Authors: The Rust Project Developers | - |
| [`num_enum` 0.7.6](https://github.com/illicitonion/num_enum) | MIT<br>declared: `BSD-3-Clause OR MIT OR Apache-2.0` | Copyright: Copyright (c) 2018, Daniel Wagner-Hall<br>Authors: Daniel Wagner-Hall &lt;dawagner@gmail.com&gt;; Daniel Henry-Mantilla &lt;daniel.henry.mantilla@gmail.com&gt;; Vincent Esche &lt;regexident@gmail.com&gt; | - |
| [`num_enum_derive` 0.7.6](https://github.com/illicitonion/num_enum) | MIT<br>declared: `BSD-3-Clause OR MIT OR Apache-2.0` | Copyright: Copyright (c) 2018, Daniel Wagner-Hall<br>Authors: Daniel Wagner-Hall &lt;dawagner@gmail.com&gt;; Daniel Henry-Mantilla &lt;daniel.henry.mantilla@gmail.com&gt;; Vincent Esche &lt;regexident@gmail.com&gt; | - |
| [`objc-sys` 0.3.5](https://github.com/madsmtm/objc2) | MIT | Authors: Mads Marquart &lt;mads@marquart.dk&gt; | - |
| [`objc2` 0.5.3](https://github.com/madsmtm/objc2) | MIT | Authors: Steven Sheldon; Mads Marquart &lt;mads@marquart.dk&gt; | - |
| [`objc2` 0.6.5](https://github.com/madsmtm/objc2) | MIT | Authors: Mads Marquart &lt;mads@marquart.dk&gt; | - |
| [`objc2-app-kit` 0.2.2](https://github.com/madsmtm/objc2) | MIT | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`objc2-app-kit` 0.3.2](https://github.com/madsmtm/objc2) | MIT<br>declared: `Zlib OR Apache-2.0 OR MIT` | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`objc2-cloud-kit` 0.2.2](https://github.com/madsmtm/objc2) | MIT | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`objc2-contacts` 0.2.2](https://github.com/madsmtm/objc2) | MIT | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`objc2-core-data` 0.2.2](https://github.com/madsmtm/objc2) | MIT | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`objc2-core-foundation` 0.3.2](https://github.com/madsmtm/objc2) | MIT<br>declared: `Zlib OR Apache-2.0 OR MIT` | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`objc2-core-graphics` 0.3.2](https://github.com/madsmtm/objc2) | MIT<br>declared: `Zlib OR Apache-2.0 OR MIT` | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`objc2-core-image` 0.2.2](https://github.com/madsmtm/objc2) | MIT | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`objc2-core-location` 0.2.2](https://github.com/madsmtm/objc2) | MIT | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`objc2-core-text` 0.3.2](https://github.com/madsmtm/objc2) | MIT<br>declared: `Zlib OR Apache-2.0 OR MIT` | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`objc2-encode` 4.1.0](https://github.com/madsmtm/objc2) | MIT | Authors: Mads Marquart &lt;mads@marquart.dk&gt; | - |
| [`objc2-foundation` 0.2.2](https://github.com/madsmtm/objc2) | MIT | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`objc2-foundation` 0.3.2](https://github.com/madsmtm/objc2) | MIT | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`objc2-io-surface` 0.3.2](https://github.com/madsmtm/objc2) | MIT<br>declared: `Zlib OR Apache-2.0 OR MIT` | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`objc2-link-presentation` 0.2.2](https://github.com/madsmtm/objc2) | MIT | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`objc2-metal` 0.2.2](https://github.com/madsmtm/objc2) | MIT | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`objc2-metal` 0.3.2](https://github.com/madsmtm/objc2) | MIT<br>declared: `Zlib OR Apache-2.0 OR MIT` | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`objc2-quartz-core` 0.2.2](https://github.com/madsmtm/objc2) | MIT | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`objc2-quartz-core` 0.3.2](https://github.com/madsmtm/objc2) | MIT<br>declared: `Zlib OR Apache-2.0 OR MIT` | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`objc2-symbols` 0.2.2](https://github.com/madsmtm/objc2) | MIT | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`objc2-ui-kit` 0.2.2](https://github.com/madsmtm/objc2) | MIT | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`objc2-ui-kit` 0.3.2](https://github.com/madsmtm/objc2) | MIT<br>declared: `Zlib OR Apache-2.0 OR MIT` | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`objc2-uniform-type-identifiers` 0.2.2](https://github.com/madsmtm/objc2) | MIT | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`objc2-uniform-type-identifiers` 0.3.2](https://github.com/madsmtm/objc2) | MIT<br>declared: `Zlib OR Apache-2.0 OR MIT` | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`objc2-user-notifications` 0.2.2](https://github.com/madsmtm/objc2) | MIT | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`once_cell` 1.21.4](https://github.com/matklad/once_cell) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: Aleksey Kladov &lt;aleksey.kladov@gmail.com&gt; | - |
| [`once_cell_polyfill` 1.70.2](https://github.com/polyfill-rs/once_cell_polyfill) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Individual contributors | - |
| [`openssl` 0.10.83](https://github.com/rust-openssl/rust-openssl) | Apache-2.0 | Copyright: Copyright 2011-2017 Google Inc<br>Authors: Steven Fackler &lt;sfackler@gmail.com&gt; | - |
| [`openssl-macros` 0.1.2](https://github.com/rust-openssl/rust-openssl) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2022 Steven Fackler | - |
| [`openssl-probe` 0.2.2](https://github.com/rustls/openssl-probe) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2014 Alex Crichton<br>Authors: Alex Crichton &lt;alex@alexcrichton.com&gt; | - |
| [`openssl-sys` 0.9.119](https://github.com/rust-openssl/rust-openssl) | MIT | Copyright: Copyright (c) 2014 Alex Crichton<br>Authors: Alex Crichton &lt;alex@alexcrichton.com&gt;; Steven Fackler &lt;sfackler@gmail.com&gt; | - |
| [`option-ext` 0.2.0](https://github.com/soc/option-ext.git) | MPL-2.0 | Authors: Simon Ochsenreither &lt;simon@ochsenreither.de&gt; | - |
| [`orbclient` 0.3.55](https://gitlab.redox-os.org/redox-os/orbclient) | MIT | Copyright: Copyright (c) 2015-2019 Jeremy Soller<br>Authors: Jeremy Soller &lt;jackpot51@gmail.com&gt; | - |
| [`ordered-float` 5.4.0](https://github.com/reem/rust-ordered-float) | MIT | Copyright: Copyright (c) 2015 Jonathan Reem<br>Authors: Jonathan Reem &lt;jonathan.reem@gmail.com&gt;; Matt Brubeck &lt;mbrubeck@limpet.net&gt; | - |
| [`ordered-stream` 0.2.1](https://github.com/z-galaxy/ordered-stream) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: Daniel De Graaf &lt;code@danieldg.net&gt;; Zeeshan Ali Khan &lt;zeenix@z-gala.xyz&gt; | - |
| [`os_pipe` 1.2.4](https://github.com/oconnor663/os_pipe.rs) | MIT | Authors: Jack O'Connor | - |
| [`owned_ttf_parser` 0.25.3](https://github.com/alexheretic/owned-ttf-parser) | Apache-2.0 | Authors: Alex Butler &lt;alexheretic@gmail.com&gt; | - |
| [`parking` 2.2.1](https://github.com/smol-rs/parking) | MIT<br>declared: `Apache-2.0 OR MIT` | Copyright: Copyright 2014-2020 The Rust Project Developers<br>Authors: Stjepan Glavina &lt;stjepang@gmail.com&gt;; The Rust Project Developers | N13 |
| [`parking_lot` 0.12.5](https://github.com/Amanieu/parking_lot) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2016 The Rust Project Developers<br>Authors: Amanieu d'Antras &lt;amanieu@gmail.com&gt; | - |
| [`parking_lot_core` 0.9.12](https://github.com/Amanieu/parking_lot) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2016 The Rust Project Developers<br>Authors: Amanieu d'Antras &lt;amanieu@gmail.com&gt; | - |
| [`parlance` 0.1.2](https://github.com/linebender/parley) | MIT<br>declared: `Apache-2.0 OR MIT` | Copyright: Copyright 2020 the Parley Authors | - |
| [`pem-rfc7468` 1.0.0](https://github.com/RustCrypto/formats) | MIT<br>declared: `Apache-2.0 OR MIT` | Copyright: Copyright (c) 2021-2025 The RustCrypto Project Developers<br>Authors: RustCrypto Developers | - |
| [`peniko` 0.6.1](https://github.com/linebender/peniko) | MIT<br>declared: `Apache-2.0 OR MIT` | Copyright: Copyright (c) 2018 Raph Levien | - |
| [`percent-encoding` 2.3.2](https://github.com/servo/rust-url) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2013-2025 The rust-url developers<br>Authors: The rust-url developers | - |
| [`petgraph` 0.8.3](https://github.com/petgraph/petgraph) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2015<br>Authors: bluss; mitchmindtree | N14 |
| [`phf` 0.14.0](https://github.com/rust-phf/rust-phf) | MIT | Copyright: Copyright (c) 2014-2022 Steven Fackler, Yuki Okushi<br>Authors: Steven Fackler &lt;sfackler@gmail.com&gt; | - |
| [`phf_generator` 0.14.0](https://github.com/rust-phf/rust-phf) | MIT | Copyright: Copyright (c) 2014-2022 Steven Fackler, Yuki Okushi<br>Authors: Steven Fackler &lt;sfackler@gmail.com&gt; | - |
| [`phf_macros` 0.14.0](https://github.com/rust-phf/rust-phf) | MIT | Copyright: Copyright (c) 2014-2022 Steven Fackler, Yuki Okushi<br>Authors: Steven Fackler &lt;sfackler@gmail.com&gt; | - |
| [`phf_shared` 0.14.0](https://github.com/rust-phf/rust-phf) | MIT | Copyright: Copyright (c) 2014-2022 Steven Fackler, Yuki Okushi<br>Authors: Steven Fackler &lt;sfackler@gmail.com&gt; | - |
| [`pin-project` 1.2.0](https://github.com/taiki-e/pin-project) | MIT<br>declared: `Apache-2.0 OR MIT` | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`pin-project-internal` 1.2.0](https://github.com/taiki-e/pin-project) | MIT<br>declared: `Apache-2.0 OR MIT` | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`pin-project-lite` 0.2.19](https://github.com/taiki-e/pin-project-lite) | MIT<br>declared: `Apache-2.0 OR MIT` | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`piper` 0.2.5](https://github.com/smol-rs/piper) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: Stjepan Glavina &lt;stjepang@gmail.com&gt;; John Nunley &lt;dev@notgull.net&gt; | - |
| [`pkg-config` 0.3.34](https://github.com/rust-lang/pkg-config-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2014 Alex Crichton<br>Authors: Alex Crichton &lt;alex@alexcrichton.com&gt; | - |
| [`plain` 0.2.3](https://github.com/randomites/plain) | MIT<br>declared: `MIT/Apache-2.0` | Copyright: Copyright (c) 2017 Plain contributors<br>Authors: jzr | - |
| [`png` 0.18.1](https://github.com/image-rs/image-png) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2015 nwin<br>Authors: The image-rs Developers | - |
| [`poll-promise` 0.3.0](https://github.com/EmbarkStudios/poll-promise) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2019 Embark Studios<br>Authors: Embark &lt;opensource@embark-studios.com&gt; | - |
| [`polling` 3.12.0](https://github.com/smol-rs/polling) | MIT<br>declared: `Apache-2.0 OR MIT` | Authors: Stjepan Glavina &lt;stjepang@gmail.com&gt;; John Nunley &lt;dev@notgull.net&gt; | - |
| [`pollster` 1.0.3](https://github.com/zesterer/pollster) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2020-2021 Joshua Barretto<br>Authors: Joshua Barretto &lt;joshua@jsbarretto.com&gt; | - |
| [`polycool` 0.4.0](https://github.com/linebender/kurbo) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2018 Raph Levien | - |
| [`portable-atomic` 1.15.0](https://github.com/taiki-e/portable-atomic) | MIT<br>declared: `Apache-2.0 OR MIT` | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`portable-atomic-util` 0.2.8](https://github.com/taiki-e/portable-atomic-util) | MIT<br>declared: `Apache-2.0 OR MIT` | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`potential_utf` 0.1.6](https://github.com/unicode-org/icu4x) | Unicode-3.0 | Copyright: Copyright © 2020-2024 Unicode, Inc.<br>Authors: The ICU4X Project Developers | - |
| [`presser` 0.3.1](https://github.com/EmbarkStudios/presser) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2019 Embark Studios<br>Authors: Embark &lt;opensource@embark-studios.com&gt;; Gray Olson &lt;gray@grayolson.com | - |
| [`proc-macro-crate` 3.5.0](https://github.com/bkchr/proc-macro-crate) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: Bastian K├╢cher &lt;git@kchr.de&gt; | - |
| [`proc-macro2` 1.0.107](https://github.com/dtolnay/proc-macro2) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: David Tolnay &lt;dtolnay@gmail.com&gt;; Alex Crichton &lt;alex@alexcrichton.com&gt; | - |
| [`profiling` 1.0.18](https://github.com/aclysma/profiling) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: Philip Degarmo &lt;aclysma@gmail.com&gt; | - |
| [`proptest` 1.12.0](https://github.com/proptest-rs/proptest) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2016 FullContact, Inc<br>Authors: Jason Lingle | - |
| [`pxfm` 0.2.3](https://github.com/awxkee/pxfm) | Apache-2.0<br>declared: `BSD-3-Clause OR Apache-2.0` | Copyright: Copyright (c) Radzivon Bartoshyk. All rights reserved.<br>Authors: Radzivon Bartoshyk | - |
| [`quick-error` 1.2.3](http://github.com/tailhook/quick-error) | MIT<br>declared: `MIT/Apache-2.0` | Copyright: Copyright (c) 2015 The quick-error Developers<br>Authors: Paul Colomiets &lt;paul@colomiets.name&gt;; Colin Kiegel &lt;kiegel@gmx.de&gt; | - |
| [`quick-error` 2.0.1](http://github.com/tailhook/quick-error) | MIT<br>declared: `MIT/Apache-2.0` | Copyright: Copyright (c) 2015 The quick-error Developers<br>Authors: Paul Colomiets &lt;paul@colomiets.name&gt;; Colin Kiegel &lt;kiegel@gmx.de&gt; | - |
| [`quick-xml` 0.38.4](https://github.com/tafia/quick-xml) | MIT | Copyright: Copyright (c) 2016 Johann Tuffe | - |
| [`quick-xml` 0.41.0](https://github.com/tafia/quick-xml) | MIT | Copyright: Copyright (c) 2016 Johann Tuffe | - |
| [`quote` 1.0.47](https://github.com/dtolnay/quote) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: David Tolnay &lt;dtolnay@gmail.com&gt; | - |
| [`r-efi` 7.2.0](https://github.com/r-efi/r-efi) | MIT<br>declared: `MIT OR Apache-2.0 OR LGPL-2.1-or-later` | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`rand` 0.10.5](https://github.com/rust-random/rand) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyrights in the Rand project are retained by their contributors. No; copyright assignment is required to contribute to the Rand project.; Copyright 2018 Developers of the Rand project; Copyright (c) 2014 The Rust Project Developers<br>Authors: The Rand Project Developers; The Rust Project Developers | N15 |
| [`rand_core` 0.10.1](https://github.com/rust-random/rand_core) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyrights in the Rand project are retained by their contributors. No; copyright assignment is required to contribute to the Rand project.; Copyright (c) 2018-2026 The Rand Project Developers<br>Authors: The Rand Project Developers | N16 |
| [`rand_xorshift` 0.5.0](https://github.com/rust-random/rngs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyrights in the Rand project are retained by their contributors. No; copyright assignment is required to contribute to the Rand project.; Copyright 2018 Developers of the Rand project; Copyright (c) 2014 The Rust Project Developers<br>Authors: The Rand Project Developers; The Rust Project Developers | N17 |
| [`range-alloc` 0.1.5](https://github.com/gfx-rs/range-alloc) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2023 The gfx-rs developers<br>Authors: the gfx-rs Developers | - |
| [`raw-window-handle` 0.6.2](https://github.com/rust-windowing/raw-window-handle) | MIT<br>declared: `MIT OR Apache-2.0 OR Zlib` | Copyright: Copyright (c) 2019 Osspial; Copyright (c) 2020 Osspial<br>Authors: Osspial &lt;osspial@gmail.com&gt; | - |
| [`raw-window-metal` 1.1.0](https://github.com/rust-windowing/raw-window-metal) | MIT<br>declared: `MIT OR Apache-2.0` | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`read-fonts` 0.46.0](https://github.com/googlefonts/fontations) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2019 Fontations Developers | - |
| [`redox_syscall` 0.4.1](https://gitlab.redox-os.org/redox-os/syscall) | MIT | Copyright: Copyright (c) 2017 Redox OS Developers<br>Authors: Jeremy Soller &lt;jackpot51@gmail.com&gt; | - |
| [`redox_syscall` 0.5.18](https://gitlab.redox-os.org/redox-os/syscall) | MIT | Copyright: Copyright (c) 2017 Redox OS Developers<br>Authors: Jeremy Soller &lt;jackpot51@gmail.com&gt; | - |
| [`redox_syscall` 0.9.5](https://gitlab.redox-os.org/redox-os/kernel) | MIT | Copyright: Copyright (c) 2017 Redox OS Developers<br>Authors: Jeremy Soller &lt;jackpot51@gmail.com&gt; | - |
| [`redox_users` 0.5.3](https://gitlab.redox-os.org/redox-os/users) | MIT | Copyright: Copyright (c) 2017 Jose Narvaez<br>Authors: Jose Narvaez &lt;goyox86@gmail.com&gt;; Wesley Hershberger &lt;mggmugginsmc@gmail.com&gt; | - |
| [`regex` 1.13.2](https://github.com/rust-lang/regex) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2014 The Rust Project Developers<br>Authors: The Rust Project Developers; Andrew Gallant &lt;jamslam@gmail.com&gt; | - |
| [`regex-automata` 0.4.19](https://github.com/rust-lang/regex) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2014 The Rust Project Developers<br>Authors: The Rust Project Developers; Andrew Gallant &lt;jamslam@gmail.com&gt; | - |
| [`regex-syntax` 0.8.12](https://github.com/rust-lang/regex) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2014 The Rust Project Developers<br>Authors: The Rust Project Developers; Andrew Gallant &lt;jamslam@gmail.com&gt; | N18 |
| [`renderdoc-sys` 1.1.0](https://github.com/ebkalderon/renderdoc-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2022 Eyal Kalderon<br>Authors: Eyal Kalderon &lt;ebkalderon@gmail.com&gt; | - |
| [`rfd` 0.18.0](https://github.com/PolyMeilex/rfd) | MIT | Copyright: Copyright (c) 2022 Bartłomiej Maryńczak<br>Authors: Poly &lt;marynczak.bartlomiej@gmail.com&gt; | N19 |
| [`ring` 0.17.14](https://github.com/briansmith/ring) | Apache-2.0, ISC<br>declared: `Apache-2.0 AND ISC` | Copyright: Copyright 2015-2025 Brian Smith; Copyright 2015-2020 the fiat-crypto authors; Copyright (c) 2009 The Go Authors. All rights reserved.; Copyright 2015 The Chromium Authors. All rights reserved. | N33, N34, N35, N36 |
| [`roxmltree` 0.21.3](https://github.com/RazrFalcon/roxmltree) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2018 Yevhenii Reizner<br>Authors: Yevhenii Reizner &lt;razrfalcon@gmail.com&gt; | - |
| [`rustc-hash` 1.1.0](https://github.com/rust-lang-nursery/rustc-hash) | MIT<br>declared: `Apache-2.0/MIT` | Authors: The Rust Project Developers | - |
| [`rustc-hash` 2.1.5](https://github.com/rust-lang/rustc-hash) | MIT<br>declared: `Apache-2.0 OR MIT` | Authors: The Rust Project Developers | - |
| [`rustc_version` 0.4.1](https://github.com/djc/rustc-version-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2016 The Rust Project Developers | - |
| [`rustix` 0.38.44](https://github.com/bytecodealliance/rustix) | MIT<br>declared: `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | Copyright: Copyrights in the `rustix` project are retained by their contributors.<br>Authors: Dan Gohman &lt;dev@sunfishcode.online&gt;; Jakub Konka &lt;kubkon@jakubkonka.com&gt; | N20 |
| [`rustix` 1.1.7](https://github.com/bytecodealliance/rustix) | MIT<br>declared: `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | Copyright: Copyrights in the `rustix` project are retained by their contributors.<br>Authors: Dan Gohman &lt;dev@sunfishcode.online&gt;; Jakub Konka &lt;kubkon@jakubkonka.com&gt; | N20 |
| [`rustls` 0.23.49](https://github.com/rustls/rustls) | MIT<br>declared: `Apache-2.0 OR ISC OR MIT` | Copyright: Copyright (c) 2016, Joseph Birr-Pixton &lt;jpixton@gmail.com&gt;; Copyright (c) 2016 Joseph Birr-Pixton &lt;jpixton@gmail.com&gt; | - |
| [`rustls-pki-types` 1.16.0](https://github.com/rustls/pki-types) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright 2023 Dirkjan Ochtman; Copyright (c) 2023 Dirkjan Ochtman &lt;dirkjan@ochtman.nl&gt; | - |
| [`rustls-webpki` 0.103.17](https://github.com/rustls/webpki) | ISC | Copyright: Copyright 2015 Brian Smith. | N37 |
| [`rustversion` 1.0.23](https://github.com/dtolnay/rustversion) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: David Tolnay &lt;dtolnay@gmail.com&gt; | - |
| [`rusty-fork` 0.3.1](https://github.com/altsysrq/rusty-fork) | MIT<br>declared: `MIT/Apache-2.0` | Copyright: Copyright (c) 2016 FullContact, Inc<br>Authors: Jason Lingle | - |
| [`schannel` 0.1.31](https://github.com/steffengy/schannel-rs) | MIT | Copyright: Copyright (c) 2015 steffengy<br>Authors: Steven Fackler &lt;sfackler@gmail.com&gt;; Steffen Butzer &lt;steffen.butzer@outlook.com&gt; | - |
| [`scoped-tls` 1.0.1](https://github.com/alexcrichton/scoped-tls) | MIT<br>declared: `MIT/Apache-2.0` | Copyright: Copyright (c) 2014 Alex Crichton<br>Authors: Alex Crichton &lt;alex@alexcrichton.com&gt; | - |
| [`scopeguard` 1.2.0](https://github.com/bluss/scopeguard) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2016-2019 Ulrik Sverdrup "bluss" and scopeguard developers<br>Authors: bluss | - |
| [`sctk-adwaita` 0.10.1](https://github.com/PolyMeilex/sctk-adwaita) | MIT | Copyright: Copyright (c) 2022 Bartłomiej Maryńczak<br>Authors: Poly &lt;marynczak.bartlomiej@gmail.com&gt; | - |
| [`security-framework` 3.7.0](https://github.com/kornelski/rust-security-framework) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2015 Steven Fackler<br>Authors: Steven Fackler &lt;sfackler@gmail.com&gt;; Kornel &lt;kornel@geekhood.net&gt; | - |
| [`security-framework-sys` 2.17.0](https://github.com/kornelski/rust-security-framework) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2015 Steven Fackler<br>Authors: Steven Fackler &lt;sfackler@gmail.com&gt;; Kornel &lt;kornel@geekhood.net&gt; | - |
| [`self_cell` 1.3.0](https://github.com/Voultapher/self_cell) | Apache-2.0<br>declared: `Apache-2.0 OR GPL-2.0-only` | Authors: Lukas Bergdoll &lt;lukas.bergdoll@gmail.com&gt; | - |
| [`semver` 1.0.28](https://github.com/dtolnay/semver) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: David Tolnay &lt;dtolnay@gmail.com&gt; | - |
| [`send_wrapper` 0.6.0](https://github.com/thk1/send_wrapper) | MIT<br>declared: `MIT/Apache-2.0` | Authors: Thomas Keh | - |
| [`serde` 1.0.230](https://github.com/serde-rs/serde) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: Erick Tryzelaar &lt;erick.tryzelaar@gmail.com&gt;; David Tolnay &lt;dtolnay@gmail.com&gt; | - |
| [`serde_core` 1.0.230](https://github.com/serde-rs/serde) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: Erick Tryzelaar &lt;erick.tryzelaar@gmail.com&gt;; David Tolnay &lt;dtolnay@gmail.com&gt; | - |
| [`serde_derive` 1.0.230](https://github.com/serde-rs/serde) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: Erick Tryzelaar &lt;erick.tryzelaar@gmail.com&gt;; David Tolnay &lt;dtolnay@gmail.com&gt; | - |
| [`serde_json` 1.0.157](https://github.com/serde-rs/json) | MIT<br>declared: `MIT OR Apache-2.0` | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`serde_repr` 0.1.21](https://github.com/dtolnay/serde-repr) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: David Tolnay &lt;dtolnay@gmail.com&gt; | - |
| [`sha2` 0.11.3](https://github.com/RustCrypto/hashes) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2016-2026 The RustCrypto Project Developers; Copyright (c) 2016 Artyom Pavlov; Copyright (c) 2009-2013 Mozilla Foundation; Copyright (c) 2006-2009 Graydon Hoare<br>Authors: RustCrypto Developers | - |
| [`shlex` 2.0.1](https://github.com/comex/rust-shlex) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright 2015 Nicholas Allegra (comex).; Copyright (c) 2015 Nicholas Allegra (comex).<br>Authors: comex &lt;comexk@gmail.com&gt;; Fenhl &lt;fenhl@fenhl.net&gt;; Adrian Taylor &lt;adetaylor@chromium.org&gt;; Alex Touchet &lt;alextouchet@outlook.com&gt;; Daniel Parks &lt;dp+git@oxidized.org&gt;; Garrett Berg &lt;googberg@gmail.com&gt; | N21 |
| [`signal-hook-registry` 1.4.9](https://github.com/vorner/signal-hook) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2017 tokio-jsonrpc developers<br>Authors: Michal 'vorner' Vaner &lt;vorner@vorner.cz&gt;; Masaki Hara &lt;ackie.h.gmai@gmail.com&gt; | - |
| [`simd-adler32` 0.3.10](https://github.com/mcountryman/simd-adler32) | MIT | Copyright: Copyright (c) [2021] [Marvin Countryman]<br>Authors: Marvin Countryman &lt;me@maar.vin&gt; | - |
| [`simd_cesu8` 1.2.1](https://github.com/seancroach/simd_cesu8) | MIT<br>declared: `Apache-2.0 OR MIT` | Authors: Sean C. Roach &lt;me@seancroach.dev&gt; | - |
| [`simdutf8` 0.1.5](https://github.com/rusticstuff/simdutf8) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: Hans Kratz &lt;hans@appfour.com&gt; | - |
| [`siphasher` 1.0.6](https://github.com/jedisct1/rust-siphash) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright 2012-2016 The Rust Project Developers.; Copyright 2016-2026 Frank Denis.<br>Authors: Frank Denis &lt;github@pureftpd.org&gt; | N22 |
| [`skrifa` 0.49.0](https://github.com/googlefonts/fontations) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2019 Fontations Developers | - |
| [`slab` 0.4.12](https://github.com/tokio-rs/slab) | MIT | Copyright: Copyright (c) 2019 Carl Lerche<br>Authors: Carl Lerche &lt;me@carllerche.com&gt; | - |
| [`slotmap` 1.1.1](https://github.com/orlp/slotmap) | Zlib | Copyright: Copyright (c) 2021 Orson Peters &lt;orsonpeters@gmail.com&gt;<br>Authors: Orson Peters &lt;orsonpeters@gmail.com&gt; | - |
| [`smallvec` 1.16.7](https://github.com/smallvec/smallvec) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2018 The Servo Project Developers<br>Authors: The Servo Project Developers | - |
| [`smithay-client-toolkit` 0.19.2](https://github.com/smithay/client-toolkit) | MIT | Copyright: Copyright (c) 2018 Victor Berger<br>Authors: Elinor Berger &lt;elinor@safaradeg.net&gt;; i509VCB &lt;mail@i509.me&gt;; Ashley Wulber &lt;ashley@system76.com&gt; | - |
| [`smithay-client-toolkit` 0.20.0](https://github.com/smithay/client-toolkit) | MIT | Copyright: Copyright (c) 2018 Victor Berger<br>Authors: Elinor Berger &lt;elinor@safaradeg.net&gt;; i509VCB &lt;mail@i509.me&gt;; Ashley Wulber &lt;ashley@system76.com&gt; | - |
| [`smithay-clipboard` 0.7.3](https://github.com/smithay/smithay-clipboard) | MIT | Copyright: Copyright (c) 2018 Lucas Timmins &amp; Victor Berger<br>Authors: Kirill Chibisov &lt;contact@kchibisov.com&gt;; Elinor Berger &lt;elinor@safaradeg.net&gt; | - |
| [`smol_str` 0.2.2](https://github.com/rust-analyzer/smol_str) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: Aleksey Kladov &lt;aleksey.kladov@gmail.com&gt; | - |
| [`spirv` 0.4.0+sdk-1.4.341.0](https://github.com/gfx-rs/rspirv) | Apache-2.0 | Authors: Lei Zhang &lt;antiagainst@gmail.com&gt; | - |
| [`stable_deref_trait` 1.2.1](https://github.com/storyyeller/stable_deref_trait) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2017 Robert Grosse<br>Authors: Robert Grosse &lt;n210241048576@gmail.com&gt; | - |
| [`static_assertions` 1.1.0](https://github.com/nvzqz/static-assertions-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2017 Nikolai Vazquez<br>Authors: Nikolai Vazquez | - |
| [`strict-num` 0.1.1](https://github.com/RazrFalcon/strict-num) | MIT | Copyright: Copyright (c) 2022 Yevhenii Reizner<br>Authors: Yevhenii Reizner &lt;razrfalcon@gmail.com&gt; | - |
| [`subtle` 2.6.1](https://github.com/dalek-cryptography/subtle) | BSD-3-Clause | Copyright: Copyright (c) 2016-2017 Isis Agora Lovecruft, Henry de Valence. All rights reserved.; Copyright (c) 2016-2024 Isis Agora Lovecruft. All rights reserved.<br>Authors: Isis Lovecruft &lt;isis@patternsinthevoid.net&gt;; Henry de Valence &lt;hdevalence@hdevalence.ca&gt; | - |
| [`syn` 2.0.119](https://github.com/dtolnay/syn) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: David Tolnay &lt;dtolnay@gmail.com&gt; | - |
| [`syn` 3.0.10](https://github.com/dtolnay/syn) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: David Tolnay &lt;dtolnay@gmail.com&gt; | - |
| [`synstructure` 0.14.0](https://github.com/mystor/synstructure) | MIT | Copyright: Copyright 2016 Nika Layzell<br>Authors: Nika Layzell &lt;nika@thelayzells.com&gt; | - |
| [`sys-locale` 0.3.2](https://github.com/1Password/sys-locale) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2021 1Password<br>Authors: 1Password | - |
| [`tempfile` 3.27.0](https://github.com/Stebalien/tempfile) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2015 Steven Allen<br>Authors: Steven Allen &lt;steven@stebalien.com&gt;; The Rust Project Developers; Ashley Mannix &lt;ashleymannix@live.com.au&gt;; Jason White &lt;me@jasonwhite.io&gt; | - |
| [`termcolor` 1.4.1](https://github.com/BurntSushi/termcolor) | MIT<br>declared: `Unlicense OR MIT` | Copyright: Copyright (c) 2015 Andrew Gallant<br>Authors: Andrew Gallant &lt;jamslam@gmail.com&gt; | N1 |
| [`thiserror` 1.0.69](https://github.com/dtolnay/thiserror) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: David Tolnay &lt;dtolnay@gmail.com&gt; | - |
| [`thiserror` 2.0.24](https://github.com/dtolnay/thiserror) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: David Tolnay &lt;dtolnay@gmail.com&gt; | - |
| [`thiserror-impl` 1.0.69](https://github.com/dtolnay/thiserror) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: David Tolnay &lt;dtolnay@gmail.com&gt; | - |
| [`thiserror-impl` 2.0.24](https://github.com/dtolnay/thiserror) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: David Tolnay &lt;dtolnay@gmail.com&gt; | - |
| [`tiff` 0.11.3](https://github.com/image-rs/image-tiff) | MIT | Copyright: Copyright (c) 2018 PistonDevelopers<br>Authors: The image-rs Developers | N23 |
| [`tiny-skia` 0.11.4](https://github.com/RazrFalcon/tiny-skia) | BSD-3-Clause | Copyright: Copyright (c) 2011 Google Inc. All rights reserved.; Copyright (c) 2020 Yevhenii Reizner All rights reserved.<br>Authors: Yevhenii Reizner &lt;razrfalcon@gmail.com&gt; | - |
| [`tiny-skia-path` 0.11.4](https://github.com/RazrFalcon/tiny-skia/tree/master/path) | BSD-3-Clause | Copyright: Copyright (c) 2011 Google Inc. All rights reserved.; Copyright (c) 2020 Yevhenii Reizner All rights reserved.<br>Authors: Yevhenii Reizner &lt;razrfalcon@gmail.com&gt; | - |
| [`tinystr` 0.8.5](https://github.com/unicode-org/icu4x) | Unicode-3.0 | Copyright: Copyright © 2020-2024 Unicode, Inc.<br>Authors: The ICU4X Project Developers | - |
| [`tokio` 1.55.0](https://github.com/tokio-rs/tokio) | MIT | Copyright: Copyright (c) Tokio Contributors<br>Authors: Tokio Contributors &lt;team@tokio.rs&gt; | - |
| [`toml_datetime` 1.1.3+spec-1.1.0](https://github.com/toml-rs/toml) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Individual contributors | - |
| [`toml_edit` 0.25.22+spec-1.1.0](https://github.com/toml-rs/toml) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Individual contributors | - |
| [`toml_parser` 1.1.7+spec-1.1.0](https://github.com/toml-rs/toml) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Individual contributors | - |
| [`tracing` 0.1.45](https://github.com/tokio-rs/tracing) | MIT | Copyright: Copyright (c) 2019 Tokio Contributors<br>Authors: Eliza Weisman &lt;eliza@buoyant.io&gt;; Tokio Contributors &lt;team@tokio.rs&gt; | - |
| [`tracing-attributes` 0.1.32](https://github.com/tokio-rs/tracing) | MIT | Copyright: Copyright (c) 2019 Tokio Contributors<br>Authors: Tokio Contributors &lt;team@tokio.rs&gt;; Eliza Weisman &lt;eliza@buoyant.io&gt;; David Barsky &lt;dbarsky@amazon.com&gt; | - |
| [`tracing-core` 0.1.37](https://github.com/tokio-rs/tracing) | MIT | Copyright: Copyright (c) 2019 Tokio Contributors<br>Authors: Tokio Contributors &lt;team@tokio.rs&gt; | N24 |
| [`tree_magic_mini` 3.2.2](https://github.com/mbrubeck/tree_magic) | MIT | Copyright: Copyright (c) 2017 Aaron Hancock<br>Authors: Matt Brubeck &lt;mbrubeck@limpet.net&gt;; Allison Hancock &lt;aahancoc@umich.edu&gt; | - |
| [`ttf-parser` 0.25.1](https://github.com/harfbuzz/ttf-parser) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2018 Yevhenii Reizner<br>Authors: Caleb Maclennan &lt;caleb@alerque.com&gt;; Laurenz Stampfl &lt;laurenz.stampfl@gmail.com&gt;; Yevhenii Reizner &lt;razrfalcon@gmail.com&gt;; ╪«╪º┘ä╪» ╪¡╪│┘å┘è (Khaled Hosny) &lt;khaled@aliftype.com&gt; | - |
| [`type-map` 0.5.1](https://github.com/kardeiz/type-map) | MIT<br>declared: `MIT/Apache-2.0` | Copyright: Copyright (c) 2022 Jacob Brown<br>Authors: Jacob Brown &lt;kardeiz@gmail.com&gt; | - |
| [`typenum` 1.20.1](https://github.com/paholg/typenum) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2014 Paho Lurie-Gregg | - |
| [`uds_windows` 1.2.1](https://github.com/haraldh/rust_uds_windows) | MIT | Copyright: Copyright (c) Microsoft Corporation. All rights reserved.<br>Authors: Azure IoT Edge Devs; Harald Hoyer &lt;harald@redhat.com&gt; | - |
| [`unarray` 0.1.4](https://github.com/cameron1024/unarray) | MIT<br>declared: `MIT OR Apache-2.0` | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`unicode-general-category` 1.1.0](https://github.com/yeslogic/unicode-general-category) | Apache-2.0 | Authors: YesLogic Pty. Ltd. &lt;info@yeslogic.com&gt; | - |
| [`unicode-ident` 1.0.27](https://github.com/dtolnay/unicode-ident) | MIT, Unicode-3.0<br>declared: `(MIT OR Apache-2.0) AND Unicode-3.0` | Copyright: Copyright © 1991-2023 Unicode, Inc.<br>Authors: David Tolnay &lt;dtolnay@gmail.com&gt; | - |
| [`unicode-properties` 0.1.5](https://github.com/unicode-rs/unicode-properties) | MIT, Unicode-3.0<br>declared: `(MIT OR Apache-2.0) AND Unicode-3.0` | Copyright: Copyright (c) 2015 The Rust Project Developers; Copyright © 1991-2026 Unicode, Inc.<br>Authors: Charles Lew &lt;crlf0710@gmail.com&gt;; Manish Goregaokar &lt;manishsmail@gmail.com&gt; | N25 |
| [`unicode-script` 0.5.9](https://github.com/unicode-rs/unicode-script) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2019 Manish Goregaokar<br>Authors: Manish Goregaokar &lt;manishsmail@gmail.com&gt; | - |
| [`unicode-segmentation` 1.14.0](https://github.com/unicode-rs/unicode-segmentation) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2015 The Rust Project Developers<br>Authors: kwantam &lt;kwantam@gmail.com&gt;; Manish Goregaokar &lt;manishsmail@gmail.com&gt; | N25 |
| [`unicode-width` 0.2.3](https://github.com/unicode-rs/unicode-width) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2015 The Rust Project Developers<br>Authors: kwantam &lt;kwantam@gmail.com&gt;; Manish Goregaokar &lt;manishsmail@gmail.com&gt; | N25 |
| [`untrusted` 0.9.0](https://github.com/briansmith/untrusted) | ISC | Copyright: Copyright 2015-2016 Brian Smith.<br>Authors: Brian Smith &lt;brian@briansmith.org&gt; | N38 |
| [`ureq` 3.6.1](https://github.com/algesten/ureq) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2019 Martin Algesten<br>Authors: Martin Algesten &lt;martin@algesten.se&gt;; Jacob Hoffman-Andrews &lt;ureq@hoffman-andrews.com&gt; | - |
| [`ureq-proto` 0.7.3](https://github.com/algesten/ureq-proto) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright 2022 Martin Algesten<br>Authors: Martin Algesten &lt;martin@algesten.se&gt; | - |
| [`url` 2.5.9](https://github.com/servo/rust-url) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2013-2025 The rust-url developers<br>Authors: The rust-url developers | - |
| [`utf8-zero` 0.8.1](https://github.com/algesten/utf8-zero) | MIT<br>declared: `MIT OR Apache-2.0` | Authors: Simon Sapin &lt;simon.sapin@exyr.org&gt;; Martin Algesten &lt;martin@algesten.se&gt; | - |
| [`utf8_iter` 1.1.0](https://github.com/hsivonen/utf8_iter) | MIT<br>declared: `Apache-2.0 OR MIT` | Copyright: Copyright Mozilla Foundation<br>Authors: Henri Sivonen &lt;hsivonen@hsivonen.fi&gt; | N26 |
| [`utf8parse` 0.2.2](https://github.com/alacritty/vte) | MIT<br>declared: `Apache-2.0 OR MIT` | Copyright: Copyright (c) 2016 Joe Wilm<br>Authors: Joe Wilm &lt;joe@jwilm.com&gt;; Christian Duerr &lt;contact@christianduerr.com&gt; | - |
| [`utf_types` 1.0.0](https://github.com/hsivonen/utf_types) | MIT<br>declared: `Apache-2.0 OR MIT` | Copyright: Copyright Mozilla Foundation<br>Authors: Henri Sivonen &lt;hsivonen@hsivonen.fi&gt; | N27 |
| [`uuid` 1.30.0](https://github.com/uuid-rs/uuid) | MIT<br>declared: `Apache-2.0 OR MIT` | Copyright: Copyright (c) 2014 The Rust Project Developers; Copyright (c) 2018 Ashley Mannix, Christopher Armstrong, Dylan DPC, Hunar Roop Kahlon | - |
| [`vcpkg` 0.2.15](https://github.com/mcgoo/vcpkg-rs) | MIT<br>declared: `MIT/Apache-2.0` | Copyright: Copyright (c) 2017 Jim McGrath<br>Authors: Jim McGrath &lt;jimmc2@gmail.com&gt; | - |
| [`vello_common` 0.4.0](https://github.com/linebender/vello) | MIT<br>declared: `Apache-2.0 OR MIT` | Copyright: Copyright 2020 the Vello Authors | - |
| [`vello_cpu` 0.4.0](https://github.com/linebender/vello) | MIT<br>declared: `Apache-2.0 OR MIT` | Copyright: Copyright 2020 the Vello Authors | - |
| [`version_check` 0.9.5](https://github.com/SergioBenitez/version_check) | MIT<br>declared: `MIT/Apache-2.0` | Copyright: Copyright (c) 2017-2018 Sergio Benitez<br>Authors: Sergio Benitez &lt;sb@sergio.bz&gt; | - |
| [`wait-timeout` 0.2.1](https://github.com/alexcrichton/wait-timeout) | MIT<br>declared: `MIT/Apache-2.0` | Copyright: Copyright (c) 2014 Alex Crichton<br>Authors: Alex Crichton &lt;alex@alexcrichton.com&gt; | - |
| [`wasi` 0.11.1+wasi-snapshot-preview1](https://github.com/bytecodealliance/wasi) | MIT<br>declared: `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | Authors: The Cranelift Project Developers | - |
| [`wasm-bindgen` 0.2.130](https://github.com/wasm-bindgen/wasm-bindgen) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2014 Alex Crichton<br>Authors: The wasm-bindgen Developers | - |
| [`wasm-bindgen-futures` 0.4.80](https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/futures) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2014 Alex Crichton<br>Authors: The wasm-bindgen Developers | - |
| [`wasm-bindgen-macro` 0.2.130](https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/macro) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2014 Alex Crichton<br>Authors: The wasm-bindgen Developers | - |
| [`wasm-bindgen-macro-support` 0.2.130](https://github.com/wasm-bindgen/wasm-bindgen/tree/main/crates/macro-support) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2014 Alex Crichton<br>Authors: The wasm-bindgen Developers | - |
| [`wasm-bindgen-shared` 0.2.130](https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/shared) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2014 Alex Crichton<br>Authors: The wasm-bindgen Developers | - |
| [`wayland-backend` 0.3.17](https://github.com/smithay/wayland-rs) | MIT | Copyright: Copyright (c) 2015 Elinor Berger<br>Authors: Elinor Berger &lt;elinor@safaradeg.net&gt; | - |
| [`wayland-client` 0.31.15](https://github.com/smithay/wayland-rs) | MIT | Copyright: Copyright (c) 2015 Elinor Berger<br>Authors: Elinor Berger &lt;elinor@safaradeg.net&gt; | - |
| [`wayland-csd-frame` 0.3.0](https://github.com/rust-windowing/wayland-csd-frame) | MIT | Copyright: Copyright (c) 2023 Kirill Chibisov<br>Authors: Kirill Chibisov &lt;contact@kchibisov.com&gt; | - |
| [`wayland-cursor` 0.31.14](https://github.com/smithay/wayland-rs) | MIT | Copyright: Copyright (c) 2015 Elinor Berger<br>Authors: Elinor Berger &lt;elinor@safaradeg.net&gt; | - |
| [`wayland-protocols` 0.32.12](https://github.com/smithay/wayland-rs) | MIT | Copyright: Copyright (c) 2015 Elinor Berger<br>Authors: Elinor Berger &lt;elinor@safaradeg.net&gt; | N28 |
| [`wayland-protocols-experimental` 20250721.0.1](https://github.com/smithay/wayland-rs) | MIT | Copyright: Copyright (c) 2015 Elinor Berger<br>Authors: Elinor Berger &lt;elinor@safaradeg.net&gt; | - |
| [`wayland-protocols-misc` 0.3.12](https://github.com/smithay/wayland-rs) | MIT | Copyright: Copyright (c) 2015 Elinor Berger<br>Authors: Elinor Berger &lt;elinor@safaradeg.net&gt; | - |
| [`wayland-protocols-plasma` 0.3.12](https://github.com/smithay/wayland-rs) | MIT | Copyright: Copyright (c) 2015 Elinor Berger<br>Authors: Elinor Berger &lt;elinor@safaradeg.net&gt; | N29 |
| [`wayland-protocols-wlr` 0.3.12](https://github.com/smithay/wayland-rs) | MIT | Copyright: Copyright (c) 2015 Elinor Berger<br>Authors: Elinor Berger &lt;elinor@safaradeg.net&gt; | - |
| [`wayland-scanner` 0.31.11](https://github.com/smithay/wayland-rs) | MIT | Copyright: Copyright (c) 2015 Elinor Berger<br>Authors: Elinor Berger &lt;elinor@safaradeg.net&gt; | - |
| [`wayland-sys` 0.31.11](https://github.com/smithay/wayland-rs) | MIT | Copyright: Copyright (c) 2015 Elinor Berger<br>Authors: Elinor Berger &lt;elinor@safaradeg.net&gt; | - |
| [`web-sys` 0.3.107](https://github.com/wasm-bindgen/wasm-bindgen/tree/master/crates/web-sys) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2014 Alex Crichton<br>Authors: The wasm-bindgen Developers | - |
| [`web-time` 1.1.0](https://github.com/daxpedda/web-time) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2023 dAxpeDDa | - |
| [`webbrowser` 1.2.8](https://github.com/amodm/webbrowser-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2015-2022 Amod Malviya<br>Authors: Amod Malviya @amodm | - |
| [`webpki-root-certs` 1.0.12](https://github.com/rustls/webpki-roots) | CDLA-Permissive-2.0 | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`webpki-roots` 1.0.12](https://github.com/rustls/webpki-roots) | CDLA-Permissive-2.0 | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`weezl` 0.1.12](https://github.com/image-rs/weezl) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) HeroicKatora 2020<br>Authors: The image-rs Developers | - |
| [`wgpu` 30.0.2](https://github.com/gfx-rs/wgpu) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2025 The gfx-rs developers<br>Authors: gfx-rs developers | - |
| [`wgpu-core` 30.0.2](https://github.com/gfx-rs/wgpu) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2025 The gfx-rs developers<br>Authors: gfx-rs developers | - |
| [`wgpu-core-deps-apple` 30.0.2](https://github.com/gfx-rs/wgpu) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2025 The gfx-rs developers<br>Authors: gfx-rs developers | - |
| [`wgpu-core-deps-emscripten` 30.0.2](https://github.com/gfx-rs/wgpu) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2025 The gfx-rs developers<br>Authors: gfx-rs developers | - |
| [`wgpu-core-deps-wasm` 30.0.2](https://github.com/gfx-rs/wgpu) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2025 The gfx-rs developers<br>Authors: gfx-rs developers | - |
| [`wgpu-core-deps-windows-linux-android` 30.0.2](https://github.com/gfx-rs/wgpu) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2025 The gfx-rs developers<br>Authors: gfx-rs developers | - |
| [`wgpu-hal` 30.0.2](https://github.com/gfx-rs/wgpu) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2025 The gfx-rs developers<br>Authors: gfx-rs developers | - |
| [`wgpu-naga-bridge` 30.0.2](https://github.com/gfx-rs/wgpu) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2025 The gfx-rs developers<br>Authors: gfx-rs developers | - |
| [`wgpu-types` 30.0.2](https://github.com/gfx-rs/wgpu) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2025 The gfx-rs developers<br>Authors: gfx-rs developers | - |
| [`winapi-util` 0.1.11](https://github.com/BurntSushi/winapi-util) | MIT<br>declared: `Unlicense OR MIT` | Copyright: Copyright (c) 2017 Andrew Gallant<br>Authors: Andrew Gallant &lt;jamslam@gmail.com&gt; | N1 |
| [`windows` 0.62.2](https://github.com/microsoft/windows-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Microsoft Corporation. | - |
| [`windows-collections` 0.3.2](https://github.com/microsoft/windows-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Microsoft Corporation. | - |
| [`windows-core` 0.62.2](https://github.com/microsoft/windows-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Microsoft Corporation. | - |
| [`windows-future` 0.3.2](https://github.com/microsoft/windows-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Microsoft Corporation. | - |
| [`windows-implement` 0.60.2](https://github.com/microsoft/windows-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Microsoft Corporation. | - |
| [`windows-interface` 0.59.3](https://github.com/microsoft/windows-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Microsoft Corporation. | - |
| [`windows-link` 0.100.0](https://github.com/microsoft/windows-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Microsoft Corporation. | - |
| [`windows-link` 0.101.0](https://github.com/microsoft/windows-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Microsoft Corporation. | - |
| [`windows-link` 0.2.1](https://github.com/microsoft/windows-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Microsoft Corporation. | - |
| [`windows-numerics` 0.3.1](https://github.com/microsoft/windows-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Microsoft Corporation. | - |
| [`windows-result` 0.4.1](https://github.com/microsoft/windows-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Microsoft Corporation. | - |
| [`windows-strings` 0.5.1](https://github.com/microsoft/windows-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Microsoft Corporation. | - |
| [`windows-sys` 0.101.0](https://github.com/microsoft/windows-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Microsoft Corporation. | - |
| [`windows-sys` 0.52.0](https://github.com/microsoft/windows-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Microsoft Corporation.<br>Authors: Microsoft | - |
| [`windows-sys` 0.59.0](https://github.com/microsoft/windows-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Microsoft Corporation.<br>Authors: Microsoft | - |
| [`windows-sys` 0.61.2](https://github.com/microsoft/windows-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Microsoft Corporation. | - |
| [`windows-targets` 0.52.6](https://github.com/microsoft/windows-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Microsoft Corporation.<br>Authors: Microsoft | - |
| [`windows-threading` 0.2.1](https://github.com/microsoft/windows-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Microsoft Corporation. | - |
| [`windows_aarch64_gnullvm` 0.52.6](https://github.com/microsoft/windows-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Microsoft Corporation.<br>Authors: Microsoft | - |
| [`windows_aarch64_msvc` 0.52.6](https://github.com/microsoft/windows-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Microsoft Corporation.<br>Authors: Microsoft | - |
| [`windows_i686_gnu` 0.52.6](https://github.com/microsoft/windows-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Microsoft Corporation.<br>Authors: Microsoft | - |
| [`windows_i686_gnullvm` 0.52.6](https://github.com/microsoft/windows-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Microsoft Corporation.<br>Authors: Microsoft | - |
| [`windows_i686_msvc` 0.52.6](https://github.com/microsoft/windows-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Microsoft Corporation.<br>Authors: Microsoft | - |
| [`windows_x86_64_gnu` 0.52.6](https://github.com/microsoft/windows-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Microsoft Corporation.<br>Authors: Microsoft | - |
| [`windows_x86_64_gnullvm` 0.52.6](https://github.com/microsoft/windows-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Microsoft Corporation.<br>Authors: Microsoft | - |
| [`windows_x86_64_msvc` 0.52.6](https://github.com/microsoft/windows-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) Microsoft Corporation.<br>Authors: Microsoft | - |
| [`winit` 0.30.13](https://github.com/rust-windowing/winit) | Apache-2.0 | Authors: The winit contributors; Pierre Krieger &lt;pierre.krieger1708@gmail.com&gt; | - |
| [`winnow` 1.0.5](https://github.com/winnow-rs/winnow) | MIT | Authors and contributors of the package (not separately declared in its packaged files). | - |
| [`wl-clipboard-rs` 0.9.5](https://github.com/YaLTeR/wl-clipboard-rs) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright (c) 2019 Ivan Molodetskikh<br>Authors: Ivan Molodetskikh &lt;yalterz@gmail.com&gt; | - |
| [`writeable` 0.6.4](https://github.com/unicode-org/icu4x) | Unicode-3.0 | Copyright: Copyright © 2020-2024 Unicode, Inc.<br>Authors: The ICU4X Project Developers | - |
| [`x11-dl` 2.21.0](https://github.com/AltF02/x11-rs.git) | MIT | Authors: daggerbot &lt;daggerbot@gmail.com&gt;; Erle Pereira &lt;erle@erlepereira.com&gt;; AltF02 &lt;contact@altf2.dev&gt; | - |
| [`x11rb` 0.13.2](https://github.com/psychon/x11rb) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright 2019 x11rb Contributers<br>Authors: Uli Schlachter &lt;psychon@znc.in&gt;; Eduardo S├ínchez Mu├▒oz &lt;eduardosm-dev@e64.io&gt;; notgull &lt;jtnunley01@gmail.com&gt; | - |
| [`x11rb-protocol` 0.13.2](https://github.com/psychon/x11rb) | MIT<br>declared: `MIT OR Apache-2.0` | Copyright: Copyright 2019 x11rb Contributers<br>Authors: Uli Schlachter &lt;psychon@znc.in&gt;; Eduardo S├ínchez Mu├▒oz &lt;eduardosm-dev@e64.io&gt;; notgull &lt;jtnunley01@gmail.com&gt; | - |
| [`xcursor` 0.3.12](https://github.com/esposm03/xcursor-rs) | MIT | Copyright: Copyright (c) 2020 Samuele Esposito<br>Authors: Samuele Esposito | - |
| [`xkbcommon-dl` 0.4.2](https://github.com/rust-windowing/xkbcommon-dl) | MIT | Copyright: Copyright (c) 2023 Kirill Chibisov<br>Authors: Francesca Frangipane &lt;francesca@comfysoft.net&gt; | - |
| [`xkeysym` 0.2.1](https://github.com/notgull/xkeysym) | MIT<br>declared: `MIT OR Apache-2.0 OR Zlib` | Copyright: Copyright (c) 2022-2023 John Nunley<br>Authors: John Nunley &lt;jtnunley01@gmail.com&gt; | - |
| [`xml-rs` 0.8.29](https://github.com/kornelski/xml-rs) | MIT | Copyright: Copyright (c) 2014 Vladimir Matveev<br>Authors: Vladimir Matveev &lt;vmatveev@citrine.cc&gt; | - |
| [`yeslogic-fontconfig-sys` 6.0.2](https://github.com/yeslogic/fontconfig-rs) | MIT | Copyright: Copyright 2019 YesLogic Pty. Ltd.; Copyright 2016 Manuel Reinhardt; Copyright 2014 Austin Bonander; Copyright 2013 The Servo Project Developers.<br>Authors: Austin Bonander &lt;austin.bonander@gmail.com&gt;; The Servo Project Developers; YesLogic Pty. Ltd. &lt;info@yeslogic.com&gt; | - |
| [`yoke` 0.8.4](https://github.com/unicode-org/icu4x) | Unicode-3.0 | Copyright: Copyright © 2020-2024 Unicode, Inc.<br>Authors: Manish Goregaokar &lt;manishsmail@gmail.com&gt; | - |
| [`yoke-derive` 0.8.4](https://github.com/unicode-org/icu4x) | Unicode-3.0 | Copyright: Copyright © 2020-2024 Unicode, Inc.<br>Authors: Manish Goregaokar &lt;manishsmail@gmail.com&gt; | - |
| [`zbus` 5.19.0](https://github.com/z-galaxy/zbus) | MIT | Copyright: Copyright (c) 2024 Zeeshan Ali Khan &amp; zbus contributors<br>Authors: Zeeshan Ali Khan &lt;zeeshanak@gnome.org&gt; | - |
| [`zbus-lockstep` 0.5.2](https://github.com/luukvanderduim/zbus-lockstep) | MIT | Authors: Luuk van der Duim &lt;luukvanderduim@gmail.com&gt;; Tait Hoyem&lt;tait@tait.tech&gt; | - |
| [`zbus-lockstep-macros` 0.5.2](https://github.com/luukvanderduim/zbus-lockstep) | MIT | Authors: Luuk van der Duim &lt;luukvanderduim@gmail.com&gt; | - |
| [`zbus_macros` 5.19.0](https://github.com/z-galaxy/zbus) | MIT | Copyright: Copyright (c) 2024 Zeeshan Ali Khan &amp; zbus contributors<br>Authors: Marc-Andr├⌐ Lureau &lt;marcandre.lureau@redhat.com&gt;; Zeeshan Ali Khan &lt;zeeshanak@gnome.org&gt; | - |
| [`zbus_names` 4.3.5](https://github.com/z-galaxy/zbus) | MIT | Copyright: Copyright (c) 2024 Zeeshan Ali Khan &amp; zbus contributors<br>Authors: Zeeshan Ali Khan &lt;zeeshanak@gnome.org&gt; | - |
| [`zbus_xml` 5.1.0](https://github.com/z-galaxy/zbus) | MIT | Copyright: Copyright (c) 2024 Zeeshan Ali Khan &amp; zbus contributors<br>Authors: Zeeshan Ali Khan &lt;zeeshanak@gnome.org&gt; | - |
| [`zcheapstr` 1.4.0](https://github.com/z-galaxy/zcheapstr) | MIT | Copyright: Copyright (c) 2026 Zeeshan Ali Khan &amp; zcheapstr contributors<br>Authors: Zeeshan Ali Khan &lt;zeeshanak@gnome.org&gt; | - |
| [`zerocopy` 0.8.66](https://github.com/google/zerocopy) | MIT<br>declared: `BSD-2-Clause OR Apache-2.0 OR MIT` | Copyright: Copyright 2019 The Fuchsia Authors.; Copyright 2023 The Fuchsia Authors | - |
| [`zerocopy-derive` 0.8.66](https://github.com/google/zerocopy) | MIT<br>declared: `BSD-2-Clause OR Apache-2.0 OR MIT` | Copyright: Copyright 2019 The Fuchsia Authors.; Copyright 2023 The Fuchsia Authors | - |
| [`zerofrom` 0.1.8](https://github.com/unicode-org/icu4x) | Unicode-3.0 | Copyright: Copyright © 2020-2024 Unicode, Inc.<br>Authors: The ICU4X Project Developers | - |
| [`zerofrom-derive` 0.1.8](https://github.com/unicode-org/icu4x) | Unicode-3.0 | Copyright: Copyright © 2020-2024 Unicode, Inc.<br>Authors: Manish Goregaokar &lt;manishsmail@gmail.com&gt; | - |
| [`zeroize` 1.9.2](https://github.com/RustCrypto/utils) | MIT<br>declared: `Apache-2.0 OR MIT` | Copyright: Copyright (c) 2018-2026 The RustCrypto Project Developers<br>Authors: The RustCrypto Project Developers | - |
| [`zerotrie` 0.2.5](https://github.com/unicode-org/icu4x) | Unicode-3.0 | Copyright: Copyright © 2020-2024 Unicode, Inc.<br>Authors: The ICU4X Project Developers | - |
| [`zerovec` 0.11.9](https://github.com/unicode-org/icu4x) | Unicode-3.0 | Copyright: Copyright © 2020-2024 Unicode, Inc.<br>Authors: The ICU4X Project Developers | - |
| [`zerovec-derive` 0.11.7](https://github.com/unicode-org/icu4x) | Unicode-3.0 | Copyright: Copyright © 2020-2024 Unicode, Inc.<br>Authors: Manish Goregaokar &lt;manishsmail@gmail.com&gt; | - |
| [`zlib-rs` 0.6.10](https://github.com/trifectatechfoundation/zlib-rs) | Zlib | Copyright: (C) 2024 Trifecta Tech Foundation | - |
| [`zmij` 1.0.23](https://github.com/dtolnay/zmij) | MIT | Authors: David Tolnay &lt;dtolnay@gmail.com&gt; | - |
| [`zune-core` 0.5.6](https://github.com/etemesi254/zune-image) | MIT<br>declared: `MIT OR Apache-2.0 OR Zlib` | Copyright: Copyright (c) zune-image developers | - |
| [`zune-jpeg` 0.5.19](https://github.com/etemesi254/zune-image/tree/dev/crates/zune-jpeg) | MIT<br>declared: `MIT OR Apache-2.0 OR Zlib` | Copyright: Copyright (c) zune-image developers<br>Authors: caleb &lt;etemesicaleb@gmail.com&gt; | - |
| [`zvariant` 5.15.1](https://github.com/z-galaxy/zbus) | MIT | Copyright: Copyright (c) 2024 Zeeshan Ali Khan &amp; zbus contributors<br>Authors: Zeeshan Ali Khan &lt;zeeshanak@gnome.org&gt; | - |
| [`zvariant_derive` 5.15.1](https://github.com/z-galaxy/zbus) | MIT | Copyright: Copyright (c) 2024 Zeeshan Ali Khan &amp; zbus contributors<br>Authors: Zeeshan Ali Khan &lt;zeeshanak@gnome.org&gt; | - |
| [`zvariant_utils` 4.2.0](https://github.com/z-galaxy/zbus) | MIT | Authors: Zeeshan Ali Khan &lt;zeeshanak@gnome.org&gt;; turbocooler &lt;turbocooler@cocaine.ninja&gt; | - |

`option-ext` 0.2.0 is under MPL-2.0. Its source code is available from
https://github.com/soc/option-ext and
https://crates.io/crates/option-ext/0.2.0 and is used unmodified.
`epaint_default_fonts` 0.38.1 bundles fonts; those are covered in Bundled
fonts above and in Appendix A.

## Additional third-party notices

The notices below are reproduced verbatim from dependency packages. They
supplement the per-crate attributions and the licence texts in Appendix A.

### Notice N1: `COPYING`

Applies to: `aho-corasick 1.1.5`, `jiff 1.1.1`, `jiff-core 1.1.1`, `jiff-static 1.1.1`, `memchr 2.8.4`, `termcolor 1.4.1`, `winapi-util 0.1.11`.

~~~~text
This project is dual-licensed under the Unlicense and MIT licenses.

You may use this code under the terms of either license.
~~~~

### Notice N2: `LICENSE`

Applies to: `android-activity 0.6.1`.

~~~~text
# License

## GameActivity

The third-party glue code, under the game-activity-csrc/ directory is covered by
the Apache 2.0 license only:

Apache License, Version 2.0 (LICENSE-APACHE or <http://www.apache.org/licenses/LICENSE-2.0>)

## SDK Documentation

Documentation for APIs that are direct bindings of Android platform APIs are covered
by the Apache 2.0 license only:

Apache License, Version 2.0 (LICENSE-APACHE or <http://www.apache.org/licenses/LICENSE-2.0>)

## android-activity

All other code is dual-licensed under either

- MIT License (LICENSE-MIT or <http://opensource.org/licenses/MIT>)
- Apache License, Version 2.0 (LICENSE-APACHE or <http://www.apache.org/licenses/LICENSE-2.0>)

at your option.
~~~~

### Notice N3: `LICENSE-APACHE`

Applies to: `android_system_properties 0.1.7`.

~~~~text
Copyright 2016 Nicolas Silva

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
~~~~

### Notice N4: `LICENSE-THIRD-PARTY`

Applies to: `atomic-waker 1.1.2`, `futures-lite 2.7.0`.

~~~~text
===============================================================================

Copyright (c) 2016 Alex Crichton
Copyright (c) 2017 The Tokio Authors

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

	http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.

===============================================================================

Copyright (c) 2016 Alex Crichton
Copyright (c) 2017 The Tokio Authors

Permission is hereby granted, free of charge, to any
person obtaining a copy of this software and associated
documentation files (the "Software"), to deal in the
Software without restriction, including without
limitation the rights to use, copy, modify, merge,
publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software
is furnished to do so, subject to the following
conditions:

The above copyright notice and this permission notice
shall be included in all copies or substantial portions
of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF
ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED
TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A
PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT
SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR
IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.
~~~~

### Notice N5: `NOTICES.md`

Applies to: `cfg_aliases 0.2.2`.

~~~~text
# 3rd Party Notices

The `cfg_aliases!` macro uses a lot of the code from [`tectonic_cfg_support::target_cfg!`] macro which is under the following license:

[`tectonic_cfg_support::target_cfg!`]: https://github.com/tectonic-typesetting/tectonic/blob/f2439b936470ad27bdf92882064bc4702ee01899/cfg_support/src/lib.rs#L166

    tectonic_cfg_support is licensed under the MIT License.

    Permission is hereby granted, free of charge, to any person obtaining a copy
    of this software and associated documentation files (the “Software”), to deal
    in the Software without restriction, including without limitation the rights
    to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
    copies of the Software, and to permit persons to whom the Software is
    furnished to do so, subject to the following conditions:

    The above copyright notice and this permission notice shall be included in all
    copies or substantial portions of the Software.

    THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
    IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
    FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
    AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
    LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
    OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
    SOFTWARE.
---
~~~~

### Notice N6: `COPYING`

Applies to: `cgl 0.3.2`.

~~~~text
Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
<LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
option. All files in the project carrying such notice may not be
copied, modified, or distributed except according to those terms.
~~~~

### Notice N7: `LICENSE.txt`

Applies to: `chrono 0.4.46`.

~~~~~text
Rust-chrono is dual-licensed under The MIT License [1] and
Apache 2.0 License [2]. Copyright (c) 2014--2026, Kang Seonghoon and
contributors.

Nota Bene: This is same as the Rust Project's own license.


[1]: <http://opensource.org/licenses/MIT>, which is reproduced below:

~~~~
The MIT License (MIT)

Copyright (c) 2014, Kang Seonghoon.

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.
~~~~


[2]: <http://www.apache.org/licenses/LICENSE-2.0>, which is reproduced below:

~~~~
                              Apache License
                        Version 2.0, January 2004
                     http://www.apache.org/licenses/

TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

1. Definitions.

   "License" shall mean the terms and conditions for use, reproduction,
   and distribution as defined by Sections 1 through 9 of this document.

   "Licensor" shall mean the copyright owner or entity authorized by
   the copyright owner that is granting the License.

   "Legal Entity" shall mean the union of the acting entity and all
   other entities that control, are controlled by, or are under common
   control with that entity. For the purposes of this definition,
   "control" means (i) the power, direct or indirect, to cause the
   direction or management of such entity, whether by contract or
   otherwise, or (ii) ownership of fifty percent (50%) or more of the
   outstanding shares, or (iii) beneficial ownership of such entity.

   "You" (or "Your") shall mean an individual or Legal Entity
   exercising permissions granted by this License.

   "Source" form shall mean the preferred form for making modifications,
   including but not limited to software source code, documentation
   source, and configuration files.

   "Object" form shall mean any form resulting from mechanical
   transformation or translation of a Source form, including but
   not limited to compiled object code, generated documentation,
   and conversions to other media types.

   "Work" shall mean the work of authorship, whether in Source or
   Object form, made available under the License, as indicated by a
   copyright notice that is included in or attached to the work
   (an example is provided in the Appendix below).

   "Derivative Works" shall mean any work, whether in Source or Object
   form, that is based on (or derived from) the Work and for which the
   editorial revisions, annotations, elaborations, or other modifications
   represent, as a whole, an original work of authorship. For the purposes
   of this License, Derivative Works shall not include works that remain
   separable from, or merely link (or bind by name) to the interfaces of,
   the Work and Derivative Works thereof.

   "Contribution" shall mean any work of authorship, including
   the original version of the Work and any modifications or additions
   to that Work or Derivative Works thereof, that is intentionally
   submitted to Licensor for inclusion in the Work by the copyright owner
   or by an individual or Legal Entity authorized to submit on behalf of
   the copyright owner. For the purposes of this definition, "submitted"
   means any form of electronic, verbal, or written communication sent
   to the Licensor or its representatives, including but not limited to
   communication on electronic mailing lists, source code control systems,
   and issue tracking systems that are managed by, or on behalf of, the
   Licensor for the purpose of discussing and improving the Work, but
   excluding communication that is conspicuously marked or otherwise
   designated in writing by the copyright owner as "Not a Contribution."

   "Contributor" shall mean Licensor and any individual or Legal Entity
   on behalf of whom a Contribution has been received by Licensor and
   subsequently incorporated within the Work.

2. Grant of Copyright License. Subject to the terms and conditions of
   this License, each Contributor hereby grants to You a perpetual,
   worldwide, non-exclusive, no-charge, royalty-free, irrevocable
   copyright license to reproduce, prepare Derivative Works of,
   publicly display, publicly perform, sublicense, and distribute the
   Work and such Derivative Works in Source or Object form.

3. Grant of Patent License. Subject to the terms and conditions of
   this License, each Contributor hereby grants to You a perpetual,
   worldwide, non-exclusive, no-charge, royalty-free, irrevocable
   (except as stated in this section) patent license to make, have made,
   use, offer to sell, sell, import, and otherwise transfer the Work,
   where such license applies only to those patent claims licensable
   by such Contributor that are necessarily infringed by their
   Contribution(s) alone or by combination of their Contribution(s)
   with the Work to which such Contribution(s) was submitted. If You
   institute patent litigation against any entity (including a
   cross-claim or counterclaim in a lawsuit) alleging that the Work
   or a Contribution incorporated within the Work constitutes direct
   or contributory patent infringement, then any patent licenses
   granted to You under this License for that Work shall terminate
   as of the date such litigation is filed.

4. Redistribution. You may reproduce and distribute copies of the
   Work or Derivative Works thereof in any medium, with or without
   modifications, and in Source or Object form, provided that You
   meet the following conditions:

   (a) You must give any other recipients of the Work or
       Derivative Works a copy of this License; and

   (b) You must cause any modified files to carry prominent notices
       stating that You changed the files; and

   (c) You must retain, in the Source form of any Derivative Works
       that You distribute, all copyright, patent, trademark, and
       attribution notices from the Source form of the Work,
       excluding those notices that do not pertain to any part of
       the Derivative Works; and

   (d) If the Work includes a "NOTICE" text file as part of its
       distribution, then any Derivative Works that You distribute must
       include a readable copy of the attribution notices contained
       within such NOTICE file, excluding those notices that do not
       pertain to any part of the Derivative Works, in at least one
       of the following places: within a NOTICE text file distributed
       as part of the Derivative Works; within the Source form or
       documentation, if provided along with the Derivative Works; or,
       within a display generated by the Derivative Works, if and
       wherever such third-party notices normally appear. The contents
       of the NOTICE file are for informational purposes only and
       do not modify the License. You may add Your own attribution
       notices within Derivative Works that You distribute, alongside
       or as an addendum to the NOTICE text from the Work, provided
       that such additional attribution notices cannot be construed
       as modifying the License.

   You may add Your own copyright statement to Your modifications and
   may provide additional or different license terms and conditions
   for use, reproduction, or distribution of Your modifications, or
   for any such Derivative Works as a whole, provided Your use,
   reproduction, and distribution of the Work otherwise complies with
   the conditions stated in this License.

5. Submission of Contributions. Unless You explicitly state otherwise,
   any Contribution intentionally submitted for inclusion in the Work
   by You to the Licensor shall be under the terms and conditions of
   this License, without any additional terms or conditions.
   Notwithstanding the above, nothing herein shall supersede or modify
   the terms of any separate license agreement you may have executed
   with Licensor regarding such Contributions.

6. Trademarks. This License does not grant permission to use the trade
   names, trademarks, service marks, or product names of the Licensor,
   except as required for reasonable and customary use in describing the
   origin of the Work and reproducing the content of the NOTICE file.

7. Disclaimer of Warranty. Unless required by applicable law or
   agreed to in writing, Licensor provides the Work (and each
   Contributor provides its Contributions) on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
   implied, including, without limitation, any warranties or conditions
   of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
   PARTICULAR PURPOSE. You are solely responsible for determining the
   appropriateness of using or redistributing the Work and assume any
   risks associated with Your exercise of permissions under this License.

8. Limitation of Liability. In no event and under no legal theory,
   whether in tort (including negligence), contract, or otherwise,
   unless required by applicable law (such as deliberate and grossly
   negligent acts) or agreed to in writing, shall any Contributor be
   liable to You for damages, including any direct, indirect, special,
   incidental, or consequential damages of any character arising as a
   result of this License or out of the use or inability to use the
   Work (including but not limited to damages for loss of goodwill,
   work stoppage, computer failure or malfunction, or any and all
   other commercial damages or losses), even if such Contributor
   has been advised of the possibility of such damages.

9. Accepting Warranty or Additional Liability. While redistributing
   the Work or Derivative Works thereof, You may choose to offer,
   and charge a fee for, acceptance of support, warranty, indemnity,
   or other liability obligations and/or rights consistent with this
   License. However, in accepting such obligations, You may act only
   on Your own behalf and on Your sole responsibility, not on behalf
   of any other Contributor, and only if You agree to indemnify,
   defend, and hold each Contributor harmless for any liability
   incurred by, or claims asserted against, such Contributor by reason
   of your accepting any such warranty or additional liability.

END OF TERMS AND CONDITIONS

APPENDIX: How to apply the Apache License to your work.

   To apply the Apache License to your work, attach the following
   boilerplate notice, with the fields enclosed by brackets "[]"
   replaced with your own identifying information. (Don't include
   the brackets!)  The text should be enclosed in the appropriate
   comment syntax for the file format. We also recommend that a
   file or class name and description of purpose be included on the
   same "printed page" as the copyright notice for easier
   identification within third-party archives.

Copyright [yyyy] [name of copyright owner]

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

	http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
~~~~
~~~~~

### Notice N8: `COPYRIGHT`

Applies to: `core-graphics 0.23.2`, `euclid 0.22.14`.

~~~~text
Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
<LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
option. All files in the project carrying such notice may not be
copied, modified, or distributed except according to those terms.
~~~~

### Notice N9: `LICENSE-LIBM-MIT`

Applies to: `dpi 0.1.2`.

~~~~text
rust-lang/libm as a whole is available for use under the MIT license:

------------------------------------------------------------------------------
Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
------------------------------------------------------------------------------

This Rust library contains the following copyrights:

    Copyright (c) 2018 Jorge Aparicio

Portions of this software are derived from third-party works licensed under
terms compatible with the above MIT license:

* musl libc https://www.musl-libc.org/. This library contains the following
  copyright:

      Copyright © 2005-2020 Rich Felker, et al.

* The CORE-MATH project https://core-math.gitlabpages.inria.fr/. CORE-MATH
  routines are available under the MIT license on a per-file basis.

The musl libc COPYRIGHT file also includes the following notice relevant to
math portions of the library:

------------------------------------------------------------------------------
Much of the math library code (src/math/* and src/complex/*) is
Copyright © 1993,2004 Sun Microsystems or
Copyright © 2003-2011 David Schultz or
Copyright © 2003-2009 Steven G. Kargl or
Copyright © 2003-2009 Bruce D. Evans or
Copyright © 2008 Stephen L. Moshier or
Copyright © 2017-2018 Arm Limited
and labelled as such in comments in the individual source files. All
have been licensed under extremely permissive terms.
------------------------------------------------------------------------------
~~~~

### Notice N10: `LICENSE-APACHE`

Applies to: `guillotiere 0.7.0`.

~~~~text
Copyright 2019 Nicolas Silva

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
~~~~

### Notice N11: `LICENSE.txt`

Applies to: `libm 0.2.16`.

~~~~text
rust-lang/libm as a whole is available for use under the MIT license:

------------------------------------------------------------------------------
Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
------------------------------------------------------------------------------

As a contributor, you agree that your code can be used under either the MIT
license or the Apache-2.0 license:

------------------------------------------------------------------------------
                                 Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/

   TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

   1. Definitions.

      "License" shall mean the terms and conditions for use, reproduction,
      and distribution as defined by Sections 1 through 9 of this document.

      "Licensor" shall mean the copyright owner or entity authorized by
      the copyright owner that is granting the License.

      "Legal Entity" shall mean the union of the acting entity and all
      other entities that control, are controlled by, or are under common
      control with that entity. For the purposes of this definition,
      "control" means (i) the power, direct or indirect, to cause the
      direction or management of such entity, whether by contract or
      otherwise, or (ii) ownership of fifty percent (50%) or more of the
      outstanding shares, or (iii) beneficial ownership of such entity.

      "You" (or "Your") shall mean an individual or Legal Entity
      exercising permissions granted by this License.

      "Source" form shall mean the preferred form for making modifications,
      including but not limited to software source code, documentation
      source, and configuration files.

      "Object" form shall mean any form resulting from mechanical
      transformation or translation of a Source form, including but
      not limited to compiled object code, generated documentation,
      and conversions to other media types.

      "Work" shall mean the work of authorship, whether in Source or
      Object form, made available under the License, as indicated by a
      copyright notice that is included in or attached to the work
      (an example is provided in the Appendix below).

      "Derivative Works" shall mean any work, whether in Source or Object
      form, that is based on (or derived from) the Work and for which the
      editorial revisions, annotations, elaborations, or other modifications
      represent, as a whole, an original work of authorship. For the purposes
      of this License, Derivative Works shall not include works that remain
      separable from, or merely link (or bind by name) to the interfaces of,
      the Work and Derivative Works thereof.

      "Contribution" shall mean any work of authorship, including
      the original version of the Work and any modifications or additions
      to that Work or Derivative Works thereof, that is intentionally
      submitted to Licensor for inclusion in the Work by the copyright owner
      or by an individual or Legal Entity authorized to submit on behalf of
      the copyright owner. For the purposes of this definition, "submitted"
      means any form of electronic, verbal, or written communication sent
      to the Licensor or its representatives, including but not limited to
      communication on electronic mailing lists, source code control systems,
      and issue tracking systems that are managed by, or on behalf of, the
      Licensor for the purpose of discussing and improving the Work, but
      excluding communication that is conspicuously marked or otherwise
      designated in writing by the copyright owner as "Not a Contribution."

      "Contributor" shall mean Licensor and any individual or Legal Entity
      on behalf of whom a Contribution has been received by Licensor and
      subsequently incorporated within the Work.

   2. Grant of Copyright License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      copyright license to reproduce, prepare Derivative Works of,
      publicly display, publicly perform, sublicense, and distribute the
      Work and such Derivative Works in Source or Object form.

   3. Grant of Patent License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      (except as stated in this section) patent license to make, have made,
      use, offer to sell, sell, import, and otherwise transfer the Work,
      where such license applies only to those patent claims licensable
      by such Contributor that are necessarily infringed by their
      Contribution(s) alone or by combination of their Contribution(s)
      with the Work to which such Contribution(s) was submitted. If You
      institute patent litigation against any entity (including a
      cross-claim or counterclaim in a lawsuit) alleging that the Work
      or a Contribution incorporated within the Work constitutes direct
      or contributory patent infringement, then any patent licenses
      granted to You under this License for that Work shall terminate
      as of the date such litigation is filed.

   4. Redistribution. You may reproduce and distribute copies of the
      Work or Derivative Works thereof in any medium, with or without
      modifications, and in Source or Object form, provided that You
      meet the following conditions:

      (a) You must give any other recipients of the Work or
          Derivative Works a copy of this License; and

      (b) You must cause any modified files to carry prominent notices
          stating that You changed the files; and

      (c) You must retain, in the Source form of any Derivative Works
          that You distribute, all copyright, patent, trademark, and
          attribution notices from the Source form of the Work,
          excluding those notices that do not pertain to any part of
          the Derivative Works; and

      (d) If the Work includes a "NOTICE" text file as part of its
          distribution, then any Derivative Works that You distribute must
          include a readable copy of the attribution notices contained
          within such NOTICE file, excluding those notices that do not
          pertain to any part of the Derivative Works, in at least one
          of the following places: within a NOTICE text file distributed
          as part of the Derivative Works; within the Source form or
          documentation, if provided along with the Derivative Works; or,
          within a display generated by the Derivative Works, if and
          wherever such third-party notices normally appear. The contents
          of the NOTICE file are for informational purposes only and
          do not modify the License. You may add Your own attribution
          notices within Derivative Works that You distribute, alongside
          or as an addendum to the NOTICE text from the Work, provided
          that such additional attribution notices cannot be construed
          as modifying the License.

      You may add Your own copyright statement to Your modifications and
      may provide additional or different license terms and conditions
      for use, reproduction, or distribution of Your modifications, or
      for any such Derivative Works as a whole, provided Your use,
      reproduction, and distribution of the Work otherwise complies with
      the conditions stated in this License.

   5. Submission of Contributions. Unless You explicitly state otherwise,
      any Contribution intentionally submitted for inclusion in the Work
      by You to the Licensor shall be under the terms and conditions of
      this License, without any additional terms or conditions.
      Notwithstanding the above, nothing herein shall supersede or modify
      the terms of any separate license agreement you may have executed
      with Licensor regarding such Contributions.

   6. Trademarks. This License does not grant permission to use the trade
      names, trademarks, service marks, or product names of the Licensor,
      except as required for reasonable and customary use in describing the
      origin of the Work and reproducing the content of the NOTICE file.

   7. Disclaimer of Warranty. Unless required by applicable law or
      agreed to in writing, Licensor provides the Work (and each
      Contributor provides its Contributions) on an "AS IS" BASIS,
      WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
      implied, including, without limitation, any warranties or conditions
      of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
      PARTICULAR PURPOSE. You are solely responsible for determining the
      appropriateness of using or redistributing the Work and assume any
      risks associated with Your exercise of permissions under this License.

   8. Limitation of Liability. In no event and under no legal theory,
      whether in tort (including negligence), contract, or otherwise,
      unless required by applicable law (such as deliberate and grossly
      negligent acts) or agreed to in writing, shall any Contributor be
      liable to You for damages, including any direct, indirect, special,
      incidental, or consequential damages of any character arising as a
      result of this License or out of the use or inability to use the
      Work (including but not limited to damages for loss of goodwill,
      work stoppage, computer failure or malfunction, or any and all
      other commercial damages or losses), even if such Contributor
      has been advised of the possibility of such damages.

   9. Accepting Warranty or Additional Liability. While redistributing
      the Work or Derivative Works thereof, You may choose to offer,
      and charge a fee for, acceptance of support, warranty, indemnity,
      or other liability obligations and/or rights consistent with this
      License. However, in accepting such obligations, You may act only
      on Your own behalf and on Your sole responsibility, not on behalf
      of any other Contributor, and only if You agree to indemnify,
      defend, and hold each Contributor harmless for any liability
      incurred by, or claims asserted against, such Contributor by reason
      of your accepting any such warranty or additional liability.

   END OF TERMS AND CONDITIONS

   APPENDIX: How to apply the Apache License to your work.

      To apply the Apache License to your work, attach the following
      boilerplate notice, with the fields enclosed by brackets "[]"
      replaced with your own identifying information. (Don't include
      the brackets!)  The text should be enclosed in the appropriate
      comment syntax for the file format. We also recommend that a
      file or class name and description of purpose be included on the
      same "printed page" as the copyright notice for easier
      identification within third-party archives.

   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at

       http://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.
------------------------------------------------------------------------------

This Rust library contains the following copyrights:

    Copyright (c) 2018 Jorge Aparicio

Portions of this software are derived from third-party works licensed under
terms compatible with the above MIT license:

* musl libc https://www.musl-libc.org/. This library contains the following
  copyright:

      Copyright © 2005-2020 Rich Felker, et al.

* The CORE-MATH project https://core-math.gitlabpages.inria.fr/. CORE-MATH
  routines are available under the MIT license on a per-file basis.

The musl libc COPYRIGHT file also includes the following notice relevant to
math portions of the library:

------------------------------------------------------------------------------
Much of the math library code (src/math/* and src/complex/*) is
Copyright © 1993,2004 Sun Microsystems or
Copyright © 2003-2011 David Schultz or
Copyright © 2003-2009 Steven G. Kargl or
Copyright © 2003-2009 Bruce D. Evans or
Copyright © 2008 Stephen L. Moshier or
Copyright © 2017-2018 Arm Limited
and labelled as such in comments in the individual source files. All
have been licensed under extremely permissive terms.
------------------------------------------------------------------------------

Copyright notices are retained in src/* files where relevant.
~~~~

### Notice N12: `COPYRIGHT`

Applies to: `linux-raw-sys 0.12.1`, `linux-raw-sys 0.4.15`.

~~~~text
Short version for non-lawyers:

`linux-raw-sys` is triple-licensed under Apache 2.0 with the LLVM Exception,
Apache 2.0, and MIT terms.


Longer version:

Copyrights in the `linux-raw-sys` project are retained by their contributors.
No copyright assignment is required to contribute to the `linux-raw-sys`
project.

Some files include code derived from Rust's `libstd`; see the comments in
the code for details.

Except as otherwise noted (below and/or in individual files), `linux-raw-sys`
is licensed under:

 - the Apache License, Version 2.0, with the LLVM Exception
   <LICENSE-Apache-2.0_WITH_LLVM-exception> or
   <http://llvm.org/foundation/relicensing/LICENSE.txt>
 - the Apache License, Version 2.0
   <LICENSE-APACHE> or
   <http://www.apache.org/licenses/LICENSE-2.0>,
 - or the MIT license
   <LICENSE-MIT> or
   <http://opensource.org/licenses/MIT>,

at your option.
~~~~

### Notice N13: `LICENSE-THIRD-PARTY`

Applies to: `parking 2.2.1`.

~~~~text
===============================================================================

Copyright 2014-2020 The Rust Project Developers

Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
<LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
option. All files in the project carrying such notice may not be
copied, modified, or distributed except according to those terms.
~~~~

### Notice N14: `assets/images/LICENSE.md`

Applies to: `petgraph 0.8.3`.

~~~~text
Graphosaurus (c) by the petgraph project.

Graphosaurus is licensed under a
Creative Commons Attribution-ShareAlike 4.0 International License.

You should have received a copy of the license along with this
work.  If not, see <http://creativecommons.org/licenses/by-sa/4.0/>.
~~~~

### Notice N15: `COPYRIGHT`

Applies to: `rand 0.10.5`.

~~~~text
Copyrights in the Rand project are retained by their contributors. No
copyright assignment is required to contribute to the Rand project.

For full authorship information, see the version control history.

Except as otherwise noted (below and/or in individual files), Rand is
licensed under the Apache License, Version 2.0 <LICENSE-APACHE> or
<https://www.apache.org/licenses/LICENSE-2.0> or the MIT license
<LICENSE-MIT> or <https://opensource.org/license/mit>, at your option.

The Rand project includes code from the Rust project
published under these same licenses.
~~~~

### Notice N16: `COPYRIGHT`

Applies to: `rand_core 0.10.1`.

~~~~text
Copyrights in the Rand project are retained by their contributors. No
copyright assignment is required to contribute to the Rand project.

For full authorship information, see the version control history.

Except as otherwise noted (below and/or in individual files), Rand is
licensed under the Apache License, Version 2.0 <LICENSE-APACHE> or
<http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
<LICENSE-MIT> or <http://opensource.org/licenses/MIT>, at your option.
~~~~

### Notice N17: `COPYRIGHT`

Applies to: `rand_xorshift 0.5.0`.

~~~~text
Copyrights in the Rand project are retained by their contributors. No
copyright assignment is required to contribute to the Rand project.

For full authorship information, see the version control history.

Except as otherwise noted (below and/or in individual files), Rand is
licensed under the Apache License, Version 2.0 <LICENSE-APACHE> or
<http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
<LICENSE-MIT> or <http://opensource.org/licenses/MIT>, at your option.

The Rand project includes code from the Rust project
published under these same licenses.
~~~~

### Notice N18: `src/unicode_tables/LICENSE-UNICODE`

Applies to: `regex-syntax 0.8.12`.

~~~~text
UNICODE, INC. LICENSE AGREEMENT - DATA FILES AND SOFTWARE

Unicode Data Files include all data files under the directories
http://www.unicode.org/Public/, http://www.unicode.org/reports/,
http://www.unicode.org/cldr/data/, http://source.icu-project.org/repos/icu/, and
http://www.unicode.org/utility/trac/browser/.

Unicode Data Files do not include PDF online code charts under the
directory http://www.unicode.org/Public/.

Software includes any source code published in the Unicode Standard
or under the directories
http://www.unicode.org/Public/, http://www.unicode.org/reports/,
http://www.unicode.org/cldr/data/, http://source.icu-project.org/repos/icu/, and
http://www.unicode.org/utility/trac/browser/.

NOTICE TO USER: Carefully read the following legal agreement.
BY DOWNLOADING, INSTALLING, COPYING OR OTHERWISE USING UNICODE INC.'S
DATA FILES ("DATA FILES"), AND/OR SOFTWARE ("SOFTWARE"),
YOU UNEQUIVOCALLY ACCEPT, AND AGREE TO BE BOUND BY, ALL OF THE
TERMS AND CONDITIONS OF THIS AGREEMENT.
IF YOU DO NOT AGREE, DO NOT DOWNLOAD, INSTALL, COPY, DISTRIBUTE OR USE
THE DATA FILES OR SOFTWARE.

COPYRIGHT AND PERMISSION NOTICE

Copyright © 1991-2018 Unicode, Inc. All rights reserved.
Distributed under the Terms of Use in http://www.unicode.org/copyright.html.

Permission is hereby granted, free of charge, to any person obtaining
a copy of the Unicode data files and any associated documentation
(the "Data Files") or Unicode software and any associated documentation
(the "Software") to deal in the Data Files or Software
without restriction, including without limitation the rights to use,
copy, modify, merge, publish, distribute, and/or sell copies of
the Data Files or Software, and to permit persons to whom the Data Files
or Software are furnished to do so, provided that either
(a) this copyright and permission notice appear with all copies
of the Data Files or Software, or
(b) this copyright and permission notice appear in associated
Documentation.

THE DATA FILES AND SOFTWARE ARE PROVIDED "AS IS", WITHOUT WARRANTY OF
ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE
WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT OF THIRD PARTY RIGHTS.
IN NO EVENT SHALL THE COPYRIGHT HOLDER OR HOLDERS INCLUDED IN THIS
NOTICE BE LIABLE FOR ANY CLAIM, OR ANY SPECIAL INDIRECT OR CONSEQUENTIAL
DAMAGES, OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE,
DATA OR PROFITS, WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER
TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR
PERFORMANCE OF THE DATA FILES OR SOFTWARE.

Except as contained in this notice, the name of a copyright holder
shall not be used in advertising or otherwise to promote the sale,
use or other dealings in these Data Files or Software without prior
written authorization of the copyright holder.
~~~~

### Notice N19: `src/backend/xdg_desktop_portal/window_identifier/LICENSE`

Applies to: `rfd 0.18.0`.

~~~~text
MIT License

Copyright (c) 2020 Bilal Elmoussaoui

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

### Notice N20: `COPYRIGHT`

Applies to: `rustix 0.38.44`, `rustix 1.1.7`.

~~~~text
Short version for non-lawyers:

`rustix` is triple-licensed under Apache 2.0 with the LLVM Exception,
Apache 2.0, and MIT terms.


Longer version:

Copyrights in the `rustix` project are retained by their contributors.
No copyright assignment is required to contribute to the `rustix`
project.

Some files include code derived from Rust's `libstd`; see the comments in
the code for details.

Except as otherwise noted (below and/or in individual files), `rustix`
is licensed under:

 - the Apache License, Version 2.0, with the LLVM Exception
   <LICENSE-Apache-2.0_WITH_LLVM-exception> or
   <http://llvm.org/foundation/relicensing/LICENSE.txt>
 - the Apache License, Version 2.0
   <LICENSE-APACHE> or
   <http://www.apache.org/licenses/LICENSE-2.0>,
 - or the MIT license
   <LICENSE-MIT> or
   <http://opensource.org/licenses/MIT>,

at your option.
~~~~

### Notice N21: `LICENSE-APACHE`

Applies to: `shlex 2.0.1`.

~~~~text
Copyright 2015 Nicholas Allegra (comex).

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
~~~~

### Notice N22: `COPYING`

Applies to: `siphasher 1.0.6`.

~~~~text
Copyright 2012-2016 The Rust Project Developers.
Copyright 2016-2026 Frank Denis.

Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
<LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
option.
~~~~

### Notice N23: `tests/COPYRIGHT`

Applies to: `tiff 0.11.3`.

~~~~text
subsubifd.tif:
  url: https://data.kitware.com/api/v1/file/hashsum/sha512/372ca32735c8a8fdbe2286dabead9e779da63f10ba81eda84625e5273f76d74ca1a47a978f67e9c00c12f7f72009c7b2c07a641e643bb0c463812f4ae7f15d6e/download
  credit: https://github.com/DigitalSlideArchive/tifftools/commit/4d00c70dbce828262f86c1431f7c66b1748965ac
  license: CC0
usda/*.tif
  url: https://registry.opendata.aws/naip/index.html
  credit: NAIP on AWS was accessed on 2026-01-28 from https://registry.opendata.aws/naip.
  license: Public Domain
~~~~

### Notice N24: `src/spin/LICENSE`

Applies to: `tracing-core 0.1.37`.

~~~~text
The MIT License (MIT)

Copyright (c) 2014 Mathijs van de Nes

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

### Notice N25: `COPYRIGHT`

Applies to: `unicode-properties 0.1.5`, `unicode-segmentation 1.14.0`, `unicode-width 0.2.3`.

~~~~text
Licensed under the Apache License, Version 2.0
<LICENSE-APACHE or
http://www.apache.org/licenses/LICENSE-2.0> or the MIT
license <LICENSE-MIT or http://opensource.org/licenses/MIT>,
at your option. All files in the project carrying such
notice may not be copied, modified, or distributed except
according to those terms.
~~~~

### Notice N26: `COPYRIGHT`

Applies to: `utf8_iter 1.1.0`.

~~~~text
Copyright Mozilla Foundation

Licensed under the Apache License (Version 2.0), or the MIT license,
(the "Licenses") at your option. You may not use this file except in
compliance with one of the Licenses. You may obtain copies of the
Licenses at:

   https://www.apache.org/licenses/LICENSE-2.0
   https://opensource.org/licenses/MIT

Unless required by applicable law or agreed to in writing, software
distributed under the Licenses is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the Licenses for the specific language governing permissions and
limitations under the Licenses.

--

Test code is dedicated to the Public Domain when so designated (see
the individual files for PD/CC0-dedicated sections).

--

The implementation for Utf8CharIndices was adapted from the
CharIndices implementation of the Rust standard library at revision
ab32548539ec38a939c1b58599249f3b54130026
(https://github.com/rust-lang/rust/blob/ab32548539ec38a939c1b58599249f3b54130026/library/core/src/str/iter.rs).

Excerpt from https://github.com/rust-lang/rust/blob/ab32548539ec38a939c1b58599249f3b54130026/COPYRIGHT ,
which refers to
https://github.com/rust-lang/rust/blob/ab32548539ec38a939c1b58599249f3b54130026/LICENSE-APACHE
and
https://github.com/rust-lang/rust/blob/ab32548539ec38a939c1b58599249f3b54130026/LICENSE-MIT
:

For full authorship information, see the version control history or
https://thanks.rust-lang.org

Except as otherwise noted (below and/or in individual files), Rust is
licensed under the Apache License, Version 2.0 <LICENSE-APACHE> or
<http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
<LICENSE-MIT> or <http://opensource.org/licenses/MIT>, at your option.
~~~~

### Notice N27: `COPYRIGHT`

Applies to: `utf_types 1.0.0`.

~~~~text
Copyright Mozilla Foundation

Licensed under the Apache License (Version 2.0), or the MIT license,
(the "Licenses") at your option. You may not use this file except in
compliance with one of the Licenses. You may obtain copies of the
Licenses at:

   https://www.apache.org/licenses/LICENSE-2.0
   https://opensource.org/licenses/MIT

Unless required by applicable law or agreed to in writing, software
distributed under the Licenses is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the Licenses for the specific language governing permissions and
limitations under the Licenses.

--

Test code is dedicated to the Public Domain when so designated (see
the individual files for PD/CC0-dedicated sections).
~~~~

### Notice N28: `protocols/COPYING`

Applies to: `wayland-protocols 0.32.12`.

~~~~text
Copyright © 2008-2013 Kristian Høgsberg
Copyright © 2010-2013 Intel Corporation
Copyright © 2013      Rafael Antognolli
Copyright © 2013      Jasper St. Pierre
Copyright © 2014      Jonas Ådahl
Copyright © 2014      Jason Ekstrand
Copyright © 2014-2015 Collabora, Ltd.
Copyright © 2015      Red Hat Inc.

Permission is hereby granted, free of charge, to any person obtaining a
copy of this software and associated documentation files (the "Software"),
to deal in the Software without restriction, including without limitation
the rights to use, copy, modify, merge, publish, distribute, sublicense,
and/or sell copies of the Software, and to permit persons to whom the
Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice (including the next
paragraph) shall be included in all copies or substantial portions of the
Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.

---

The above is the version of the MIT "Expat" License used by X.org:

    http://cgit.freedesktop.org/xorg/xserver/tree/COPYING
~~~~

### Notice N29: `plasma-wayland-protocols/COPYING.LIB`

Applies to: `wayland-protocols-plasma 0.3.12`.

~~~~text

                  GNU LESSER GENERAL PUBLIC LICENSE
                       Version 2.1, February 1999

 Copyright (C) 1991, 1999 Free Software Foundation, Inc.
	51 Franklin St, Fifth Floor, Boston, MA  02110-1301  USA
 Everyone is permitted to copy and distribute verbatim copies
 of this license document, but changing it is not allowed.

[This is the first released version of the Lesser GPL.  It also counts
 as the successor of the GNU Library Public License, version 2, hence
 the version number 2.1.]

                            Preamble

  The licenses for most software are designed to take away your
freedom to share and change it.  By contrast, the GNU General Public
Licenses are intended to guarantee your freedom to share and change
free software--to make sure the software is free for all its users.

  This license, the Lesser General Public License, applies to some
specially designated software packages--typically libraries--of the
Free Software Foundation and other authors who decide to use it.  You
can use it too, but we suggest you first think carefully about whether
this license or the ordinary General Public License is the better
strategy to use in any particular case, based on the explanations
below.

  When we speak of free software, we are referring to freedom of use,
not price.  Our General Public Licenses are designed to make sure that
you have the freedom to distribute copies of free software (and charge
for this service if you wish); that you receive source code or can get
it if you want it; that you can change the software and use pieces of
it in new free programs; and that you are informed that you can do
these things.

  To protect your rights, we need to make restrictions that forbid
distributors to deny you these rights or to ask you to surrender these
rights.  These restrictions translate to certain responsibilities for
you if you distribute copies of the library or if you modify it.

  For example, if you distribute copies of the library, whether gratis
or for a fee, you must give the recipients all the rights that we gave
you.  You must make sure that they, too, receive or can get the source
code.  If you link other code with the library, you must provide
complete object files to the recipients, so that they can relink them
with the library after making changes to the library and recompiling
it.  And you must show them these terms so they know their rights.

  We protect your rights with a two-step method: (1) we copyright the
library, and (2) we offer you this license, which gives you legal
permission to copy, distribute and/or modify the library.

  To protect each distributor, we want to make it very clear that
there is no warranty for the free library.  Also, if the library is
modified by someone else and passed on, the recipients should know
that what they have is not the original version, so that the original
author's reputation will not be affected by problems that might be
introduced by others.


  Finally, software patents pose a constant threat to the existence of
any free program.  We wish to make sure that a company cannot
effectively restrict the users of a free program by obtaining a
restrictive license from a patent holder.  Therefore, we insist that
any patent license obtained for a version of the library must be
consistent with the full freedom of use specified in this license.

  Most GNU software, including some libraries, is covered by the
ordinary GNU General Public License.  This license, the GNU Lesser
General Public License, applies to certain designated libraries, and
is quite different from the ordinary General Public License.  We use
this license for certain libraries in order to permit linking those
libraries into non-free programs.

  When a program is linked with a library, whether statically or using
a shared library, the combination of the two is legally speaking a
combined work, a derivative of the original library.  The ordinary
General Public License therefore permits such linking only if the
entire combination fits its criteria of freedom.  The Lesser General
Public License permits more lax criteria for linking other code with
the library.

  We call this license the "Lesser" General Public License because it
does Less to protect the user's freedom than the ordinary General
Public License.  It also provides other free software developers Less
of an advantage over competing non-free programs.  These disadvantages
are the reason we use the ordinary General Public License for many
libraries.  However, the Lesser license provides advantages in certain
special circumstances.

  For example, on rare occasions, there may be a special need to
encourage the widest possible use of a certain library, so that it
becomes a de-facto standard.  To achieve this, non-free programs must
be allowed to use the library.  A more frequent case is that a free
library does the same job as widely used non-free libraries.  In this
case, there is little to gain by limiting the free library to free
software only, so we use the Lesser General Public License.

  In other cases, permission to use a particular library in non-free
programs enables a greater number of people to use a large body of
free software.  For example, permission to use the GNU C Library in
non-free programs enables many more people to use the whole GNU
operating system, as well as its variant, the GNU/Linux operating
system.

  Although the Lesser General Public License is Less protective of the
users' freedom, it does ensure that the user of a program that is
linked with the Library has the freedom and the wherewithal to run
that program using a modified version of the Library.

  The precise terms and conditions for copying, distribution and
modification follow.  Pay close attention to the difference between a
"work based on the library" and a "work that uses the library".  The
former contains code derived from the library, whereas the latter must
be combined with the library in order to run.


                  GNU LESSER GENERAL PUBLIC LICENSE
   TERMS AND CONDITIONS FOR COPYING, DISTRIBUTION AND MODIFICATION

  0. This License Agreement applies to any software library or other
program which contains a notice placed by the copyright holder or
other authorized party saying it may be distributed under the terms of
this Lesser General Public License (also called "this License").
Each licensee is addressed as "you".

  A "library" means a collection of software functions and/or data
prepared so as to be conveniently linked with application programs
(which use some of those functions and data) to form executables.

  The "Library", below, refers to any such software library or work
which has been distributed under these terms.  A "work based on the
Library" means either the Library or any derivative work under
copyright law: that is to say, a work containing the Library or a
portion of it, either verbatim or with modifications and/or translated
straightforwardly into another language.  (Hereinafter, translation is
included without limitation in the term "modification".)

  "Source code" for a work means the preferred form of the work for
making modifications to it.  For a library, complete source code means
all the source code for all modules it contains, plus any associated
interface definition files, plus the scripts used to control
compilation and installation of the library.

  Activities other than copying, distribution and modification are not
covered by this License; they are outside its scope.  The act of
running a program using the Library is not restricted, and output from
such a program is covered only if its contents constitute a work based
on the Library (independent of the use of the Library in a tool for
writing it).  Whether that is true depends on what the Library does
and what the program that uses the Library does.

  1. You may copy and distribute verbatim copies of the Library's
complete source code as you receive it, in any medium, provided that
you conspicuously and appropriately publish on each copy an
appropriate copyright notice and disclaimer of warranty; keep intact
all the notices that refer to this License and to the absence of any
warranty; and distribute a copy of this License along with the
Library.

  You may charge a fee for the physical act of transferring a copy,
and you may at your option offer warranty protection in exchange for a
fee.


  2. You may modify your copy or copies of the Library or any portion
of it, thus forming a work based on the Library, and copy and
distribute such modifications or work under the terms of Section 1
above, provided that you also meet all of these conditions:

    a) The modified work must itself be a software library.

    b) You must cause the files modified to carry prominent notices
    stating that you changed the files and the date of any change.

    c) You must cause the whole of the work to be licensed at no
    charge to all third parties under the terms of this License.

    d) If a facility in the modified Library refers to a function or a
    table of data to be supplied by an application program that uses
    the facility, other than as an argument passed when the facility
    is invoked, then you must make a good faith effort to ensure that,
    in the event an application does not supply such function or
    table, the facility still operates, and performs whatever part of
    its purpose remains meaningful.

    (For example, a function in a library to compute square roots has
    a purpose that is entirely well-defined independent of the
    application.  Therefore, Subsection 2d requires that any
    application-supplied function or table used by this function must
    be optional: if the application does not supply it, the square
    root function must still compute square roots.)

These requirements apply to the modified work as a whole.  If
identifiable sections of that work are not derived from the Library,
and can be reasonably considered independent and separate works in
themselves, then this License, and its terms, do not apply to those
sections when you distribute them as separate works.  But when you
distribute the same sections as part of a whole which is a work based
on the Library, the distribution of the whole must be on the terms of
this License, whose permissions for other licensees extend to the
entire whole, and thus to each and every part regardless of who wrote
it.

Thus, it is not the intent of this section to claim rights or contest
your rights to work written entirely by you; rather, the intent is to
exercise the right to control the distribution of derivative or
collective works based on the Library.

In addition, mere aggregation of another work not based on the Library
with the Library (or with a work based on the Library) on a volume of
a storage or distribution medium does not bring the other work under
the scope of this License.

  3. You may opt to apply the terms of the ordinary GNU General Public
License instead of this License to a given copy of the Library.  To do
this, you must alter all the notices that refer to this License, so
that they refer to the ordinary GNU General Public License, version 2,
instead of to this License.  (If a newer version than version 2 of the
ordinary GNU General Public License has appeared, then you can specify
that version instead if you wish.)  Do not make any other change in
these notices.


  Once this change is made in a given copy, it is irreversible for
that copy, so the ordinary GNU General Public License applies to all
subsequent copies and derivative works made from that copy.

  This option is useful when you wish to copy part of the code of
the Library into a program that is not a library.

  4. You may copy and distribute the Library (or a portion or
derivative of it, under Section 2) in object code or executable form
under the terms of Sections 1 and 2 above provided that you accompany
it with the complete corresponding machine-readable source code, which
must be distributed under the terms of Sections 1 and 2 above on a
medium customarily used for software interchange.

  If distribution of object code is made by offering access to copy
from a designated place, then offering equivalent access to copy the
source code from the same place satisfies the requirement to
distribute the source code, even though third parties are not
compelled to copy the source along with the object code.

  5. A program that contains no derivative of any portion of the
Library, but is designed to work with the Library by being compiled or
linked with it, is called a "work that uses the Library".  Such a
work, in isolation, is not a derivative work of the Library, and
therefore falls outside the scope of this License.

  However, linking a "work that uses the Library" with the Library
creates an executable that is a derivative of the Library (because it
contains portions of the Library), rather than a "work that uses the
library".  The executable is therefore covered by this License.
Section 6 states terms for distribution of such executables.

  When a "work that uses the Library" uses material from a header file
that is part of the Library, the object code for the work may be a
derivative work of the Library even though the source code is not.
Whether this is true is especially significant if the work can be
linked without the Library, or if the work is itself a library.  The
threshold for this to be true is not precisely defined by law.

  If such an object file uses only numerical parameters, data
structure layouts and accessors, and small macros and small inline
functions (ten lines or less in length), then the use of the object
file is unrestricted, regardless of whether it is legally a derivative
work.  (Executables containing this object code plus portions of the
Library will still fall under Section 6.)

  Otherwise, if the work is a derivative of the Library, you may
distribute the object code for the work under the terms of Section 6.
Any executables containing that work also fall under Section 6,
whether or not they are linked directly with the Library itself.


  6. As an exception to the Sections above, you may also combine or
link a "work that uses the Library" with the Library to produce a
work containing portions of the Library, and distribute that work
under terms of your choice, provided that the terms permit
modification of the work for the customer's own use and reverse
engineering for debugging such modifications.

  You must give prominent notice with each copy of the work that the
Library is used in it and that the Library and its use are covered by
this License.  You must supply a copy of this License.  If the work
during execution displays copyright notices, you must include the
copyright notice for the Library among them, as well as a reference
directing the user to the copy of this License.  Also, you must do one
of these things:

    a) Accompany the work with the complete corresponding
    machine-readable source code for the Library including whatever
    changes were used in the work (which must be distributed under
    Sections 1 and 2 above); and, if the work is an executable linked
    with the Library, with the complete machine-readable "work that
    uses the Library", as object code and/or source code, so that the
    user can modify the Library and then relink to produce a modified
    executable containing the modified Library.  (It is understood
    that the user who changes the contents of definitions files in the
    Library will not necessarily be able to recompile the application
    to use the modified definitions.)

    b) Use a suitable shared library mechanism for linking with the
    Library.  A suitable mechanism is one that (1) uses at run time a
    copy of the library already present on the user's computer system,
    rather than copying library functions into the executable, and (2)
    will operate properly with a modified version of the library, if
    the user installs one, as long as the modified version is
    interface-compatible with the version that the work was made with.

    c) Accompany the work with a written offer, valid for at least
    three years, to give the same user the materials specified in
    Subsection 6a, above, for a charge no more than the cost of
    performing this distribution.

    d) If distribution of the work is made by offering access to copy
    from a designated place, offer equivalent access to copy the above
    specified materials from the same place.

    e) Verify that the user has already received a copy of these
    materials or that you have already sent this user a copy.

  For an executable, the required form of the "work that uses the
Library" must include any data and utility programs needed for
reproducing the executable from it.  However, as a special exception,
the materials to be distributed need not include anything that is
normally distributed (in either source or binary form) with the major
components (compiler, kernel, and so on) of the operating system on
which the executable runs, unless that component itself accompanies
the executable.

  It may happen that this requirement contradicts the license
restrictions of other proprietary libraries that do not normally
accompany the operating system.  Such a contradiction means you cannot
use both them and the Library together in an executable that you
distribute.


  7. You may place library facilities that are a work based on the
Library side-by-side in a single library together with other library
facilities not covered by this License, and distribute such a combined
library, provided that the separate distribution of the work based on
the Library and of the other library facilities is otherwise
permitted, and provided that you do these two things:

    a) Accompany the combined library with a copy of the same work
    based on the Library, uncombined with any other library
    facilities.  This must be distributed under the terms of the
    Sections above.

    b) Give prominent notice with the combined library of the fact
    that part of it is a work based on the Library, and explaining
    where to find the accompanying uncombined form of the same work.

  8. You may not copy, modify, sublicense, link with, or distribute
the Library except as expressly provided under this License.  Any
attempt otherwise to copy, modify, sublicense, link with, or
distribute the Library is void, and will automatically terminate your
rights under this License.  However, parties who have received copies,
or rights, from you under this License will not have their licenses
terminated so long as such parties remain in full compliance.

  9. You are not required to accept this License, since you have not
signed it.  However, nothing else grants you permission to modify or
distribute the Library or its derivative works.  These actions are
prohibited by law if you do not accept this License.  Therefore, by
modifying or distributing the Library (or any work based on the
Library), you indicate your acceptance of this License to do so, and
all its terms and conditions for copying, distributing or modifying
the Library or works based on it.

  10. Each time you redistribute the Library (or any work based on the
Library), the recipient automatically receives a license from the
original licensor to copy, distribute, link with or modify the Library
subject to these terms and conditions.  You may not impose any further
restrictions on the recipients' exercise of the rights granted herein.
You are not responsible for enforcing compliance by third parties with
this License.


  11. If, as a consequence of a court judgment or allegation of patent
infringement or for any other reason (not limited to patent issues),
conditions are imposed on you (whether by court order, agreement or
otherwise) that contradict the conditions of this License, they do not
excuse you from the conditions of this License.  If you cannot
distribute so as to satisfy simultaneously your obligations under this
License and any other pertinent obligations, then as a consequence you
may not distribute the Library at all.  For example, if a patent
license would not permit royalty-free redistribution of the Library by
all those who receive copies directly or indirectly through you, then
the only way you could satisfy both it and this License would be to
refrain entirely from distribution of the Library.

If any portion of this section is held invalid or unenforceable under
any particular circumstance, the balance of the section is intended to
apply, and the section as a whole is intended to apply in other
circumstances.

It is not the purpose of this section to induce you to infringe any
patents or other property right claims or to contest validity of any
such claims; this section has the sole purpose of protecting the
integrity of the free software distribution system which is
implemented by public license practices.  Many people have made
generous contributions to the wide range of software distributed
through that system in reliance on consistent application of that
system; it is up to the author/donor to decide if he or she is willing
to distribute software through any other system and a licensee cannot
impose that choice.

This section is intended to make thoroughly clear what is believed to
be a consequence of the rest of this License.

  12. If the distribution and/or use of the Library is restricted in
certain countries either by patents or by copyrighted interfaces, the
original copyright holder who places the Library under this License
may add an explicit geographical distribution limitation excluding those
countries, so that distribution is permitted only in or among
countries not thus excluded.  In such case, this License incorporates
the limitation as if written in the body of this License.

  13. The Free Software Foundation may publish revised and/or new
versions of the Lesser General Public License from time to time.
Such new versions will be similar in spirit to the present version,
but may differ in detail to address new problems or concerns.

Each version is given a distinguishing version number.  If the Library
specifies a version number of this License which applies to it and
"any later version", you have the option of following the terms and
conditions either of that version or of any later version published by
the Free Software Foundation.  If the Library does not specify a
license version number, you may choose any version ever published by
the Free Software Foundation.


  14. If you wish to incorporate parts of the Library into other free
programs whose distribution conditions are incompatible with these,
write to the author to ask for permission.  For software which is
copyrighted by the Free Software Foundation, write to the Free
Software Foundation; we sometimes make exceptions for this.  Our
decision will be guided by the two goals of preserving the free status
of all derivatives of our free software and of promoting the sharing
and reuse of software generally.

                            NO WARRANTY

  15. BECAUSE THE LIBRARY IS LICENSED FREE OF CHARGE, THERE IS NO
WARRANTY FOR THE LIBRARY, TO THE EXTENT PERMITTED BY APPLICABLE LAW.
EXCEPT WHEN OTHERWISE STATED IN WRITING THE COPYRIGHT HOLDERS AND/OR
OTHER PARTIES PROVIDE THE LIBRARY "AS IS" WITHOUT WARRANTY OF ANY
KIND, EITHER EXPRESSED OR IMPLIED, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR
PURPOSE.  THE ENTIRE RISK AS TO THE QUALITY AND PERFORMANCE OF THE
LIBRARY IS WITH YOU.  SHOULD THE LIBRARY PROVE DEFECTIVE, YOU ASSUME
THE COST OF ALL NECESSARY SERVICING, REPAIR OR CORRECTION.

  16. IN NO EVENT UNLESS REQUIRED BY APPLICABLE LAW OR AGREED TO IN
WRITING WILL ANY COPYRIGHT HOLDER, OR ANY OTHER PARTY WHO MAY MODIFY
AND/OR REDISTRIBUTE THE LIBRARY AS PERMITTED ABOVE, BE LIABLE TO YOU
FOR DAMAGES, INCLUDING ANY GENERAL, SPECIAL, INCIDENTAL OR
CONSEQUENTIAL DAMAGES ARISING OUT OF THE USE OR INABILITY TO USE THE
LIBRARY (INCLUDING BUT NOT LIMITED TO LOSS OF DATA OR DATA BEING
RENDERED INACCURATE OR LOSSES SUSTAINED BY YOU OR THIRD PARTIES OR A
FAILURE OF THE LIBRARY TO OPERATE WITH ANY OTHER SOFTWARE), EVEN IF
SUCH HOLDER OR OTHER PARTY HAS BEEN ADVISED OF THE POSSIBILITY OF SUCH
DAMAGES.

                     END OF TERMS AND CONDITIONS


           How to Apply These Terms to Your New Libraries

  If you develop a new library, and you want it to be of the greatest
possible use to the public, we recommend making it free software that
everyone can redistribute and change.  You can do so by permitting
redistribution under these terms (or, alternatively, under the terms
of the ordinary General Public License).

  To apply these terms, attach the following notices to the library.
It is safest to attach them to the start of each source file to most
effectively convey the exclusion of warranty; and each file should
have at least the "copyright" line and a pointer to where the full
notice is found.


    <one line to give the library's name and a brief idea of what it does.>
    Copyright (C) <year>  <name of author>

    This library is free software; you can redistribute it and/or
    modify it under the terms of the GNU Lesser General Public
    License as published by the Free Software Foundation; either
    version 2.1 of the License, or (at your option) any later version.

    This library is distributed in the hope that it will be useful,
    but WITHOUT ANY WARRANTY; without even the implied warranty of
    MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
    Lesser General Public License for more details.

    You should have received a copy of the GNU Lesser General Public
    License along with this library; if not, write to the Free Software
    Foundation, Inc., 51 Franklin St, Fifth Floor, Boston, MA  02110-1301  USA

Also add information on how to contact you by electronic and paper mail.

You should also get your employer (if you work as a programmer) or
your school, if any, to sign a "copyright disclaimer" for the library,
if necessary.  Here is a sample; alter the names:

  Yoyodyne, Inc., hereby disclaims all copyright interest in the
  library `Frob' (a library for tweaking knobs) written by James
  Random Hacker.

  <signature of Ty Coon>, 1 April 1990
  Ty Coon, President of Vice

That's all there is to it!
~~~~

### Notice N30: `LICENSE`

Applies to: `aws-lc-sys 0.48.0`.

~~~~text
AWS Libcrypto (AWS-LC)

AWS-LC is a fork of BoringSSL, which is itself a fork of OpenSSL.
Content from these and other sources retains their original licensing,
as described below. New files from AWS-LC are made available under the Apache-2.0 license OR the ISC
license. These licenses are reproduced at the bottom of this file.

```
Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
SPDX-License-Identifier: Apache-2.0 OR ISC
```


================================================================================
BoringSSL
================================================================================

BoringSSL is a Google-maintained fork of OpenSSL. Historically, code
authored by Google for BoringSSL was licensed under the ISC License.
BoringSSL has since relicensed upstream to Apache License 2.0. Existing
AWS-LC code originating from BoringSSL retains its ISC license, while
newer code taken from BoringSSL is licensed under Apache License 2.0.

```
Copyright (c) 2014-2024 Google Inc.
SPDX-License-Identifier: ISC
```

Additional individual contributions to BoringSSL-derived code are
covered under the ISC license:

  - Brian Smith (Copyright 2016)
  - Robert Nagy (Copyright 2022)
  - Arm Ltd (Copyright 2020)

```
Copyright (c) 2025-2026 Google Inc.
SPDX-License-Identifier: Apache-2.0
```

================================================================================
OpenSSL
================================================================================

Code derived from the OpenSSL project is licensed under the
Apache License, Version 2.0.

```
Copyright (c) 1998-2011 The OpenSSL Project. All rights reserved.
SPDX-License-Identifier: Apache-2.0
```

Some OpenSSL-derived files also carry the original SSLeay copyright:

```
Copyright (c) 1995-1998 Eric Young (eay@cryptsoft.com). All rights reserved.
SPDX-License-Identifier: Apache-2.0
```

Portions of OpenSSL-derived code include contributions from:

  - Sun Microsystems, Inc. (Copyright 2002)
  - Nokia (Copyright 2005)
  - Intel Corporation (Copyright 2012-2021)

These contributions are covered under the Apache-2.0 license.

================================================================================
mlkem-native
================================================================================

Code from the mlkem-native project is licensed under Apache License 2.0 or MIT or ISC.

```
Copyright (c) The mlkem-native project authors.
SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT
```

================================================================================
mldsa-native
================================================================================

Code from the mldsa-native project is licensed under Apache License 2.0 or MIT or ISC

```
Copyright (c) The mldsa-native project authors.
SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT
```

================================================================================
Third-Party Libraries (compiled into libcrypto/libssl)
================================================================================

Fiat Cryptography
-----------------
Synthesizing Correct-by-Construction Code for Cryptographic Primitives.
See third_party/fiat/LICENSE.

```
Copyright (c) 2015-2020 the fiat-crypto authors.
SPDX-License-Identifier: MIT
```

s2n-bignum
----------
Integer arithmetic routines for cryptography.
See third_party/s2n-bignum/s2n-bignum-imported/LICENSE.

```
Copyright Amazon.com, Inc. or its affiliates. All Rights Reserved.
SPDX-License-Identifier: Apache-2.0 OR ISC OR MIT-0
```

Note: ML-KEM/SHA3 code within s2n-bignum is licensed as
Apache-2.0 OR ISC OR MIT (with attribution), sourced from the
mlkem-native project.

Jitter Entropy RNG
-------------------
CPU Jitter Random Number Generator Library.
See third_party/jitterentropy/jitterentropy-library/LICENSE.

The Jitter Entropy library is dual-licensed under a BSD-style license
and the GNU General Public License Version 2. Amazon expressly elects
to distribute the package under the 3-Clause BSD License and NOT under
GNU General Public License Version 2.

```
Copyright (C) 2017 - 2025, Stephan Mueller <smueller@chronox.de>.
SPDX-License-Identifier: BSD-3-Clause
```

Keccak / AES Reference Implementations
---------------------------------------
Public domain (CC0) contributions.
https://creativecommons.org/public-domain/cc0

Code from sources and by authors listed in comments on top of the respective files.


================================================================================
Third-Party Libraries (NOT compiled into libcrypto/libssl)
================================================================================

The following are used for testing and build tooling only. Distributing
code linked against AWS-LC (libcrypto/libssl) does NOT trigger these
license obligations.

Google Test
-----------
See third_party/googletest/LICENSE.

```
Copyright 2008 Google Inc.
SPDX-License-Identifier: BSD-3-Clause
```

Go Standard Library
-------------------
Code in ssl/test/runner/ is derived from the Go standard library.

```
Copyright (c) The Go Authors. All rights reserved.
SPDX-License-Identifier: BSD-3-Clause
```

Wycheproof Test Vectors
------------------------
Project Wycheproof is a community managed repository of test vectors that can be used by cryptography library
developers to test against known attacks, specification inconsistencies, and other various implementation bugs.

See third_party/wycheproof_testvectors/LICENSE.

```
SPDX-License-Identifier: Apache-2.0
```


================================================================================
Full License Texts
================================================================================

Apache License 2.0
------------------
Apache License
Version 2.0, January 2004
http://www.apache.org/licenses/

TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

    1. Definitions.

        "License" shall mean the terms and conditions for use, reproduction, and distribution as defined by Sections 1 through 9 of this document.

        "Licensor" shall mean the copyright owner or entity authorized by the copyright owner that is granting the License.

        "Legal Entity" shall mean the union of the acting entity and all other entities that control, are controlled by, or are under common control with that entity. For the purposes of this definition, "control" means (i) the power, direct or indirect, to cause the direction or management of such entity, whether by contract or otherwise, or (ii) ownership of fifty percent (50%) or more of the outstanding shares, or (iii) beneficial ownership of such entity.

        "You" (or "Your") shall mean an individual or Legal Entity exercising permissions granted by this License.

        "Source" form shall mean the preferred form for making modifications, including but not limited to software source code, documentation source, and configuration files.

        "Object" form shall mean any form resulting from mechanical transformation or translation of a Source form, including but not limited to compiled object code, generated documentation, and conversions to other media types.

        "Work" shall mean the work of authorship, whether in Source or Object form, made available under the License, as indicated by a copyright notice that is included in or attached to the work (an example is provided in the Appendix below).

        "Derivative Works" shall mean any work, whether in Source or Object form, that is based on (or derived from) the Work and for which the editorial revisions, annotations, elaborations, or other modifications represent, as a whole, an original work of authorship. For the purposes of this License, Derivative Works shall not include works that remain separable from, or merely link (or bind by name) to the interfaces of, the Work and Derivative Works thereof.

        "Contribution" shall mean any work of authorship, including the original version of the Work and any modifications or additions to that Work or Derivative Works thereof, that is intentionally submitted to Licensor for inclusion in the Work by the copyright owner or by an individual or Legal Entity authorized to submit on behalf of the copyright owner. For the purposes of this definition, "submitted" means any form of electronic, verbal, or written communication sent to the Licensor or its representatives, including but not limited to communication on electronic mailing lists, source code control systems, and issue tracking systems that are managed by, or on behalf of, the Licensor for the purpose of discussing and improving the Work, but excluding communication that is conspicuously marked or otherwise designated in writing by the copyright owner as "Not a Contribution."

        "Contributor" shall mean Licensor and any individual or Legal Entity on behalf of whom a Contribution has been received by Licensor and subsequently incorporated within the Work.
    2. Grant of Copyright License. Subject to the terms and conditions of this License, each Contributor hereby grants to You a perpetual, worldwide, non-exclusive, no-charge, royalty-free, irrevocable copyright license to reproduce, prepare Derivative Works of, publicly display, publicly perform, sublicense, and distribute the Work and such Derivative Works in Source or Object form.
    3. Grant of Patent License. Subject to the terms and conditions of this License, each Contributor hereby grants to You a perpetual, worldwide, non-exclusive, no-charge, royalty-free, irrevocable (except as stated in this section) patent license to make, have made, use, offer to sell, sell, import, and otherwise transfer the Work, where such license applies only to those patent claims licensable by such Contributor that are necessarily infringed by their Contribution(s) alone or by combination of their Contribution(s) with the Work to which such Contribution(s) was submitted. If You institute patent litigation against any entity (including a cross-claim or counterclaim in a lawsuit) alleging that the Work or a Contribution incorporated within the Work constitutes direct or contributory patent infringement, then any patent licenses granted to You under this License for that Work shall terminate as of the date such litigation is filed.
    4. Redistribution. You may reproduce and distribute copies of the Work or Derivative Works thereof in any medium, with or without modifications, and in Source or Object form, provided that You meet the following conditions:
        (a) You must give any other recipients of the Work or Derivative Works a copy of this License; and
        (b) You must cause any modified files to carry prominent notices stating that You changed the files; and
        (c) You must retain, in the Source form of any Derivative Works that You distribute, all copyright, patent, trademark, and attribution notices from the Source form of the Work, excluding those notices that do not pertain to any part of the Derivative Works; and
        (d) If the Work includes a "NOTICE" text file as part of its distribution, then any Derivative Works that You distribute must include a readable copy of the attribution notices contained within such NOTICE file, excluding those notices that do not pertain to any part of the Derivative Works, in at least one of the following places: within a NOTICE text file distributed as part of the Derivative Works; within the Source form or documentation, if provided along with the Derivative Works; or, within a display generated by the Derivative Works, if and wherever such third-party notices normally appear. The contents of the NOTICE file are for informational purposes only and do not modify the License. You may add Your own attribution notices within Derivative Works that You distribute, alongside or as an addendum to the NOTICE text from the Work, provided that such additional attribution notices cannot be construed as modifying the License.

    You may add Your own copyright statement to Your modifications and may provide additional or different license terms and conditions for use, reproduction, or distribution of Your modifications, or for any such Derivative Works as a whole, provided Your use, reproduction, and distribution of the Work otherwise complies with the conditions stated in this License.
    5. Submission of Contributions. Unless You explicitly state otherwise, any Contribution intentionally submitted for inclusion in the Work by You to the Licensor shall be under the terms and conditions of this License, without any additional terms or conditions. Notwithstanding the above, nothing herein shall supersede or modify the terms of any separate license agreement you may have executed with Licensor regarding such Contributions.
    6. Trademarks. This License does not grant permission to use the trade names, trademarks, service marks, or product names of the Licensor, except as required for reasonable and customary use in describing the origin of the Work and reproducing the content of the NOTICE file.
    7. Disclaimer of Warranty. Unless required by applicable law or agreed to in writing, Licensor provides the Work (and each Contributor provides its Contributions) on an "AS IS" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied, including, without limitation, any warranties or conditions of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A PARTICULAR PURPOSE. You are solely responsible for determining the appropriateness of using or redistributing the Work and assume any risks associated with Your exercise of permissions under this License.
    8. Limitation of Liability. In no event and under no legal theory, whether in tort (including negligence), contract, or otherwise, unless required by applicable law (such as deliberate and grossly negligent acts) or agreed to in writing, shall any Contributor be liable to You for damages, including any direct, indirect, special, incidental, or consequential damages of any character arising as a result of this License or out of the use or inability to use the Work (including but not limited to damages for loss of goodwill, work stoppage, computer failure or malfunction, or any and all other commercial damages or losses), even if such Contributor has been advised of the possibility of such damages.
    9. Accepting Warranty or Additional Liability. While redistributing the Work or Derivative Works thereof, You may choose to offer, and charge a fee for, acceptance of support, warranty, indemnity, or other liability obligations and/or rights consistent with this License. However, in accepting such obligations, You may act only on Your own behalf and on Your sole responsibility, not on behalf of any other Contributor, and only if You agree to indemnify, defend, and hold each Contributor harmless for any liability incurred by, or claims asserted against, such Contributor by reason of your accepting any such warranty or additional liability.

END OF TERMS AND CONDITIONS

APPENDIX: How to apply the Apache License to your work.

To apply the Apache License to your work, attach the following boilerplate notice, with the fields enclosed by brackets "[]" replaced with your own identifying information. (Don't include the brackets!) The text should be enclosed in the appropriate comment syntax for the file format. We also recommend that a file or class name and description of purpose be included on the same "printed page" as the copyright notice for easier identification within third-party archives.

Copyright [yyyy] [name of copyright owner]

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.

ISC License
-----------
Permission to use, copy, modify, and/or distribute this software for
any purpose with or without fee is hereby granted, provided that the
above copyright notice and this permission notice appear in all copies.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL
WARRANTIES WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE
AUTHOR BE LIABLE FOR ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL
DAMAGES OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR
PROFITS, WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER
TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR
PERFORMANCE OF THIS SOFTWARE.

MIT License
-----------
Permission is hereby granted, free of charge, to any person obtaining
a copy of this software and associated documentation files (the
"Software"), to deal in the Software without restriction, including
without limitation the rights to use, copy, modify, merge, publish,
distribute, sublicense, and/or sell copies of the Software, and to
permit persons to whom the Software is furnished to do so, subject to
the following conditions:

The above copyright notice and this permission notice shall be
included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.
IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT,
TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE
SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

BSD 3-Clause License
--------------------
Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:

1. Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright
   notice, this list of conditions and the following disclaimer in the
   documentation and/or other materials provided with the distribution.

3. Neither the name of the copyright holder nor the names of its
   contributors may be used to endorse or promote products derived
   from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

MIT No Attribution (MIT-0)
--------------------------
Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
~~~~

### Notice N31: `aws-lc/third_party/fiat/LICENSE`

Applies to: `aws-lc-sys 0.48.0`.

~~~~text
The MIT License (MIT)

Copyright (c) 2015-2020 the fiat-crypto authors (see
https://github.com/mit-plv/fiat-crypto/blob/master/AUTHORS).

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

### Notice N32: `LICENSE`

Applies to: `dunce 1.0.5`.

~~~~text
Creative Commons Legal Code

CC0 1.0 Universal

    CREATIVE COMMONS CORPORATION IS NOT A LAW FIRM AND DOES NOT PROVIDE
    LEGAL SERVICES. DISTRIBUTION OF THIS DOCUMENT DOES NOT CREATE AN
    ATTORNEY-CLIENT RELATIONSHIP. CREATIVE COMMONS PROVIDES THIS
    INFORMATION ON AN "AS-IS" BASIS. CREATIVE COMMONS MAKES NO WARRANTIES
    REGARDING THE USE OF THIS DOCUMENT OR THE INFORMATION OR WORKS
    PROVIDED HEREUNDER, AND DISCLAIMS LIABILITY FOR DAMAGES RESULTING FROM
    THE USE OF THIS DOCUMENT OR THE INFORMATION OR WORKS PROVIDED
    HEREUNDER.

Statement of Purpose

The laws of most jurisdictions throughout the world automatically confer
exclusive Copyright and Related Rights (defined below) upon the creator
and subsequent owner(s) (each and all, an "owner") of an original work of
authorship and/or a database (each, a "Work").

Certain owners wish to permanently relinquish those rights to a Work for
the purpose of contributing to a commons of creative, cultural and
scientific works ("Commons") that the public can reliably and without fear
of later claims of infringement build upon, modify, incorporate in other
works, reuse and redistribute as freely as possible in any form whatsoever
and for any purposes, including without limitation commercial purposes.
These owners may contribute to the Commons to promote the ideal of a free
culture and the further production of creative, cultural and scientific
works, or to gain reputation or greater distribution for their Work in
part through the use and efforts of others.

For these and/or other purposes and motivations, and without any
expectation of additional consideration or compensation, the person
associating CC0 with a Work (the "Affirmer"), to the extent that he or she
is an owner of Copyright and Related Rights in the Work, voluntarily
elects to apply CC0 to the Work and publicly distribute the Work under its
terms, with knowledge of his or her Copyright and Related Rights in the
Work and the meaning and intended legal effect of CC0 on those rights.

1. Copyright and Related Rights. A Work made available under CC0 may be
protected by copyright and related or neighboring rights ("Copyright and
Related Rights"). Copyright and Related Rights include, but are not
limited to, the following:

  i. the right to reproduce, adapt, distribute, perform, display,
     communicate, and translate a Work;
 ii. moral rights retained by the original author(s) and/or performer(s);
iii. publicity and privacy rights pertaining to a person's image or
     likeness depicted in a Work;
 iv. rights protecting against unfair competition in regards to a Work,
     subject to the limitations in paragraph 4(a), below;
  v. rights protecting the extraction, dissemination, use and reuse of data
     in a Work;
 vi. database rights (such as those arising under Directive 96/9/EC of the
     European Parliament and of the Council of 11 March 1996 on the legal
     protection of databases, and under any national implementation
     thereof, including any amended or successor version of such
     directive); and
vii. other similar, equivalent or corresponding rights throughout the
     world based on applicable law or treaty, and any national
     implementations thereof.

2. Waiver. To the greatest extent permitted by, but not in contravention
of, applicable law, Affirmer hereby overtly, fully, permanently,
irrevocably and unconditionally waives, abandons, and surrenders all of
Affirmer's Copyright and Related Rights and associated claims and causes
of action, whether now known or unknown (including existing as well as
future claims and causes of action), in the Work (i) in all territories
worldwide, (ii) for the maximum duration provided by applicable law or
treaty (including future time extensions), (iii) in any current or future
medium and for any number of copies, and (iv) for any purpose whatsoever,
including without limitation commercial, advertising or promotional
purposes (the "Waiver"). Affirmer makes the Waiver for the benefit of each
member of the public at large and to the detriment of Affirmer's heirs and
successors, fully intending that such Waiver shall not be subject to
revocation, rescission, cancellation, termination, or any other legal or
equitable action to disrupt the quiet enjoyment of the Work by the public
as contemplated by Affirmer's express Statement of Purpose.

3. Public License Fallback. Should any part of the Waiver for any reason
be judged legally invalid or ineffective under applicable law, then the
Waiver shall be preserved to the maximum extent permitted taking into
account Affirmer's express Statement of Purpose. In addition, to the
extent the Waiver is so judged Affirmer hereby grants to each affected
person a royalty-free, non transferable, non sublicensable, non exclusive,
irrevocable and unconditional license to exercise Affirmer's Copyright and
Related Rights in the Work (i) in all territories worldwide, (ii) for the
maximum duration provided by applicable law or treaty (including future
time extensions), (iii) in any current or future medium and for any number
of copies, and (iv) for any purpose whatsoever, including without
limitation commercial, advertising or promotional purposes (the
"License"). The License shall be deemed effective as of the date CC0 was
applied by Affirmer to the Work. Should any part of the License for any
reason be judged legally invalid or ineffective under applicable law, such
partial invalidity or ineffectiveness shall not invalidate the remainder
of the License, and in such case Affirmer hereby affirms that he or she
will not (i) exercise any of his or her remaining Copyright and Related
Rights in the Work or (ii) assert any associated claims and causes of
action with respect to the Work, in either case contrary to Affirmer's
express Statement of Purpose.

4. Limitations and Disclaimers.

 a. No trademark or patent rights held by Affirmer are waived, abandoned,
    surrendered, licensed or otherwise affected by this document.
 b. Affirmer offers the Work as-is and makes no representations or
    warranties of any kind concerning the Work, express, implied,
    statutory or otherwise, including without limitation warranties of
    title, merchantability, fitness for a particular purpose, non
    infringement, or the absence of latent or other defects, accuracy, or
    the present or absence of errors, whether or not discoverable, all to
    the greatest extent permissible under applicable law.
 c. Affirmer disclaims responsibility for clearing rights of other persons
    that may apply to the Work or any use thereof, including without
    limitation any person's Copyright and Related Rights in the Work.
    Further, Affirmer disclaims responsibility for obtaining any necessary
    consents, permissions or other rights required for any use of the
    Work.
 d. Affirmer understands and acknowledges that Creative Commons is not a
    party to this document and has no duty or obligation with respect to
    this CC0 or use of the Work.
~~~~

### Notice N33: `LICENSE`

Applies to: `ring 0.17.14`.

~~~~text
*ring* uses an "ISC" license, like BoringSSL used to use, for new code
files. See LICENSE-other-bits for the text of that license.

See LICENSE-BoringSSL for code that was sourced from BoringSSL under the
Apache 2.0 license. Some code that was sourced from BoringSSL under the ISC
license. In each case, the license info is at the top of the file.

See src/polyfill/once_cell/LICENSE-APACHE and src/polyfill/once_cell/LICENSE-MIT
for the license to code that was sourced from the once_cell project.
~~~~

### Notice N34: `LICENSE-other-bits`

Applies to: `ring 0.17.14`.

~~~~text
Copyright 2015-2025 Brian Smith.

Permission to use, copy, modify, and/or distribute this software for any
purpose with or without fee is hereby granted, provided that the above
copyright notice and this permission notice appear in all copies.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES
WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF
MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR ANY
SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN ACTION
OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF OR IN
CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.
~~~~

### Notice N35: `LICENSE-BoringSSL`

Applies to: `ring 0.17.14`.

~~~~text

                                 Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/

   TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

   1. Definitions.

      "License" shall mean the terms and conditions for use, reproduction,
      and distribution as defined by Sections 1 through 9 of this document.

      "Licensor" shall mean the copyright owner or entity authorized by
      the copyright owner that is granting the License.

      "Legal Entity" shall mean the union of the acting entity and all
      other entities that control, are controlled by, or are under common
      control with that entity. For the purposes of this definition,
      "control" means (i) the power, direct or indirect, to cause the
      direction or management of such entity, whether by contract or
      otherwise, or (ii) ownership of fifty percent (50%) or more of the
      outstanding shares, or (iii) beneficial ownership of such entity.

      "You" (or "Your") shall mean an individual or Legal Entity
      exercising permissions granted by this License.

      "Source" form shall mean the preferred form for making modifications,
      including but not limited to software source code, documentation
      source, and configuration files.

      "Object" form shall mean any form resulting from mechanical
      transformation or translation of a Source form, including but
      not limited to compiled object code, generated documentation,
      and conversions to other media types.

      "Work" shall mean the work of authorship, whether in Source or
      Object form, made available under the License, as indicated by a
      copyright notice that is included in or attached to the work
      (an example is provided in the Appendix below).

      "Derivative Works" shall mean any work, whether in Source or Object
      form, that is based on (or derived from) the Work and for which the
      editorial revisions, annotations, elaborations, or other modifications
      represent, as a whole, an original work of authorship. For the purposes
      of this License, Derivative Works shall not include works that remain
      separable from, or merely link (or bind by name) to the interfaces of,
      the Work and Derivative Works thereof.

      "Contribution" shall mean any work of authorship, including
      the original version of the Work and any modifications or additions
      to that Work or Derivative Works thereof, that is intentionally
      submitted to Licensor for inclusion in the Work by the copyright owner
      or by an individual or Legal Entity authorized to submit on behalf of
      the copyright owner. For the purposes of this definition, "submitted"
      means any form of electronic, verbal, or written communication sent
      to the Licensor or its representatives, including but not limited to
      communication on electronic mailing lists, source code control systems,
      and issue tracking systems that are managed by, or on behalf of, the
      Licensor for the purpose of discussing and improving the Work, but
      excluding communication that is conspicuously marked or otherwise
      designated in writing by the copyright owner as "Not a Contribution."

      "Contributor" shall mean Licensor and any individual or Legal Entity
      on behalf of whom a Contribution has been received by Licensor and
      subsequently incorporated within the Work.

   2. Grant of Copyright License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      copyright license to reproduce, prepare Derivative Works of,
      publicly display, publicly perform, sublicense, and distribute the
      Work and such Derivative Works in Source or Object form.

   3. Grant of Patent License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      (except as stated in this section) patent license to make, have made,
      use, offer to sell, sell, import, and otherwise transfer the Work,
      where such license applies only to those patent claims licensable
      by such Contributor that are necessarily infringed by their
      Contribution(s) alone or by combination of their Contribution(s)
      with the Work to which such Contribution(s) was submitted. If You
      institute patent litigation against any entity (including a
      cross-claim or counterclaim in a lawsuit) alleging that the Work
      or a Contribution incorporated within the Work constitutes direct
      or contributory patent infringement, then any patent licenses
      granted to You under this License for that Work shall terminate
      as of the date such litigation is filed.

   4. Redistribution. You may reproduce and distribute copies of the
      Work or Derivative Works thereof in any medium, with or without
      modifications, and in Source or Object form, provided that You
      meet the following conditions:

      (a) You must give any other recipients of the Work or
          Derivative Works a copy of this License; and

      (b) You must cause any modified files to carry prominent notices
          stating that You changed the files; and

      (c) You must retain, in the Source form of any Derivative Works
          that You distribute, all copyright, patent, trademark, and
          attribution notices from the Source form of the Work,
          excluding those notices that do not pertain to any part of
          the Derivative Works; and

      (d) If the Work includes a "NOTICE" text file as part of its
          distribution, then any Derivative Works that You distribute must
          include a readable copy of the attribution notices contained
          within such NOTICE file, excluding those notices that do not
          pertain to any part of the Derivative Works, in at least one
          of the following places: within a NOTICE text file distributed
          as part of the Derivative Works; within the Source form or
          documentation, if provided along with the Derivative Works; or,
          within a display generated by the Derivative Works, if and
          wherever such third-party notices normally appear. The contents
          of the NOTICE file are for informational purposes only and
          do not modify the License. You may add Your own attribution
          notices within Derivative Works that You distribute, alongside
          or as an addendum to the NOTICE text from the Work, provided
          that such additional attribution notices cannot be construed
          as modifying the License.

      You may add Your own copyright statement to Your modifications and
      may provide additional or different license terms and conditions
      for use, reproduction, or distribution of Your modifications, or
      for any such Derivative Works as a whole, provided Your use,
      reproduction, and distribution of the Work otherwise complies with
      the conditions stated in this License.

   5. Submission of Contributions. Unless You explicitly state otherwise,
      any Contribution intentionally submitted for inclusion in the Work
      by You to the Licensor shall be under the terms and conditions of
      this License, without any additional terms or conditions.
      Notwithstanding the above, nothing herein shall supersede or modify
      the terms of any separate license agreement you may have executed
      with Licensor regarding such Contributions.

   6. Trademarks. This License does not grant permission to use the trade
      names, trademarks, service marks, or product names of the Licensor,
      except as required for reasonable and customary use in describing the
      origin of the Work and reproducing the content of the NOTICE file.

   7. Disclaimer of Warranty. Unless required by applicable law or
      agreed to in writing, Licensor provides the Work (and each
      Contributor provides its Contributions) on an "AS IS" BASIS,
      WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
      implied, including, without limitation, any warranties or conditions
      of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
      PARTICULAR PURPOSE. You are solely responsible for determining the
      appropriateness of using or redistributing the Work and assume any
      risks associated with Your exercise of permissions under this License.

   8. Limitation of Liability. In no event and under no legal theory,
      whether in tort (including negligence), contract, or otherwise,
      unless required by applicable law (such as deliberate and grossly
      negligent acts) or agreed to in writing, shall any Contributor be
      liable to You for damages, including any direct, indirect, special,
      incidental, or consequential damages of any character arising as a
      result of this License or out of the use or inability to use the
      Work (including but not limited to damages for loss of goodwill,
      work stoppage, computer failure or malfunction, or any and all
      other commercial damages or losses), even if such Contributor
      has been advised of the possibility of such damages.

   9. Accepting Warranty or Additional Liability. While redistributing
      the Work or Derivative Works thereof, You may choose to offer,
      and charge a fee for, acceptance of support, warranty, indemnity,
      or other liability obligations and/or rights consistent with this
      License. However, in accepting such obligations, You may act only
      on Your own behalf and on Your sole responsibility, not on behalf
      of any other Contributor, and only if You agree to indemnify,
      defend, and hold each Contributor harmless for any liability
      incurred by, or claims asserted against, such Contributor by reason
      of your accepting any such warranty or additional liability.

   END OF TERMS AND CONDITIONS

   APPENDIX: How to apply the Apache License to your work.

      To apply the Apache License to your work, attach the following
      boilerplate notice, with the fields enclosed by brackets "[]"
      replaced with your own identifying information. (Don't include
      the brackets!)  The text should be enclosed in the appropriate
      comment syntax for the file format. We also recommend that a
      file or class name and description of purpose be included on the
      same "printed page" as the copyright notice for easier
      identification within third-party archives.

   Copyright [yyyy] [name of copyright owner]

   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at

       http://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.


Licenses for support code
-------------------------

Parts of the TLS test suite are under the Go license. This code is not included
in BoringSSL (i.e. libcrypto and libssl) when compiled, however, so
distributing code linked against BoringSSL does not trigger this license:

Copyright (c) 2009 The Go Authors. All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

   * Redistributions of source code must retain the above copyright
notice, this list of conditions and the following disclaimer.
   * Redistributions in binary form must reproduce the above
copyright notice, this list of conditions and the following disclaimer
in the documentation and/or other materials provided with the
distribution.
   * Neither the name of Google Inc. nor the names of its
contributors may be used to endorse or promote products derived from
this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.


BoringSSL uses the Chromium test infrastructure to run a continuous build,
trybots etc. The scripts which manage this, and the script for generating build
metadata, are under the Chromium license. Distributing code linked against
BoringSSL does not trigger this license.

Copyright 2015 The Chromium Authors. All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

   * Redistributions of source code must retain the above copyright
notice, this list of conditions and the following disclaimer.
   * Redistributions in binary form must reproduce the above
copyright notice, this list of conditions and the following disclaimer
in the documentation and/or other materials provided with the
distribution.
   * Neither the name of Google Inc. nor the names of its
contributors may be used to endorse or promote products derived from
this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
~~~~

### Notice N36: `third_party/fiat/LICENSE`

Applies to: `ring 0.17.14`.

~~~~text
The Apache License, Version 2.0 (Apache-2.0)

Copyright 2015-2020 the fiat-crypto authors (see the AUTHORS file)

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
~~~~

### Notice N37: `LICENSE`

Applies to: `rustls-webpki 0.103.17`.

~~~~text
Except as otherwise noted, this project is licensed under the following
(ISC-style) terms:

Copyright 2015 Brian Smith.

Permission to use, copy, modify, and/or distribute this software for any
purpose with or without fee is hereby granted, provided that the above
copyright notice and this permission notice appear in all copies.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHORS DISCLAIM ALL WARRANTIES
WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF
MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHORS BE LIABLE FOR
ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN
ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF
OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.

The files under third-party/chromium are licensed as described in
third-party/chromium/LICENSE.
~~~~

### Notice N38: `LICENSE.txt`

Applies to: `untrusted 0.9.0`.

~~~~text
// Copyright 2015-2016 Brian Smith.
//
// Permission to use, copy, modify, and/or distribute this software for any
// purpose with or without fee is hereby granted, provided that the above
// copyright notice and this permission notice appear in all copies.
//
// THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHORS DISCLAIM ALL WARRANTIES
// WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF
// MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHORS BE LIABLE FOR
// ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
// WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN
// ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF
// OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.
~~~~

## Appendix A: Full licence texts

Each crate using a licence below is identified, with its copyright and author
notices, in the Rust crates table above. The copyright notice line for the
MIT, BSD, ISC and zlib licences is supplied for each crate in that table
rather than left as an unfilled template here. The remaining texts are
reproduced verbatim.

### Community Data License Agreement - Permissive - Version 2.0

Used by `webpki-root-certs` 1.0.12 and `webpki-roots` 1.0.12 (CDLA-Permissive-2.0).

~~~~text
# Community Data License Agreement - Permissive - Version 2.0

This is the Community Data License Agreement - Permissive, Version
2.0 (the "agreement"). Data Provider(s) and Data Recipient(s) agree
as follows:

## 1. Provision of the Data

1.1. A Data Recipient may use, modify, and share the Data made
available by Data Provider(s) under this agreement if that Data
Recipient follows the terms of this agreement.

1.2. This agreement does not impose any restriction on a Data
Recipient's use, modification, or sharing of any portions of the
Data that are in the public domain or that may be used, modified,
or shared under any other legal exception or limitation.

## 2. Conditions for Sharing Data

2.1. A Data Recipient may share Data, with or without modifications, so
long as the Data Recipient makes available the text of this agreement
with the shared Data.

## 3. No Restrictions on Results

3.1. This agreement does not impose any restriction or obligations
with respect to the use, modification, or sharing of Results.

## 4. No Warranty; Limitation of Liability

4.1. All Data Recipients receive the Data subject to the following
terms:

THE DATA IS PROVIDED ON AN "AS IS" BASIS, WITHOUT REPRESENTATIONS,
WARRANTIES OR CONDITIONS OF ANY KIND, EITHER EXPRESS OR IMPLIED
INCLUDING, WITHOUT LIMITATION, ANY WARRANTIES OR CONDITIONS OF TITLE,
NON-INFRINGEMENT, MERCHANTABILITY OR FITNESS FOR A PARTICULAR PURPOSE.

NO DATA PROVIDER SHALL HAVE ANY LIABILITY FOR ANY DIRECT, INDIRECT,
INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING
WITHOUT LIMITATION LOST PROFITS), HOWEVER CAUSED AND ON ANY THEORY OF
LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING
NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE DATA OR RESULTS,
EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGES.

## 5. Definitions

5.1. "Data" means the material received by a Data Recipient under
this agreement.

5.2. "Data Provider" means any person who is the source of Data
provided under this agreement and in reliance on a Data Recipient's
agreement to its terms.

5.3. "Data Recipient" means any person who receives Data directly
or indirectly from a Data Provider and agrees to the terms of this
agreement.

5.4. "Results" means any outcome obtained by computational analysis
of Data, including for example machine learning models and models'
insights.
~~~~

### MIT License

~~~~text
MIT License

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
~~~~

### Apache License 2.0

~~~~text
                                 Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/

   TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

   1. Definitions.

      "License" shall mean the terms and conditions for use, reproduction,
      and distribution as defined by Sections 1 through 9 of this document.

      "Licensor" shall mean the copyright owner or entity authorized by
      the copyright owner that is granting the License.

      "Legal Entity" shall mean the union of the acting entity and all
      other entities that control, are controlled by, or are under common
      control with that entity. For the purposes of this definition,
      "control" means (i) the power, direct or indirect, to cause the
      direction or management of such entity, whether by contract or
      otherwise, or (ii) ownership of fifty percent (50%) or more of the
      outstanding shares, or (iii) beneficial ownership of such entity.

      "You" (or "Your") shall mean an individual or Legal Entity
      exercising permissions granted by this License.

      "Source" form shall mean the preferred form for making modifications,
      including but not limited to software source code, documentation
      source, and configuration files.

      "Object" form shall mean any form resulting from mechanical
      transformation or translation of a Source form, including but
      not limited to compiled object code, generated documentation,
      and conversions to other media types.

      "Work" shall mean the work of authorship, whether in Source or
      Object form, made available under the License, as indicated by a
      copyright notice that is included in or attached to the work
      (an example is provided in the Appendix below).

      "Derivative Works" shall mean any work, whether in Source or Object
      form, that is based on (or derived from) the Work and for which the
      editorial revisions, annotations, elaborations, or other modifications
      represent, as a whole, an original work of authorship. For the purposes
      of this License, Derivative Works shall not include works that remain
      separable from, or merely link (or bind by name) to the interfaces of,
      the Work and Derivative Works thereof.

      "Contribution" shall mean any work of authorship, including
      the original version of the Work and any modifications or additions
      to that Work or Derivative Works thereof, that is intentionally
      submitted to Licensor for inclusion in the Work by the copyright owner
      or by an individual or Legal Entity authorized to submit on behalf of
      the copyright owner. For the purposes of this definition, "submitted"
      means any form of electronic, verbal, or written communication sent
      to the Licensor or its representatives, including but not limited to
      communication on electronic mailing lists, source code control systems,
      and issue tracking systems that are managed by, or on behalf of, the
      Licensor for the purpose of discussing and improving the Work, but
      excluding communication that is conspicuously marked or otherwise
      designated in writing by the copyright owner as "Not a Contribution."

      "Contributor" shall mean Licensor and any individual or Legal Entity
      on behalf of whom a Contribution has been received by Licensor and
      subsequently incorporated within the Work.

   2. Grant of Copyright License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      copyright license to reproduce, prepare Derivative Works of,
      publicly display, publicly perform, sublicense, and distribute the
      Work and such Derivative Works in Source or Object form.

   3. Grant of Patent License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      (except as stated in this section) patent license to make, have made,
      use, offer to sell, sell, import, and otherwise transfer the Work,
      where such license applies only to those patent claims licensable
      by such Contributor that are necessarily infringed by their
      Contribution(s) alone or by combination of their Contribution(s)
      with the Work to which such Contribution(s) was submitted. If You
      institute patent litigation against any entity (including a
      cross-claim or counterclaim in a lawsuit) alleging that the Work
      or a Contribution incorporated within the Work constitutes direct
      or contributory patent infringement, then any patent licenses
      granted to You under this License for that Work shall terminate
      as of the date such litigation is filed.

   4. Redistribution. You may reproduce and distribute copies of the
      Work or Derivative Works thereof in any medium, with or without
      modifications, and in Source or Object form, provided that You
      meet the following conditions:

      (a) You must give any other recipients of the Work or
          Derivative Works a copy of this License; and

      (b) You must cause any modified files to carry prominent notices
          stating that You changed the files; and

      (c) You must retain, in the Source form of any Derivative Works
          that You distribute, all copyright, patent, trademark, and
          attribution notices from the Source form of the Work,
          excluding those notices that do not pertain to any part of
          the Derivative Works; and

      (d) If the Work includes a "NOTICE" text file as part of its
          distribution, then any Derivative Works that You distribute must
          include a readable copy of the attribution notices contained
          within such NOTICE file, excluding those notices that do not
          pertain to any part of the Derivative Works, in at least one
          of the following places: within a NOTICE text file distributed
          as part of the Derivative Works; within the Source form or
          documentation, if provided along with the Derivative Works; or,
          within a display generated by the Derivative Works, if and
          wherever such third-party notices normally appear. The contents
          of the NOTICE file are for informational purposes only and
          do not modify the License. You may add Your own attribution
          notices within Derivative Works that You distribute, alongside
          or as an addendum to the NOTICE text from the Work, provided
          that such additional attribution notices cannot be construed
          as modifying the License.

      You may add Your own copyright statement to Your modifications and
      may provide additional or different license terms and conditions
      for use, reproduction, or distribution of Your modifications, or
      for any such Derivative Works as a whole, provided Your use,
      reproduction, and distribution of the Work otherwise complies with
      the conditions stated in this License.

   5. Submission of Contributions. Unless You explicitly state otherwise,
      any Contribution intentionally submitted for inclusion in the Work
      by You to the Licensor shall be under the terms and conditions of
      this License, without any additional terms or conditions.
      Notwithstanding the above, nothing herein shall supersede or modify
      the terms of any separate license agreement you may have executed
      with Licensor regarding such Contributions.

   6. Trademarks. This License does not grant permission to use the trade
      names, trademarks, service marks, or product names of the Licensor,
      except as required for reasonable and customary use in describing the
      origin of the Work and reproducing the content of the NOTICE file.

   7. Disclaimer of Warranty. Unless required by applicable law or
      agreed to in writing, Licensor provides the Work (and each
      Contributor provides its Contributions) on an "AS IS" BASIS,
      WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
      implied, including, without limitation, any warranties or conditions
      of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
      PARTICULAR PURPOSE. You are solely responsible for determining the
      appropriateness of using or redistributing the Work and assume any
      risks associated with Your exercise of permissions under this License.

   8. Limitation of Liability. In no event and under no legal theory,
      whether in tort (including negligence), contract, or otherwise,
      unless required by applicable law (such as deliberate and grossly
      negligent acts) or agreed to in writing, shall any Contributor be
      liable to You for damages, including any direct, indirect, special,
      incidental, or consequential damages of any character arising as a
      result of this License or out of the use or inability to use the
      Work (including but not limited to damages for loss of goodwill,
      work stoppage, computer failure or malfunction, or any and all
      other commercial damages or losses), even if such Contributor
      has been advised of the possibility of such damages.

   9. Accepting Warranty or Additional Liability. While redistributing
      the Work or Derivative Works thereof, You may choose to offer,
      and charge a fee for, acceptance of support, warranty, indemnity,
      or other liability obligations and/or rights consistent with this
      License. However, in accepting such obligations, You may act only
      on Your own behalf and on Your sole responsibility, not on behalf
      of any other Contributor, and only if You agree to indemnify,
      defend, and hold each Contributor harmless for any liability
      incurred by, or claims asserted against, such Contributor by reason
      of your accepting any such warranty or additional liability.

   END OF TERMS AND CONDITIONS
~~~~

### BSD 2-Clause License

~~~~text
Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

1. Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright
   notice, this list of conditions and the following disclaimer in the
   documentation and/or other materials provided with the
   distribution.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
~~~~

### BSD 3-Clause License

~~~~text
Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

  * Redistributions of source code must retain the above copyright
    notice, this list of conditions and the following disclaimer.

  * Redistributions in binary form must reproduce the above copyright
    notice, this list of conditions and the following disclaimer in
    the documentation and/or other materials provided with the
    distribution.

  * Neither the name of the copyright holder nor the names of its
    contributors may be used to endorse or promote products derived
    from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
~~~~

### ISC License

~~~~text
Permission to use, copy, modify, and/or distribute this software for any purpose with or without
fee is hereby granted, provided that the above copyright notice and this permission notice appear
in all copies.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES WITH REGARD TO THIS
SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE
AUTHOR BE LIABLE FOR ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN ACTION OF CONTRACT,
NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF
THIS SOFTWARE.
~~~~

### zlib License

~~~~text
This software is provided 'as-is', without any express or implied warranty. In
no event will the authors be held liable for any damages arising from the use of
this software.

Permission is granted to anyone to use this software for any purpose, including
commercial applications, and to alter it and redistribute it freely, subject to
the following restrictions:

 1. The origin of this software must not be misrepresented; you must not claim
    that you wrote the original software. If you use this software in a product,
    an acknowledgment in the product documentation would be appreciated but is
    not required.

 2. Altered source versions must be plainly marked as such, and must not be
    misrepresented as being the original software.

 3. This notice may not be removed or altered from any source distribution.
~~~~

### Boost Software License 1.0

~~~~text
Boost Software License - Version 1.0 - August 17th, 2003

Permission is hereby granted, free of charge, to any person or organization
obtaining a copy of the software and accompanying documentation covered by
this license (the "Software") to use, reproduce, display, distribute,
execute, and transmit the Software, and to prepare derivative works of the
Software, and to permit third-parties to whom the Software is furnished to
do so, all subject to the following:

The copyright notices in the Software and this entire statement, including
the above license grant, this restriction and the following disclaimer,
must be included in all copies of the Software, in whole or in part, and
all derivative works of the Software, unless such copies or derivative
works are solely in the form of machine-executable object code generated by
a source language processor.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE, TITLE AND NON-INFRINGEMENT. IN NO EVENT
SHALL THE COPYRIGHT HOLDERS OR ANYONE DISTRIBUTING THE SOFTWARE BE LIABLE
FOR ANY DAMAGES OR OTHER LIABILITY, WHETHER IN CONTRACT, TORT OR OTHERWISE,
ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.
~~~~

### Mozilla Public License 2.0

~~~~text
Mozilla Public License Version 2.0
==================================

1. Definitions
--------------

1.1. "Contributor"
    means each individual or legal entity that creates, contributes to
    the creation of, or owns Covered Software.

1.2. "Contributor Version"
    means the combination of the Contributions of others (if any) used
    by a Contributor and that particular Contributor's Contribution.

1.3. "Contribution"
    means Covered Software of a particular Contributor.

1.4. "Covered Software"
    means Source Code Form to which the initial Contributor has attached
    the notice in Exhibit A, the Executable Form of such Source Code
    Form, and Modifications of such Source Code Form, in each case
    including portions thereof.

1.5. "Incompatible With Secondary Licenses"
    means

    (a) that the initial Contributor has attached the notice described
        in Exhibit B to the Covered Software; or

    (b) that the Covered Software was made available under the terms of
        version 1.1 or earlier of the License, but not also under the
        terms of a Secondary License.

1.6. "Executable Form"
    means any form of the work other than Source Code Form.

1.7. "Larger Work"
    means a work that combines Covered Software with other material, in 
    a separate file or files, that is not Covered Software.

1.8. "License"
    means this document.

1.9. "Licensable"
    means having the right to grant, to the maximum extent possible,
    whether at the time of the initial grant or subsequently, any and
    all of the rights conveyed by this License.

1.10. "Modifications"
    means any of the following:

    (a) any file in Source Code Form that results from an addition to,
        deletion from, or modification of the contents of Covered
        Software; or

    (b) any new file in Source Code Form that contains any Covered
        Software.

1.11. "Patent Claims" of a Contributor
    means any patent claim(s), including without limitation, method,
    process, and apparatus claims, in any patent Licensable by such
    Contributor that would be infringed, but for the grant of the
    License, by the making, using, selling, offering for sale, having
    made, import, or transfer of either its Contributions or its
    Contributor Version.

1.12. "Secondary License"
    means either the GNU General Public License, Version 2.0, the GNU
    Lesser General Public License, Version 2.1, the GNU Affero General
    Public License, Version 3.0, or any later versions of those
    licenses.

1.13. "Source Code Form"
    means the form of the work preferred for making modifications.

1.14. "You" (or "Your")
    means an individual or a legal entity exercising rights under this
    License. For legal entities, "You" includes any entity that
    controls, is controlled by, or is under common control with You. For
    purposes of this definition, "control" means (a) the power, direct
    or indirect, to cause the direction or management of such entity,
    whether by contract or otherwise, or (b) ownership of more than
    fifty percent (50%) of the outstanding shares or beneficial
    ownership of such entity.

2. License Grants and Conditions
--------------------------------

2.1. Grants

Each Contributor hereby grants You a world-wide, royalty-free,
non-exclusive license:

(a) under intellectual property rights (other than patent or trademark)
    Licensable by such Contributor to use, reproduce, make available,
    modify, display, perform, distribute, and otherwise exploit its
    Contributions, either on an unmodified basis, with Modifications, or
    as part of a Larger Work; and

(b) under Patent Claims of such Contributor to make, use, sell, offer
    for sale, have made, import, and otherwise transfer either its
    Contributions or its Contributor Version.

2.2. Effective Date

The licenses granted in Section 2.1 with respect to any Contribution
become effective for each Contribution on the date the Contributor first
distributes such Contribution.

2.3. Limitations on Grant Scope

The licenses granted in this Section 2 are the only rights granted under
this License. No additional rights or licenses will be implied from the
distribution or licensing of Covered Software under this License.
Notwithstanding Section 2.1(b) above, no patent license is granted by a
Contributor:

(a) for any code that a Contributor has removed from Covered Software;
    or

(b) for infringements caused by: (i) Your and any other third party's
    modifications of Covered Software, or (ii) the combination of its
    Contributions with other software (except as part of its Contributor
    Version); or

(c) under Patent Claims infringed by Covered Software in the absence of
    its Contributions.

This License does not grant any rights in the trademarks, service marks,
or logos of any Contributor (except as may be necessary to comply with
the notice requirements in Section 3.4).

2.4. Subsequent Licenses

No Contributor makes additional grants as a result of Your choice to
distribute the Covered Software under a subsequent version of this
License (see Section 10.2) or under the terms of a Secondary License (if
permitted under the terms of Section 3.3).

2.5. Representation

Each Contributor represents that the Contributor believes its
Contributions are its original creation(s) or it has sufficient rights
to grant the rights to its Contributions conveyed by this License.

2.6. Fair Use

This License is not intended to limit any rights You have under
applicable copyright doctrines of fair use, fair dealing, or other
equivalents.

2.7. Conditions

Sections 3.1, 3.2, 3.3, and 3.4 are conditions of the licenses granted
in Section 2.1.

3. Responsibilities
-------------------

3.1. Distribution of Source Form

All distribution of Covered Software in Source Code Form, including any
Modifications that You create or to which You contribute, must be under
the terms of this License. You must inform recipients that the Source
Code Form of the Covered Software is governed by the terms of this
License, and how they can obtain a copy of this License. You may not
attempt to alter or restrict the recipients' rights in the Source Code
Form.

3.2. Distribution of Executable Form

If You distribute Covered Software in Executable Form then:

(a) such Covered Software must also be made available in Source Code
    Form, as described in Section 3.1, and You must inform recipients of
    the Executable Form how they can obtain a copy of such Source Code
    Form by reasonable means in a timely manner, at a charge no more
    than the cost of distribution to the recipient; and

(b) You may distribute such Executable Form under the terms of this
    License, or sublicense it under different terms, provided that the
    license for the Executable Form does not attempt to limit or alter
    the recipients' rights in the Source Code Form under this License.

3.3. Distribution of a Larger Work

You may create and distribute a Larger Work under terms of Your choice,
provided that You also comply with the requirements of this License for
the Covered Software. If the Larger Work is a combination of Covered
Software with a work governed by one or more Secondary Licenses, and the
Covered Software is not Incompatible With Secondary Licenses, this
License permits You to additionally distribute such Covered Software
under the terms of such Secondary License(s), so that the recipient of
the Larger Work may, at their option, further distribute the Covered
Software under the terms of either this License or such Secondary
License(s).

3.4. Notices

You may not remove or alter the substance of any license notices
(including copyright notices, patent notices, disclaimers of warranty,
or limitations of liability) contained within the Source Code Form of
the Covered Software, except that You may alter any license notices to
the extent required to remedy known factual inaccuracies.

3.5. Application of Additional Terms

You may choose to offer, and to charge a fee for, warranty, support,
indemnity or liability obligations to one or more recipients of Covered
Software. However, You may do so only on Your own behalf, and not on
behalf of any Contributor. You must make it absolutely clear that any
such warranty, support, indemnity, or liability obligation is offered by
You alone, and You hereby agree to indemnify every Contributor for any
liability incurred by such Contributor as a result of warranty, support,
indemnity or liability terms You offer. You may include additional
disclaimers of warranty and limitations of liability specific to any
jurisdiction.

4. Inability to Comply Due to Statute or Regulation
---------------------------------------------------

If it is impossible for You to comply with any of the terms of this
License with respect to some or all of the Covered Software due to
statute, judicial order, or regulation then You must: (a) comply with
the terms of this License to the maximum extent possible; and (b)
describe the limitations and the code they affect. Such description must
be placed in a text file included with all distributions of the Covered
Software under this License. Except to the extent prohibited by statute
or regulation, such description must be sufficiently detailed for a
recipient of ordinary skill to be able to understand it.

5. Termination
--------------

5.1. The rights granted under this License will terminate automatically
if You fail to comply with any of its terms. However, if You become
compliant, then the rights granted under this License from a particular
Contributor are reinstated (a) provisionally, unless and until such
Contributor explicitly and finally terminates Your grants, and (b) on an
ongoing basis, if such Contributor fails to notify You of the
non-compliance by some reasonable means prior to 60 days after You have
come back into compliance. Moreover, Your grants from a particular
Contributor are reinstated on an ongoing basis if such Contributor
notifies You of the non-compliance by some reasonable means, this is the
first time You have received notice of non-compliance with this License
from such Contributor, and You become compliant prior to 30 days after
Your receipt of the notice.

5.2. If You initiate litigation against any entity by asserting a patent
infringement claim (excluding declaratory judgment actions,
counter-claims, and cross-claims) alleging that a Contributor Version
directly or indirectly infringes any patent, then the rights granted to
You by any and all Contributors for the Covered Software under Section
2.1 of this License shall terminate.

5.3. In the event of termination under Sections 5.1 or 5.2 above, all
end user license agreements (excluding distributors and resellers) which
have been validly granted by You or Your distributors under this License
prior to termination shall survive termination.

************************************************************************
*                                                                      *
*  6. Disclaimer of Warranty                                           *
*  -------------------------                                           *
*                                                                      *
*  Covered Software is provided under this License on an "as is"       *
*  basis, without warranty of any kind, either expressed, implied, or  *
*  statutory, including, without limitation, warranties that the       *
*  Covered Software is free of defects, merchantable, fit for a        *
*  particular purpose or non-infringing. The entire risk as to the     *
*  quality and performance of the Covered Software is with You.        *
*  Should any Covered Software prove defective in any respect, You     *
*  (not any Contributor) assume the cost of any necessary servicing,   *
*  repair, or correction. This disclaimer of warranty constitutes an   *
*  essential part of this License. No use of any Covered Software is   *
*  authorized under this License except under this disclaimer.         *
*                                                                      *
************************************************************************

************************************************************************
*                                                                      *
*  7. Limitation of Liability                                          *
*  --------------------------                                          *
*                                                                      *
*  Under no circumstances and under no legal theory, whether tort      *
*  (including negligence), contract, or otherwise, shall any           *
*  Contributor, or anyone who distributes Covered Software as          *
*  permitted above, be liable to You for any direct, indirect,         *
*  special, incidental, or consequential damages of any character      *
*  including, without limitation, damages for lost profits, loss of    *
*  goodwill, work stoppage, computer failure or malfunction, or any    *
*  and all other commercial damages or losses, even if such party      *
*  shall have been informed of the possibility of such damages. This   *
*  limitation of liability shall not apply to liability for death or   *
*  personal injury resulting from such party's negligence to the       *
*  extent applicable law prohibits such limitation. Some               *
*  jurisdictions do not allow the exclusion or limitation of           *
*  incidental or consequential damages, so this exclusion and          *
*  limitation may not apply to You.                                    *
*                                                                      *
************************************************************************

8. Litigation
-------------

Any litigation relating to this License may be brought only in the
courts of a jurisdiction where the defendant maintains its principal
place of business and such litigation shall be governed by laws of that
jurisdiction, without reference to its conflict-of-law provisions.
Nothing in this Section shall prevent a party's ability to bring
cross-claims or counter-claims.

9. Miscellaneous
----------------

This License represents the complete agreement concerning the subject
matter hereof. If any provision of this License is held to be
unenforceable, such provision shall be reformed only to the extent
necessary to make it enforceable. Any law or regulation which provides
that the language of a contract shall be construed against the drafter
shall not be used to construe this License against a Contributor.

10. Versions of the License
---------------------------

10.1. New Versions

Mozilla Foundation is the license steward. Except as provided in Section
10.3, no one other than the license steward has the right to modify or
publish new versions of this License. Each version will be given a
distinguishing version number.

10.2. Effect of New Versions

You may distribute the Covered Software under the terms of the version
of the License under which You originally received the Covered Software,
or under the terms of any subsequent version published by the license
steward.

10.3. Modified Versions

If you create software not governed by this License, and you want to
create a new license for such software, you may create and use a
modified version of this License if you rename the license and remove
any references to the name of the license steward (except to note that
such modified license differs from this License).

10.4. Distributing Source Code Form that is Incompatible With Secondary
Licenses

If You choose to distribute Source Code Form that is Incompatible With
Secondary Licenses under the terms of this version of the License, the
notice described in Exhibit B of this License must be attached.

Exhibit A - Source Code Form License Notice
-------------------------------------------

  This Source Code Form is subject to the terms of the Mozilla Public
  License, v. 2.0. If a copy of the MPL was not distributed with this
  file, You can obtain one at https://mozilla.org/MPL/2.0/.

If it is not possible or desirable to put the notice in a particular
file, then You may include the notice in a location (such as a LICENSE
file in a relevant directory) where a recipient would be likely to look
for such a notice.

You may add additional accurate notices of copyright ownership.

Exhibit B - "Incompatible With Secondary Licenses" Notice
---------------------------------------------------------

  This Source Code Form is "Incompatible With Secondary Licenses", as
  defined by the Mozilla Public License, v. 2.0.
~~~~

### Unicode License v3

~~~~text
UNICODE LICENSE V3

COPYRIGHT AND PERMISSION NOTICE

Copyright © 1991-2023 Unicode, Inc.

NOTICE TO USER: Carefully read the following legal agreement. BY
DOWNLOADING, INSTALLING, COPYING OR OTHERWISE USING DATA FILES, AND/OR
SOFTWARE, YOU UNEQUIVOCALLY ACCEPT, AND AGREE TO BE BOUND BY, ALL OF THE
TERMS AND CONDITIONS OF THIS AGREEMENT. IF YOU DO NOT AGREE, DO NOT
DOWNLOAD, INSTALL, COPY, DISTRIBUTE OR USE THE DATA FILES OR SOFTWARE.

Permission is hereby granted, free of charge, to any person obtaining a
copy of data files and any associated documentation (the "Data Files") or
software and any associated documentation (the "Software") to deal in the
Data Files or Software without restriction, including without limitation
the rights to use, copy, modify, merge, publish, distribute, and/or sell
copies of the Data Files or Software, and to permit persons to whom the
Data Files or Software are furnished to do so, provided that either (a)
this copyright and permission notice appear with all copies of the Data
Files or Software, or (b) this copyright and permission notice appear in
associated Documentation.

THE DATA FILES AND SOFTWARE ARE PROVIDED "AS IS", WITHOUT WARRANTY OF ANY
KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF
THIRD PARTY RIGHTS.

IN NO EVENT SHALL THE COPYRIGHT HOLDER OR HOLDERS INCLUDED IN THIS NOTICE
BE LIABLE FOR ANY CLAIM, OR ANY SPECIAL INDIRECT OR CONSEQUENTIAL DAMAGES,
OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS,
WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THE DATA
FILES OR SOFTWARE.

Except as contained in this notice, the name of a copyright holder shall
not be used in advertising or otherwise to promote the sale, use or other
dealings in these Data Files or Software without prior written
authorization of the copyright holder.
~~~~

### SIL Open Font License 1.1 (as shipped in assets/fonts/OFL.txt)

~~~~text
Copyright 2025 The Google Sans Project Authors (https://github.com/googlefonts/googlesans)

This Font Software is licensed under the SIL Open Font License, Version 1.1.
This license is copied below, and is also available with a FAQ at:
https://openfontlicense.org


-----------------------------------------------------------
SIL OPEN FONT LICENSE Version 1.1 - 26 February 2007
-----------------------------------------------------------

PREAMBLE
The goals of the Open Font License (OFL) are to stimulate worldwide
development of collaborative font projects, to support the font creation
efforts of academic and linguistic communities, and to provide a free and
open framework in which fonts may be shared and improved in partnership
with others.

The OFL allows the licensed fonts to be used, studied, modified and
redistributed freely as long as they are not sold by themselves. The
fonts, including any derivative works, can be bundled, embedded, 
redistributed and/or sold with any software provided that any reserved
names are not used by derivative works. The fonts and derivatives,
however, cannot be released under any other type of license. The
requirement for fonts to remain under this license does not apply
to any document created using the fonts or their derivatives.

DEFINITIONS
"Font Software" refers to the set of files released by the Copyright
Holder(s) under this license and clearly marked as such. This may
include source files, build scripts and documentation.

"Reserved Font Name" refers to any names specified as such after the
copyright statement(s).

"Original Version" refers to the collection of Font Software components as
distributed by the Copyright Holder(s).

"Modified Version" refers to any derivative made by adding to, deleting,
or substituting -- in part or in whole -- any of the components of the
Original Version, by changing formats or by porting the Font Software to a
new environment.

"Author" refers to any designer, engineer, programmer, technical
writer or other person who contributed to the Font Software.

PERMISSION & CONDITIONS
Permission is hereby granted, free of charge, to any person obtaining
a copy of the Font Software, to use, study, copy, merge, embed, modify,
redistribute, and sell modified and unmodified copies of the Font
Software, subject to the following conditions:

1) Neither the Font Software nor any of its individual components,
in Original or Modified Versions, may be sold by itself.

2) Original or Modified Versions of the Font Software may be bundled,
redistributed and/or sold with any software, provided that each copy
contains the above copyright notice and this license. These can be
included either as stand-alone text files, human-readable headers or
in the appropriate machine-readable metadata fields within text or
binary files as long as those fields can be easily viewed by the user.

3) No Modified Version of the Font Software may use the Reserved Font
Name(s) unless explicit written permission is granted by the corresponding
Copyright Holder. This restriction only applies to the primary font name as
presented to the users.

4) The name(s) of the Copyright Holder(s) or the Author(s) of the Font
Software shall not be used to promote, endorse or advertise any
Modified Version, except to acknowledge the contribution(s) of the
Copyright Holder(s) and the Author(s) or with their explicit written
permission.

5) The Font Software, modified or unmodified, in part or in whole,
must be distributed entirely under this license, and must not be
distributed under any other license. The requirement for fonts to
remain under this license does not apply to any document created
using the Font Software.

TERMINATION
This license becomes null and void if any of the above conditions are
not met.

DISCLAIMER
THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT
OF COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL THE
COPYRIGHT HOLDER BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL
DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM
OTHER DEALINGS IN THE FONT SOFTWARE.
~~~~

### Ubuntu Font Licence 1.0

~~~~text
-------------------------------
UBUNTU FONT LICENCE Version 1.0
-------------------------------

PREAMBLE
This licence allows the licensed fonts to be used, studied, modified and
redistributed freely. The fonts, including any derivative works, can be
bundled, embedded, and redistributed provided the terms of this licence
are met. The fonts and derivatives, however, cannot be released under
any other licence. The requirement for fonts to remain under this
licence does not require any document created using the fonts or their
derivatives to be published under this licence, as long as the primary
purpose of the document is not to be a vehicle for the distribution of
the fonts.

DEFINITIONS
"Font Software" refers to the set of files released by the Copyright
Holder(s) under this licence and clearly marked as such. This may
include source files, build scripts and documentation.

"Original Version" refers to the collection of Font Software components
as received under this licence.

"Modified Version" refers to any derivative made by adding to, deleting,
or substituting -- in part or in whole -- any of the components of the
Original Version, by changing formats or by porting the Font Software to
a new environment.

"Copyright Holder(s)" refers to all individuals and companies who have a
copyright ownership of the Font Software.

"Substantially Changed" refers to Modified Versions which can be easily
identified as dissimilar to the Font Software by users of the Font
Software comparing the Original Version with the Modified Version.

To "Propagate" a work means to do anything with it that, without
permission, would make you directly or secondarily liable for
infringement under applicable copyright law, except executing it on a
computer or modifying a private copy. Propagation includes copying,
distribution (with or without modification and with or without charging
a redistribution fee), making available to the public, and in some
countries other activities as well.

PERMISSION & CONDITIONS
This licence does not grant any rights under trademark law and all such
rights are reserved.

Permission is hereby granted, free of charge, to any person obtaining a
copy of the Font Software, to propagate the Font Software, subject to
the below conditions:

1) Each copy of the Font Software must contain the above copyright
notice and this licence. These can be included either as stand-alone
text files, human-readable headers or in the appropriate machine-
readable metadata fields within text or binary files as long as those
fields can be easily viewed by the user.

2) The font name complies with the following:
(a) The Original Version must retain its name, unmodified.
(b) Modified Versions which are Substantially Changed must be renamed to
avoid use of the name of the Original Version or similar names entirely.
(c) Modified Versions which are not Substantially Changed must be
renamed to both (i) retain the name of the Original Version and (ii) add
additional naming elements to distinguish the Modified Version from the
Original Version. The name of such Modified Versions must be the name of
the Original Version, with "derivative X" where X represents the name of
the new work, appended to that name.

3) The name(s) of the Copyright Holder(s) and any contributor to the
Font Software shall not be used to promote, endorse or advertise any
Modified Version, except (i) as required by this licence, (ii) to
acknowledge the contribution(s) of the Copyright Holder(s) or (iii) with
their explicit written permission.

4) The Font Software, modified or unmodified, in part or in whole, must
be distributed entirely under this licence, and must not be distributed
under any other licence. The requirement for fonts to remain under this
licence does not affect any document created using the Font Software,
except any version of the Font Software extracted from a document
created using the Font Software may only be distributed under this
licence.

TERMINATION
This licence becomes null and void if any of the above conditions are
not met.

DISCLAIMER
THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF
COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL THE
COPYRIGHT HOLDER BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL
DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM OTHER
DEALINGS IN THE FONT SOFTWARE.
~~~~

### Hack Regular font notices (MIT, DejaVu public domain, Bitstream Vera License)

~~~~text
The work in the Hack project is Copyright 2018 Source Foundry Authors and licensed under the MIT License

The work in the DejaVu project was committed to the public domain.

Bitstream Vera Sans Mono Copyright 2003 Bitstream Inc. and licensed under the Bitstream Vera License with Reserved Font Names "Bitstream" and "Vera"
MIT License

Copyright (c) 2018 Source Foundry Authors

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
BITSTREAM VERA LICENSE

Copyright (c) 2003 by Bitstream, Inc. All Rights Reserved. Bitstream Vera is a trademark of Bitstream, Inc.

Permission is hereby granted, free of charge, to any person obtaining a copy of the fonts accompanying this license ("Fonts") and associated documentation files (the "Font Software"), to reproduce and distribute the Font Software, including without limitation the rights to use, copy, merge, publish, distribute, and/or sell copies of the Font Software, and to permit persons to whom the Font Software is furnished to do so, subject to the following conditions:

The above copyright and trademark notices and this permission notice shall be included in all copies of one or more of the Font Software typefaces.

The Font Software may be modified, altered, or added to, and in particular the designs of glyphs or characters in the Fonts may be modified and additional glyphs or characters may be added to the Fonts, only if the fonts are renamed to names not containing either the words "Bitstream" or the word "Vera".

This License becomes null and void to the extent applicable to Fonts or Font Software that has been modified and is distributed under the "Bitstream Vera" names.

The Font Software may be sold as part of a larger software package but no copy of one or more of the Font Software typefaces may be sold by itself.

THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL BITSTREAM OR THE GNOME FOUNDATION BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM OTHER DEALINGS IN THE FONT SOFTWARE.

Except as contained in this notice, the names of Gnome, the Gnome Foundation, and Bitstream Inc., shall not be used in advertising or otherwise to promote the sale, use or other dealings in this Font Software without prior written authorization from the Gnome Foundation or Bitstream Inc., respectively. For further information, contact: fonts at gnome dot org.
~~~~

### emoji-icon-font MIT License

~~~~text
MIT License

Copyright (c) 2014 John Slegers

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
~~~~

### egui-icons subset notice

~~~~text
egui-icons.ttf

A subset of emoji-icon-font.ttf (https://github.com/jslegers/emoji-icon-font),
containing only the five glyphs that egui exposes as `egui::special_emojis`:

    U+E618  the Android logo
    U+E61F  the Windows logo
    U+E624  the GitHub logo
    U+E625  the word `git`
    U+F8FF  the Apple logo

No platform font has these, so egui bundles them even when the rest of
emoji-icon-font.ttf is left out (the `monochrome_emoji_fonts` feature).

Regenerate with:

    pip install fonttools
    python3 -m fontTools.subset emoji-icon-font.ttf \
        --unicodes=E618,E61F,E624,E625,F8FF \
        --no-hinting --desubroutinize \
        --output-file=egui-icons.ttf

The license is that of emoji-icon-font.ttf: see emoji-icon-font-mit-license.txt.
~~~~
