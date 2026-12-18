.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1419 demo
serve: build
	./bin/ara1419 serve
grafico: build
	./bin/ara1419 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1419 grafico /tmp/ara1419-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1419-grafico-check.svg
	./bin/ara1419 demo > /dev/null
	./bin/ara1419 track exemplo/approaches.json > /dev/null
clean:
	cargo clean
