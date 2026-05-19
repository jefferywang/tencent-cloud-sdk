
# uint test
.PHONY: ut
ut:
	@echo "Running uint-test..."
	@cargo tarpaulin --out Html --all-features --engine llvm
	@echo "Done."

.PHONY: doc
doc:
	@echo "Generating documentation..."
	@cargo doc --no-deps --all-features
	@echo "Done."
