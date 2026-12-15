#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"

fail=0
for path in \
  crates/mycel-sdk/src/semantic.rs \
  crates/mycel-sdk/tests/hybrid_search.rs \
  crates/mycel-sdk/tests/semantic_search.rs \
  crates/mycel-sdk/tests/semantic_trigger_compatibility.rs \
  crates/mycel-sdk/tests/semantic_provider_budget.rs \
  crates/mycel-sdk/tests/fixtures/semantic-trigger-v020-node-created.hex; do
  if [[ -e "$path" ]]; then
    echo "phase 12 removal check failed: obsolete SDK file remains: $path" >&2
    fail=1
  fi
done

forbidden='(admin_intelligence_access_(profile|credential|grant|policy|usage)_service_client|admin_(lexical_maintenance|semantic|semantic_maintenance|semantic_migration)_service_client|(search|semantic)_service_client|SemanticSearchRequest|DomainSemanticMode)'
hits="$(rg -n "$forbidden" crates/mycel/gen/rust crates/mycel-sdk/src --glob '*.rs' || true)"
if [[ -n "$hits" ]]; then
  echo "phase 12 removal check failed: removed SDK symbols remain" >&2
  printf '%s\n' "$hits" | sed 's/^/  /' >&2
  fail=1
fi

if [[ "$fail" -ne 0 ]]; then
  exit 1
fi

echo "phase 12 removed-surface checks passed"
