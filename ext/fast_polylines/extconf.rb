# frozen_string_literal: true

require "mkmf"
require "rb_sys/mkmf"

create_rust_makefile "fast_polylines/fast_polylines" do |config|
  # Lets the extension build on Rubies rb-sys has no precompiled API for yet
  # (e.g. ruby-head).
  config.use_stable_api_compiled_fallback = true

  # When Ruby 3.2 is compiled with a C23 compiler (e.g. GCC 15), its headers use
  # `bool` without including stdbool.h, which breaks the bindings generation.
  if RUBY_VERSION.start_with?("3.2.")
    clang_args = [ENV["BINDGEN_EXTRA_CLANG_ARGS"], "-include stdbool.h"].compact.join(" ")
    config.env = config.env.merge("BINDGEN_EXTRA_CLANG_ARGS" => clang_args)
  end
end
