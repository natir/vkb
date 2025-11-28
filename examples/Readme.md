# Vkb examples/test data generator

It's a python package, to generate fake data to test vkb.

## Requirement

- python 3.12
- uv

Python dependency (manage by uv):
- click
- intervaltree
- numpy
- polars

Developement dependency (manage by uv):
- pytest
- isort
- mypy

## Usage

```bash
> uv run generator -h
Usage: generator [OPTIONS] COMMAND1 [ARGS]... [COMMAND2 [ARGS]...]...

  Run generator.

Options:
  -t, --threads INTEGER RANGE  Number of threads usable  [default: 1; x>=0]
  -s, --seed INTEGER           Seed of random  [default: 42]
  -v, --verbose                Verbosity level  [0<=x<=4]
  -V, --version BOOLEAN        Show version of generator
  -h, --help                   Show this message and exit.

Commands:
  annotation  Create annotation required variant.
  coverage    Create coverage curve.
  genotyping  Create genotyping required variant.
  symptom     Create vkb symptom table (medical information).
  unified     Create data for unified catalog table.
  variant     Create variant.
```

Check individual help of each subcommand for details

Full run:
```bash
mkdir -p data/default/
uv run generator -vvvv \
    reference -o data/default/reference.fasta \
    coverage -o data/default/coverage.csv -c 10 -f Csv \
    variant -o data/default/variant.csv -n 100 -f Csv \
    annotation -v data/default/variant.csv -o data/default/gnomad.csv -a Gnomad -f Csv \
    annotation -v data/default/variant.csv -o data/default/clinvar.csv -f Csv -a Clinvar \
    annotation -v data/default/variant.csv -o data/default/vep_snpeff.csv -f Csv -a VepSnpeff \
    annotation -v data/default/variant.csv -o data/default/annotsv.csv -f Csv -a AnnotSv \
    genotyping -v data/default/variant.csv -o data/default/genotyping.csv -n 10 -f Csv \
    symptom -o data/default/symptom.csv -n 10 -f Csv \
    unified -o data/default/unified.csv -a Gnomad -a Clinvar -a VepSnpeff -a AnnotSv -f Csv -v 100 -s 10 -c 10
```

## Contribution

After make your change and before made a pull request please:
- write test
- run `uv run pytest`
- run `uv run ruff format`
- run `uv run ruff check`

You could ignore element of this todo list but you must justify why.
