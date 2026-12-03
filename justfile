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

# Adoption-source drift guard — campanas-8cf (review EDGE-001, 2026-12-03).
# checker/tests/adopt_red_first.rs pins both real pipelines "at HEAD";
# refuse when a pinned source drifts from its declared digest. On refusal:
# re-read the source, update the fixtures AND the digest here — never
# silently. Same pattern as DECLARED_CENSUS_COUNT above (invariant 6,
# dogfooded).
DECLARED_VANDELAY_FLIP_SHA := "5db34e1da508ee8adfa4a088edae382c92319f629ddeff95b816168a6a91efa5"
DECLARED_BOGART_PIPELINE_TREE_SHA := "17bd9b2dd6972c80bd53c2caeb2b4169d206483f3165c26d517acb6a983b981c"

# Print the digests the adoption fixtures currently pin.
adopt-digests:
    @sha256sum ../../at/vandelay/scripts/release_flip.sh | cut -d' ' -f1
    @cd ../../at/bogart/openspec/changes/add-release-pipeline && find . -type f | sort | xargs sha256sum | sha256sum | cut -d' ' -f1

# Refuse when an adopted source drifted from what the fixtures pin.
adopt-drift-check:
    #!/usr/bin/env bash
    got_flip=$(sha256sum ../../at/vandelay/scripts/release_flip.sh | cut -d' ' -f1)
    got_tree=$(cd ../../at/bogart/openspec/changes/add-release-pipeline && find . -type f | sort | xargs sha256sum | sha256sum | cut -d' ' -f1)
    status=0
    if [ "$got_flip" != "{{DECLARED_VANDELAY_FLIP_SHA}}" ]; then
        echo "REFUSED: vandelay release_flip.sh ($got_flip) drifted from the digest the adoption fixtures pin ({{DECLARED_VANDELAY_FLIP_SHA}}) — re-read the source, update the fixtures and this digest"
        status=1
    fi
    if [ "$got_tree" != "{{DECLARED_BOGART_PIPELINE_TREE_SHA}}" ]; then
        echo "REFUSED: bogart add-release-pipeline tree ($got_tree) drifted from the digest the adoption fixtures pin ({{DECLARED_BOGART_PIPELINE_TREE_SHA}}) — re-read the source, update the fixtures and this digest"
        status=1
    fi
    if [ "$status" -ne 0 ]; then exit "$status"; fi
    echo "ok: adoption-fixture sources match their pinned digests"
