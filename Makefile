.PHONY: test run install

install:
	pip install -e .

test:
	PYTHONPATH=src python -m unittest discover -s tests -v

run:
	python -m tool_teamfight_tactics_2026 --list
# wygu-dbd4
