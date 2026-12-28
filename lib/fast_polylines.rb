# frozen_string_literal: true

require_relative "fast_polylines/version"
require "fast_polylines/fast_polylines"

# Implementation of the
# [Google polyline algorithm](https://developers.google.com/maps/documentation/utilities/polylinealgorithm).
#
# Install it with `gem install fast-polylines`, and then:
#
#     require "fast_polylines"
#
#     FastPolylines.encode([[38.5, -120.2], [40.7, -120.95], [43.252, -126.453]])
#     # "_p~iF~ps|U_ulLnnqC_mqNvxq`@"
#
#     FastPolylines.decode("_p~iF~ps|U_ulLnnqC_mqNvxq`@")
#     # [[38.5, -120.2], [40.7, -120.95], [43.252, -126.453]]
#
# You can set an arbitrary precision for your coordinates to be encoded/decoded. It may be from 0
# to 13 decimal digits. However, 13 may be [too much](https://xkcd.com/2170/).
#
# Both methods are implemented in Rust, see `ext/fast_polylines/src`.
module FastPolylines
  # @!method self.decode(polyline, precision = 5)
  #   Decode a polyline to a list of coordinates (lat, lng tuples). You may
  #   set an arbitrary coordinate precision, however, it **must match** the
  #   precision that was used for encoding.
  #   @param polyline [String]
  #   @param precision [Integer]
  #   @return [Array<Array(Float, Float)>] `[[lat, lng], ...]`

  # @!method self.encode(points, precision = 5)
  #   Encode a list of coordinates to a polyline, you may give a specific
  #   precision if you want to retain more (or less) than 5 digits of
  #   precision. The maximum is 13.
  #   @param points [Array<Array(Numeric, Numeric)>] `[[lat, lng], ...]`
  #   @param precision [Integer]
  #   @return [String]
end

module FastPolylines::Encoder
  # @deprecated Use {FastPolylines.encode} instead.
  def self.encode(points, precision = 1e5)
    warn "Deprecated use of `FastPolylines::Encoder.encode`, " \
         "use `FastPolylines.encode`."
    FastPolylines.encode(points, Math.log10(precision))
  end
end

module FastPolylines::Decoder
  # @deprecated Use {FastPolylines.decode} instead.
  def self.decode(polyline, precision = 1e5)
    warn "Deprecated use of `FastPolylines::Decoder.decode`, " \
         "use `FastPolylines.decode`."
    FastPolylines.decode(polyline, Math.log10(precision))
  end
end
