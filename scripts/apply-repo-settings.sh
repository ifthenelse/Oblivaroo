#!/usr/bin/env bash
# Idempotent: applies repository governance settings. Needs `gh` logged in as the repo owner
# with scopes: repo, project (gh auth refresh -s project). Run from anywhere.
set -euo pipefail
OWNER=ifthenelse; REPO=Oblivaroo; R=repos/$OWNER/$REPO

gh api -X PATCH $R \
  -f description="Self-hosted, local-first engine for GDPR/CCPA personal data removal: an open source Incogni alternative in Rust" \
  -f homepage="https://$OWNER.github.io/$REPO/" \
  -F has_issues=true -F has_wiki=false -F has_projects=true \
  -F allow_squash_merge=true -F allow_merge_commit=false -F allow_rebase_merge=false \
  -F delete_branch_on_merge=true -F allow_auto_merge=true -F allow_update_branch=true \
  -f squash_merge_commit_title=PR_TITLE -f squash_merge_commit_message=PR_BODY >/dev/null

gh api -X PUT $R/topics $(for t in privacy gdpr ccpa data-broker data-removal self-hosted rust mcp incogni-alternative raspberry-pi; do printf -- "-f names[]=%s " $t; done) >/dev/null

gh api -X PATCH $R --input - >/dev/null <<'JSON'
{"security_and_analysis":{"secret_scanning":{"status":"enabled"},"secret_scanning_push_protection":{"status":"enabled"}}}
JSON
gh api -X PUT $R/vulnerability-alerts
gh api -X PUT $R/automated-security-fixes
gh api -X PUT $R/private-vulnerability-reporting

# Pages from /docs on main (ignore "already exists")
gh api -X POST $R/pages -f 'source[branch]=main' -f 'source[path]=/docs' >/dev/null 2>&1 || true

# Branch protection on main. 0 approvals on purpose while there is a single maintainer
# (an author cannot approve their own PR); raise to 1 when a second maintainer joins.
gh api -X PUT $R/branches/main/protection --input - >/dev/null <<'JSON'
{
  "required_status_checks": {"strict": true, "contexts": ["ci-ok"]},
  "enforce_admins": false,
  "required_pull_request_reviews": {"required_approving_review_count": 0, "dismiss_stale_reviews": true, "require_code_owner_reviews": false},
  "restrictions": null,
  "required_linear_history": true,
  "allow_force_pushes": false,
  "allow_deletions": false,
  "required_conversation_resolution": true
}
JSON

# Milestones from the roadmap
for m in "v0.1 Catalog, CLI, vault" "v0.2 Email requests, scheduler" "v0.3 Web GUI, auth, MFA, passkeys" "v0.4 TUI, SSH, tunnels, PEC" "v0.5 Plugin SDK, WASM, registry" "v0.6 MCP, LLM, browser worker" "v0.7 Exposure search, verification" "v0.8 Backup, DR, hardening" "v0.9 ARM64 benchmarks, audit, signing" "v1.0 Stable release"; do
  gh api -X POST $R/milestones -f title="$m" >/dev/null 2>&1 || true
done

# Project (v2), linked to the repo
if ! gh project list --owner "$OWNER" --format json -q '.projects[].title' | grep -qx Oblivaroo; then
  gh project create --owner "$OWNER" --title Oblivaroo
fi
N=$(gh project list --owner "$OWNER" --format json -q '.projects[]|select(.title=="Oblivaroo").number')
gh project link "$N" --owner "$OWNER" --repo "$OWNER/$REPO" || true
echo "done: project #$N"
