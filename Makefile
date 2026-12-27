
# 将 workspace 版本升到 VERSION，并同步依赖、文档示例与 CHANGELOG
.PHONY: bump
bump:
	@test -n "$(VERSION)" || (echo "usage: make bump VERSION=0.2.0" && exit 1)
	@python3 scripts/bump-version.py "$(VERSION)"

.PHONY: bump-dry-run
bump-dry-run:
	@test -n "$(VERSION)" || (echo "usage: make bump-dry-run VERSION=0.2.0" && exit 1)
	@python3 scripts/bump-version.py --dry-run "$(VERSION)"

# uint test
.PHONY: ut
ut:
	@echo "Running uint-test..."
	@cargo tarpaulin --out Html --features full,tracing --engine llvm
	@echo "Done."

.PHONY: doc
doc:
	@echo "Generating documentation..."
	@cargo doc --no-deps --features full,tracing
	@echo "Done."

# 按依赖拓扑发布全部 workspace crate 到 crates.io（需先 cargo login）
.PHONY: publish-dry-run
publish-dry-run:
	@echo "Dry-run publishing workspace to crates.io..."
	@cargo publish --workspace --dry-run --registry crates-io
	@echo "Done."

.PHONY: publish
publish:
	@echo "Publishing workspace to crates.io..."
	@cargo publish --workspace --registry crates-io
	@echo "Done."
