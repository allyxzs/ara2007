.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo:
	./bin/ara2007 demo
grafico:
	./bin/ara2007 grafico assets/grafico.svg
serve:
	./bin/ara2007 serve
assets:
	python3 tools/make_assets.py
check: test
	./bin/ara2007 grafico /tmp/ara2007-grafico-check.svg
	diff assets/grafico.svg /tmp/ara2007-grafico-check.svg
	./bin/ara2007 demo > /dev/null
	./bin/ara2007 decide exemplo/cenario.json > /dev/null
clean:
	rm -rf target __pycache__ tools/__pycache__ bin/.ara2007-bin
