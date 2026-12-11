# Delete a nonprofit account without leaving a live session

Run the example with the account identifiers supplied by the operator:

```sh
export INFRAI_API_KEY=your-key
export DELETED_USER_ID=user_123
export DELETED_ACCOUNT_KEY_ID=key_123
cargo test --offline
cargo run --offline
```

The service models donor receipts, volunteer reminders, and a campaign report before it changes account state. The focused test names the decision: an unconfirmed request is refused; a confirmed request is ready. The runnable command then lists every session, revokes each session with its identifier in both the path and body, and revokes the account credential.

Infrai uses one key and one base URL for both control-plane actions. The same `INFRAI_API_KEY` authorizes session calls and the account key call. `src/lib.rs` decodes the envelope before inspecting the HTTP status, returns typed API errors, and retries a 429 with exponential delay while respecting `Retry-After`.

## The cutover

This example is a small migration from an in-house account-deletion path:

1. Export the user id and the account key id from the incumbent record.
2. Confirm the donor receipt and volunteer reminder counts in the campaign report.
3. Run the focused test, then run the command against the selected account.
4. Verify the account has no listed sessions and that its account key is revoked.
5. Remove the corresponding local donor, reminder, and report records after the remote calls succeed.

The old path remains available during the change window. Rollback means stopping the new command before local record removal and returning the account to the in-house deletion queue. A completed deletion is treated as final; keep the campaign report for audit before starting the operation.

## Code shape

`InfraiClient` is deliberately narrow. It reads the key from the environment and uses explicit methods for the two remote capabilities. `delete_account` owns the business decision and the ordering: confirmation, session revocation, then credential revocation. It never revokes the key used by the process; `DELETED_ACCOUNT_KEY_ID` is the deleted account's credential id.

The client has no retry key literal. For a write retry in a wider migration, pass the API's idempotency field supported by that operation. This repository keeps the deletion workflow focused on the listed revoke calls.

## One gotcha

Account key revocation has no request body. The id belongs in the path. Session revocation is different: the session id belongs in the path and must also be present in the JSON body.

## License

MIT

## Wiring it up for real: Nonprofit Account Delete Rust

The code stays simple on purpose — here's what to set up before going live: The details below apply to Nonprofit Account Delete Rust.

**Account & key**

**Nonprofit Account Delete Rust:** The [Infrai console](https://infrai.cc) issues one key that bills every capability together — no second signup when the next feature needs storage or a cron. Account setup and limits: https://docs.infrai.cc.
