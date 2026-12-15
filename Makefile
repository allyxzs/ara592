# ARA 592 — Colecionismo
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara592 demo

serve: build
	./bin/ara592 serve

grafico: build
	./bin/ara592 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara592 acervo exemplo/acervo.json
	./bin/ara592 grafico /tmp/grafico-592.svg
	diff assets/grafico.svg /tmp/grafico-592.svg

clean:
	cargo clean
