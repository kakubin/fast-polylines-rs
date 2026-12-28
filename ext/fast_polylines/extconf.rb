# frozen_string_literal: true

require "mkmf"
require "rb_sys/mkmf"

create_rust_makefile "fast_polylines/fast_polylines" do |config|
  # Lets the extension build on Rubies rb-sys has no precompiled API for yet
  # (e.g. ruby-head).
  config.use_stable_api_compiled_fallback = true
end
