.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1703 demo
serve: build
	./bin/ara1703 serve
grafico: build
	./bin/ara1703 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1703 grafico /tmp/ara1703-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1703-grafico-check.svg
	./bin/ara1703 demo > /dev/null
	./bin/ara1703 plan exemplo/sessoes.json > /dev/null
clean:
	cargo clean
