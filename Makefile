EXT_NAME = fast_polylines
RUBY_FLAG = -I lib -r $(EXT_NAME)

##@ Utility

FMT_TITLE='\\033[7\;1m'
FMT_PRIMARY='\\033[36m'
FMT_END='\\033[0m'
.PHONY: help
help: ## Shows this help menu
	@printf -- "                               FAST-POLYLINES\n"
	@printf -- "---------------------------------------------------------------------------\n"
	@awk ' \
			BEGIN {FS = ":.*##"; printf "Usage: make ${FMT_PRIMARY}<target>${FMT_END}\n"} \
	    	/^[a-zA-Z0-9_-]+:.*?##/ { printf "  $(FMT_PRIMARY)%-30s$(FMT_END) %s\n", $$1, $$2 } \
			/^##@/ { printf "\n$(FMT_TITLE) %s $(FMT_END)\n", substr($$0, 5) } \
		' $(MAKEFILE_LIST)

.PHONY: console
console: ext ## Runs an irb console with fast-polylines
	irb $(RUBY_FLAG)

.PHONY: test
test: ext ## Runs tests
	bundle exec rspec

.PHONY: memcheck
memcheck: ext ## Run the memory check
	bundle exec ruby_memcheck $(RUBY_FLAG) -r rspec/autorun -e '' -- spec

.PHONY: rubocop
rubocop: ## Checks ruby syntax
	bundle exec rubocop

.PHONY: benchmark
benchmark: ext ## Run the benchmark
	bundle exec ruby $(RUBY_FLAG) ./perf/benchmark.rb

.PHONY: publish
publish: test ## Publish to rubygems
	gem build
	gem push fast-polylines-*.gem

##@ Rust extension

.PHONY: ext
ext: ## Compiles the Rust extension
	bundle exec rake compile

.PHONY: clean
clean: ## Cleans compiled stuff
	bundle exec rake clobber
	rm -f fast-polylines-*.gem
