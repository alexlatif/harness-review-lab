# How do you prove an AI patch works?

Two tiny code reviews. In both, the existing tests pass. Your job is to find **one input that proves the patch wrong** and keep it as a regression test.

Pick your answers below or [download the lab](https://github.com/alexlatif/harness-review-lab/archive/refs/heads/main.zip) and open `try.html` for the interactive version. No account, external libraries or repository connection needed to play.

## 1 · Would you invite a sixth person?

A successful invitation consumes one seat immediately. A team pays for five. An agent proposes this check.

```rust
occupied <= capacity
```

| Occupied seats | Test expects | Patch returns |
| --- | --- | --- |
| 4 | Allow | Allow |
| 6 | Deny | Deny |

**Which input would you add before merging — 3, 5 or 7 occupied seats?**

<details>
<summary>Reveal the counterexample</summary>

**5**. Every seat is already occupied. The proposed rule allows one more, so the team ends up with six. Require `occupied < capacity` and keep the tests at four, five and six.

The real review question is what must hold *after* the operation. Testing this predicate alone cannot establish that two simultaneous invitations reserve capacity safely.

</details>

## 2 · Two tasks, three deliveries

A worker sends a stable task ID when a task finishes. Delivery can repeat. The dashboard should count distinct completed tasks in one batch.

```rust
events.len()
```

An empty batch reports zero. The batch `[10, 11]` reports two. Both checks pass.

**Which batch would you try — `[10]`, `[10, 11, 12]` or `[10, 11, 10]`?**

<details>
<summary>Reveal the counterexample</summary>

**[10, 11, 10]**. The first task was delivered twice. The count is two, even though there were three deliveries. Count distinct task IDs. In this example a set is enough. A service spanning batches or restarts would need durable deduplication scoped to the right project.

</details>

## Replay the failing and corrected versions

With Rust installed, run these commands from the extracted directory. The first run should fail **exactly two** checks. The second runs the same checks against the corrections.

```sh
rustc --edition 2021 --test --cfg proposed edge.rs -o proposed-tests
./proposed-tests
rustc --edition 2021 --test edge.rs -o corrected-tests
./corrected-tests
```

[Read the Rust source](edge.rs). For your next review, write the rule in one sentence, save the input that breaks it and compare both runs with the same checks.

## Bring this to your team

[Harness⁰](https://harness.ragnarok.com/) organizes work into Plans and Tasks with check evidence. The hosted beta requires an invite. [Read the Quickstart](https://harness.ragnarok.com/landing/docs/start/quickstart/) if you already have access.

**[Request a guided review](https://github.com/alexlatif/harness-review-lab/issues/new?template=review.yml)** for your team, or [give feedback on a drill](https://github.com/alexlatif/harness-review-lab/issues/new?template=feedback.yml). Both open optional **public** GitHub issues. A request is for discussion here and does not guarantee a beta invitation. Do not post personal details, customer data, private code, repository links or credentials. Close your request to withdraw it.

The offline exercises have no analytics or network calls. GitHub hosts the public repository. We use its aggregate traffic counts and review voluntary requests manually. No mailing list.
