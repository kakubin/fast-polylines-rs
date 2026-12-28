# Fast Polylines

[![Gem](https://img.shields.io/gem/v/fast-polylines)](https://rubygems.org/gems/fast-polylines)
[![Continuous Integration Status](https://github.com/klaxit/fast-polylines/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/klaxit/fast-polylines/actions?query=workflow%3A%22Continuous+Integration%22)

Implementation of the [Google polyline algorithm][algorithm].

**BREAKING CHANGES:** The version 2 of FastPolylines includes breaking changes, see [Migrate from V1](#migrate-from-V1)

Written in Rust, about **230x faster encoding** and **150x faster decoding** than
[Joshua Clayton's gem][polylines].

`make benchmark` on an Apple M3, with Ruby 3.4.4:

```
——————————————————————————————— ENCODING ————————————————————————————————

Calculating -------------------------------------
           Polylines      5.216k (± 2.4%) i/s  (191.73 μs/i) -     26.220k in   5.027291s
       FastPolylines      1.207M (± 3.2%) i/s  (828.72 ns/i) -      6.129M in   5.079321s

Comparison:
       FastPolylines:  1206684.1 i/s
           Polylines:     5215.5 i/s - 231.36x  slower


——————————————————————————————— DECODING ————————————————————————————————

Calculating -------------------------------------
           Polylines      3.392k (± 2.1%) i/s  (294.85 μs/i) -     17.238k in   5.082572s
       FastPolylines    506.063k (± 3.3%) i/s    (1.98 μs/i) -      2.544M in   5.027535s

Comparison:
       FastPolylines:   506062.7 i/s
           Polylines:     3391.6 i/s - 149.21x  slower
```

## Install

```bash
gem install fast-polylines
```

or in your `Gemfile`:

```ruby
gem "fast-polylines", "~> 3.0"
```

Ruby >= 3.2 is required, along with [Rust][rust] >= 1.85 to compile the extension.

## Usage

```ruby
require "fast_polylines"

FastPolylines.encode([[38.5, -120.2], [40.7, -120.95], [43.252, -126.453]])
# "_p~iF~ps|U_ulLnnqC_mqNvxq`@"

FastPolylines.decode("_p~iF~ps|U_ulLnnqC_mqNvxq`@")
# [[38.5, -120.2], [40.7, -120.95], [43.252, -126.453]]
```

## Advanced usage

**Use a different precision**

Default precision is `5` decimals, to use a precision of `6`:

```ruby
FastPolylines.encode([[38.5, -120.2], [40.7, -120.95], [43.252, -126.453]], 6)
# "_izlhA~rlgdF_{geC~ywl@_kwzCn`{nI"

FastPolylines.decode("_izlhA~rlgdF_{geC~ywl@_kwzCn`{nI", 6)
# [[38.5, -120.2], [40.7, -120.95], [43.252, -126.453]]
```

The precision max is `13`.

## Migrate from V1

**TL;DR:**

```ruby
# before
require "fast-polylines"
FastPolylines::Encoder.encode([[1.2, 1.2], [2.4, 2.4]], 1e6)
# after
require "fast_polylines"
FastPolylines.encode([[1.2, 1.2], [2.4, 2.4]], 6)
```

**Detailled:**

The new version of `FastPolylines` doesn't support precision more than `1e13`,
you should not consider using it anyway since [it is way too precise][xkcd].

`Encoder` and `Decoder` modules are deprecated in favor of the single parent
module. Even though you can still use those, a deprecation warning will be
printed.

The precision is now an integer representing the number of decimals. It is
slightly smaller, and mostly this will avoid having any float value as
precision.

The file name to require is now snake_cased, you'll have to require
`fast_polylines`. The gem name stays the same however.

## Run the Benchmark

You can run the benchmark with `make benchmark`.

## Contributing

```bash
git clone git@github.com:klaxit/fast-polylines
cd fast-polylines
bundle install
# Implement a feature, resolve a bug...
make rubocop
make test
git commit "My new feature!"
# Make a PR
```

There is a `make console` command as well to open a ruby console with the
current version loaded.

[And here's a good starting point for Ruby extensions in Rust.][rb-sys]

## License

Please see LICENSE

[algorithm]: https://code.google.com/apis/maps/documentation/utilities/polylinealgorithm.html
[polylines]: https://github.com/joshuaclayton/polylines
[xkcd]: https://xkcd.com/2170/
[rust]: https://www.rust-lang.org/tools/install
[rb-sys]: https://oxidize-rb.github.io/rb-sys/
