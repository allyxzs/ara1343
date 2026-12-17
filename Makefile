.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1343 demo
serve: build
	./bin/ara1343 serve
grafico: build
	./bin/ara1343 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1343 grafico /tmp/ara1343-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1343-grafico-check.svg
	./bin/ara1343 demo > /dev/null
	./bin/ara1343 explore exemplo/grafo.json > /dev/null
clean:
	cargo clean
