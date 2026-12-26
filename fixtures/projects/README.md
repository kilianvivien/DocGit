# Projects of earlier versions

One project file from each published release. Every later version must open them, keep their commits and carry on. The text is fictional.

`make.rs` wrote them, compiled inside the release itself. For a new release, from the root of the repository:

```bash
git worktree add ../docgit-release v0.1.0-alpha.2
cp fixtures/projects/make.rs ../docgit-release/examples/make.rs
(cd ../docgit-release && cargo run --example make -- "$OLDPWD/fixtures/projects/alpha-2.docgit")
```

Then add its references to `expected.json`, read from the `ref` table with SQLite and not with DocGit. Never write a published file again.
