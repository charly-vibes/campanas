# campanas justfile — derivation guards (declaration == extraction)

# Declared witness count for the local failure census. The census-count recipe
# extracts the real count from the id tables and refuses on drift — the count
# is never hand-maintained in prose (campanas invariant 6, dogfooded).
DECLARED_CENSUS_COUNT := "41"
CENSUS := "docs/investigation/2026-11-deployment-failure-census.org"

# Print the census witness count extracted from the id tables.
census-count:
    @grep -oE '^\| [A-H][0-9]+ ' "{{CENSUS}}" | sort -u | wc -l | tr -d ' '

# Refuse when the extracted count drifts from the declared count.
census-check:
    #!/usr/bin/env bash
    got=$(grep -oE '^\| [A-H][0-9]+ ' "{{CENSUS}}" | sort -u | wc -l | tr -d ' ')
    want="{{DECLARED_CENSUS_COUNT}}"
    if [ "$got" != "$want" ]; then
        echo "REFUSED: census id count $got != declared $want — update DECLARED_CENSUS_COUNT when rows change, never the prose"
        exit 1
    fi
    echo "ok: $got witness ids, count derivation matches declaration"
