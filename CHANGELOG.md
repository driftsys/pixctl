# Changelog

## [0.1.3] (2026-12-25)

### Features

- **docs:** add an agent skill for pixctl ([#21]) ([b6c971f])

### Documentation

- **repo:** format with prim 0.11 ([#23]) ([3a4d2c9])
- **docs:** remove an old version number from the README ([#22]) ([c3b4c8a])

### Bug Fixes

- **docs:** tell agents what to do when Calibri reads too small ([#26])
  ([856694b]), refs [#9]

[0.1.3]: https://github.com/driftsys/pixctl/compare/v0.1.2...v0.1.3
[b6c971f]: https://github.com/driftsys/pixctl/commit/b6c971f
[#21]: https://github.com/driftsys/pixctl/issues/21
[3a4d2c9]: https://github.com/driftsys/pixctl/commit/3a4d2c9
[#23]: https://github.com/driftsys/pixctl/issues/23
[c3b4c8a]: https://github.com/driftsys/pixctl/commit/c3b4c8a
[#22]: https://github.com/driftsys/pixctl/issues/22
[856694b]: https://github.com/driftsys/pixctl/commit/856694b
[#26]: https://github.com/driftsys/pixctl/issues/26
[#9]: https://github.com/driftsys/pixctl/issues/9

## [0.1.2] (2026-12-22)

### Bug Fixes

- **check:** review images whose smaller text is below 11 px ([#20])
  ([48b2234]), closes [#19]
- **inspect:** group glyphs into text lines by region ([#17]) ([efce16d]), refs
  [#9], [#16]
- **inspect:** stop the EMF/WMF converter on Ctrl-C ([#15]) ([cc5729e]), closes
  [#12]

### Documentation

- **inspect:** record why short and mixed text stay uncertain ([#18])
  ([0420386]), closes [#16]

### Features

- **inspect:** just eval — private font-estimate evaluation ([#13])
  ([ea546ec])

[0.1.2]: https://github.com/driftsys/pixctl/compare/v0.1.1...v0.1.2
[48b2234]: https://github.com/driftsys/pixctl/commit/48b2234
[#20]: https://github.com/driftsys/pixctl/issues/20
[#19]: https://github.com/driftsys/pixctl/issues/19
[efce16d]: https://github.com/driftsys/pixctl/commit/efce16d
[#17]: https://github.com/driftsys/pixctl/issues/17
[#9]: https://github.com/driftsys/pixctl/issues/9
[#16]: https://github.com/driftsys/pixctl/issues/16
[cc5729e]: https://github.com/driftsys/pixctl/commit/cc5729e
[#15]: https://github.com/driftsys/pixctl/issues/15
[#12]: https://github.com/driftsys/pixctl/issues/12
[0420386]: https://github.com/driftsys/pixctl/commit/0420386
[#18]: https://github.com/driftsys/pixctl/issues/18
[ea546ec]: https://github.com/driftsys/pixctl/commit/ea546ec
[#13]: https://github.com/driftsys/pixctl/issues/13

## [0.1.1] (2026-11-23)

### Features

- **inspect:** convert EMF and WMF inputs through Inkscape or LibreOffice
  ([#11]) ([bf67435])
- **fit:** lossless WebP output ([#10]) ([b745c8a])

### Documentation

- **docs:** record that padding and frame are pixctl-only ([#8]) ([023ad57])

[0.1.1]: https://github.com/driftsys/pixctl/compare/v0.1.0...v0.1.1
[bf67435]: https://github.com/driftsys/pixctl/commit/bf67435
[#11]: https://github.com/driftsys/pixctl/issues/11
[b745c8a]: https://github.com/driftsys/pixctl/commit/b745c8a
[#10]: https://github.com/driftsys/pixctl/issues/10
[023ad57]: https://github.com/driftsys/pixctl/commit/023ad57
[#8]: https://github.com/driftsys/pixctl/issues/8

## [0.1.0] (2026-11-13)

### Features

- **cli:** JSON envelope and clig.dev human output ([#7]) ([b1d27d6])
- **fit,check:** M2 check and fit commands ([#6]) ([684f185])
- **inspect:** M1 inspect command ([#5]) ([480d883])

[0.1.0]: https://github.com/driftsys/pixctl/compare/v0.0.1...v0.1.0
[b1d27d6]: https://github.com/driftsys/pixctl/commit/b1d27d6
[#7]: https://github.com/driftsys/pixctl/issues/7
[684f185]: https://github.com/driftsys/pixctl/commit/684f185
[#6]: https://github.com/driftsys/pixctl/issues/6
[480d883]: https://github.com/driftsys/pixctl/commit/480d883
[#5]: https://github.com/driftsys/pixctl/issues/5

## 0.0.1 (2026-11-11)

### Features

- scaffold pixctl CLI with stub commands ([b4831b2])

[b4831b2]: https://github.com/driftsys/pixctl/commit/b4831b2
