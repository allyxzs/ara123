# ARA 123 — Geometria Viva
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara123 demo

serve: build
	./bin/ara123 serve

grafico: build
	./bin/ara123 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara123 grafico /tmp/grafico-123.svg
	diff assets/grafico.svg /tmp/grafico-123.svg
	./bin/ara123 demo > /dev/null
	./bin/ara123 calcular exemplo/forma.json > /dev/null

clean:
	cargo clean
