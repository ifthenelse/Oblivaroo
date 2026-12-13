# Contributing to Oblivaroo

`main` is protected: every change goes through a pull request with a green `ci-ok` check. History is linear (squash merge).

## Workflow

1. Branch from `main`: `git switch -c feat/short-topic`
2. Commit using [Conventional Commits](https://www.conventionalcommits.org/) (`feat:`, `fix:`, `docs:`, `chore:`...).
3. Push and open a PR against `main`. Keep PRs small (aim for < 400 changed lines).
4. CI runs once per PR; a new push cancels the previous run of the same PR (see `concurrency` in `.github/workflows/ci.yml`).
5. Squash-merge. The head branch is deleted automatically.

Never commit personal data, real credentials or broker responses containing personal data. Test fixtures must be synthetic.

## Stacked PRs

Use a stack when a change is too big for one PR but its parts depend on each other. Each PR contains only its own slice and targets the **previous PR's branch**, not `main`.

```
main <- feat/a (PR #1, base main)
          <- feat/b (PR #2, base feat/a)
               <- feat/c (PR #3, base feat/b)
```

### Create a stack

```bash
git switch -c feat/a main        # work, commit
git push -u origin feat/a
gh pr create --base main --head feat/a

git switch -c feat/b feat/a      # work, commit
git push -u origin feat/b
gh pr create --base feat/a --head feat/b
```

CI runs on every PR in the stack, whatever its base. Review and merge from the bottom up.

### Update a lower PR (review feedback)

```bash
git switch feat/a && git commit -a --fixup=<sha>   # or a normal commit
git rebase -i --autosquash main
git push --force-with-lease

# restack the PRs above it, one by one
git switch feat/b && git rebase --onto feat/a <old-feat-a-tip> feat/b && git push --force-with-lease
```

Note the old tip of the lower branch *before* rebasing it (`git rev-parse feat/a`): `--onto` needs it.

### Merge a stack (squash merge)

1. Merge the bottom PR (`feat/a`) with squash. GitHub deletes `feat/a` and retargets PR #2 to `main`.
2. Rebase the next branch onto the new `main`, dropping the already-squashed commits:
   ```bash
   git fetch origin
   git rebase --onto origin/main <old-feat-a-tip> feat/b
   git push --force-with-lease
   ```
3. Wait for CI on PR #2, merge it, repeat.

Do not merge a PR whose base is not `main` into `main` by retargeting manually before its parent has merged: that skips the parent's review.

### CI concurrency and builds

- PR runs are grouped per PR number, so pushing a stack of N branches runs N independent pipelines, each cancelling only its own stale run.
- `main` runs are never cancelled, so every merged commit is fully built.
- Push the whole stack only after the bottom branch is stable, to avoid restacking storms that waste runner minutes.
- Heavy jobs (release builds, ARM64 cross builds) run on `main` and tags only, not on every PR.

## Local checks

```bash
cargo fmt --all --check && cargo clippy --all-targets -- -D warnings && cargo test
```

## Security

Report vulnerabilities privately, see [SECURITY.md](SECURITY.md).
