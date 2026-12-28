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
# refuse when a pinned source drifts from its declared digest. Digests hash
# the COMMITTED state (git show / ls-tree at HEAD), never the working tree —
# a concurrent session's uncommitted WIP in the source repo must not flap
# the guard (live lesson 2026-12-03: bogart mid-edit flapped a
# working-tree hash). On refusal: re-read the source, update the fixtures
# AND the digest here — never silently. Same pattern as DECLARED_CENSUS_COUNT
# above (invariant 6, dogfooded).
DECLARED_VANDELAY_FLIP_SHA := "5db34e1da508ee8adfa4a088edae382c92319f629ddeff95b816168a6a91efa5"
DECLARED_BOGART_PIPELINE_TREE_SHA := "d319e2812614c6f8684d70767f4ad400c82ace76b8b09c5e19a19173f415a51f"
# Adopter tables + declarations mirrored in checker/tests/fixtures/adoption
# (campanas-dl0.3). Bundles are left out: every extraction changes them.
# dl0.26/dl0.27/dl0.30 re-pin: the adopters migrated to HEAD's checker
# (:passing subsets, canonical flags, M-gate gate probe on vandelay,
# principal/expect on both declarations) — the synthetic mirrors were
# re-read against the real files and already modeled the migrated shape
# (they seeded it); only the digests move.
DECLARED_VANDELAY_ADOPTION_SHA := "356c8faa6ed58cdc3e8e6a25d9a93cbe9c76884b17ba29ed986d71807a283905"
DECLARED_BOGART_ADOPTION_SHA := "79370b48b4eccff4b94ec383cbfe745078c0f3dde089a3356689a52f927f4e95"
VANDELAY_ADOPTION := "campanas/table.edn campanas/deploy.edn campanas/first-deploy.edn campanas/runbook.edn"
BOGART_ADOPTION := "deploy/campanas/table.edn deploy/campanas/declaration.edn"

# Print the digests the adoption fixtures currently pin (committed state).
# env -u: hook environments export GIT_DIR, which overrides -C and would
# point the subrepo commands at THIS repo's HEAD.
adopt-digests:
    @env -u GIT_DIR -u GIT_WORK_TREE -u GIT_INDEX_FILE git -C ../../at/vandelay show HEAD:scripts/release_flip.sh | sha256sum | cut -d' ' -f1
    @env -u GIT_DIR -u GIT_WORK_TREE -u GIT_INDEX_FILE git -C ../../at/bogart ls-tree -r HEAD openspec/changes/add-release-pipeline | sha256sum | cut -d' ' -f1
    @env -u GIT_DIR -u GIT_WORK_TREE -u GIT_INDEX_FILE git -C ../../at/vandelay ls-tree HEAD {{VANDELAY_ADOPTION}} | sha256sum | cut -d' ' -f1
    @env -u GIT_DIR -u GIT_WORK_TREE -u GIT_INDEX_FILE git -C ../../at/bogart ls-tree HEAD {{BOGART_ADOPTION}} | sha256sum | cut -d' ' -f1

# Refuse when an adopted source drifted from what the fixtures pin.
adopt-drift-check:
    #!/usr/bin/env bash
    got_flip=$(env -u GIT_DIR -u GIT_WORK_TREE -u GIT_INDEX_FILE git -C ../../at/vandelay show HEAD:scripts/release_flip.sh | sha256sum | cut -d' ' -f1)
    got_tree=$(env -u GIT_DIR -u GIT_WORK_TREE -u GIT_INDEX_FILE git -C ../../at/bogart ls-tree -r HEAD openspec/changes/add-release-pipeline | sha256sum | cut -d' ' -f1)
    got_vandelay=$(env -u GIT_DIR -u GIT_WORK_TREE -u GIT_INDEX_FILE git -C ../../at/vandelay ls-tree HEAD {{VANDELAY_ADOPTION}} | sha256sum | cut -d' ' -f1)
    got_bogart=$(env -u GIT_DIR -u GIT_WORK_TREE -u GIT_INDEX_FILE git -C ../../at/bogart ls-tree HEAD {{BOGART_ADOPTION}} | sha256sum | cut -d' ' -f1)
    status=0
    if [ "$got_flip" != "{{DECLARED_VANDELAY_FLIP_SHA}}" ]; then
        echo "REFUSED: vandelay release_flip.sh ($got_flip) drifted from the digest the adoption fixtures pin ({{DECLARED_VANDELAY_FLIP_SHA}}) — re-read the source, update the fixtures and this digest"
        status=1
    fi
    if [ "$got_tree" != "{{DECLARED_BOGART_PIPELINE_TREE_SHA}}" ]; then
        echo "REFUSED: bogart add-release-pipeline tree ($got_tree) drifted from the digest the adoption fixtures pin ({{DECLARED_BOGART_PIPELINE_TREE_SHA}}) — re-read the source, update the fixtures and this digest"
        status=1
    fi
    if [ "$got_vandelay" != "{{DECLARED_VANDELAY_ADOPTION_SHA}}" ]; then
        echo "REFUSED: vandelay adoption table/declarations ($got_vandelay) drifted from the pinned digest ({{DECLARED_VANDELAY_ADOPTION_SHA}}) — re-read them, update the synthetic mirrors in checker/tests/fixtures/adoption and this digest; never copy real values"
        status=1
    fi
    if [ "$got_bogart" != "{{DECLARED_BOGART_ADOPTION_SHA}}" ]; then
        echo "REFUSED: bogart adoption table/declaration ($got_bogart) drifted from the pinned digest ({{DECLARED_BOGART_ADOPTION_SHA}}) — re-read them, update the synthetic mirrors in checker/tests/fixtures/adoption and this digest; never copy real values"
        status=1
    fi
    if [ "$status" -ne 0 ]; then exit "$status"; fi
    echo "ok: adoption-fixture sources match their pinned digests"

# Enforcement ladder (see lefthook.yml header):
#   gate       — enforced at commit-msg (bd wrappers discard pre-commit exits)
#   gate-local — gate + suite + full-history secret scan (operator + pre-push)
#   ci         — runner-safe subset (GitHub Actions; no local-suite binaries,
#                no sibling repos)
# gate / gate-local / ci share their members verbatim — one rule per check,
# never a second copy.

# The README's CLI synopsis is stamped from the binary, never hand-edited
# (same discipline as census-check: derived, not maintained). The gate
# refuses on drift.
readme-synopsis:
    python3 scripts/stamp_synopsis.py

readme-synopsis-check:
    python3 scripts/stamp_synopsis.py --check

# The enforced commit gate: fast, fail-closed, all local.
gate:
    @just census-check
    @just adopt-drift-check
    @just readme-synopsis-check
    @just secrets-staged
    @just ah-check
    @just sad-check
    @just testaruda-doctor
    @just pretender-gate
    @just spk-lint
    @just bd-export-fresh
    @echo "gate: ok — enforced set passed"

# Local full pass: the gate plus the suite and the history-wide scan.
gate-local:
    @just gate
    @just test
    @just secrets-history
    @echo "gate-local: ok — full local pass"

# Runner-safe CI subset (GitHub Actions): no ah/sad/testaruda/pretender/spk
# (local suite binaries), no sibling-repo guards, no credential-dependent
# checks. cargo test is the declared contract-test command (design §Language).
ci:
    @just census-check
    @just test
    @echo "ci: ok — runner-safe subset passed"

# --- gate members (each exactly one check; lefthook stages call these too) ---

test:
    cargo test

# dl0.30: the adopter-facing binary is an explicit RELEASE install, versioned
# and checkable (`campanas --version`) — never target/debug, which any cargo
# build or test run mutates. Adopters pin the installed path; upgrading is a
# deliberate re-run of this recipe.
campanas-install:
    cargo build --release -p campanas-checker
    mkdir -p ~/.local/bin
    install -m 755 target/release/campanas ~/.local/bin/campanas
    ~/.local/bin/campanas --version

lint:
    ah lint

ah-check:
    ah check

sad-check:
    sad check

testaruda-doctor:
    testaruda doctor

pretender-gate:
    pretender check --staged --mode gate

spk-lint:
    spk lint openspec/specs || test $? -eq 2

secrets-staged:
    gitleaks protect --staged --redact

secrets-history:
    gitleaks detect --no-banner --redact

bd-export-fresh:
    #!/usr/bin/env bash
    bd export -o .beads/issues.jsonl >/dev/null
    if ! git diff --exit-code -- .beads/issues.jsonl; then
        echo 'REFUSED: bd export drifted — commit the fresh .beads/issues.jsonl first' >&2
        exit 1
    fi
    echo "ok: beads export fresh and committed"
