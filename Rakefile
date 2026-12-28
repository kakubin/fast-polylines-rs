# frozen_string_literal: true

require "bundler/gem_tasks"
require "rspec/core/rake_task"
require "rb_sys/extensiontask"

GEMSPEC = Gem::Specification.load("fast-polylines.gemspec")

RbSys::ExtensionTask.new("fast_polylines", GEMSPEC) do |ext|
  ext.lib_dir = "lib/fast_polylines"
end

RSpec::Core::RakeTask.new(spec: :compile)

task default: :spec
