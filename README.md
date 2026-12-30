# microservices_crate

A small Rust gRPC authentication service (sign up / sign in / sign out), plus a CLI client and a health-check probe. It's a learning project for tonic and for splitting one crate into several binaries.

P.S. I didnt do the ci/cd becuase I was lazy. I've done plenty of them before (self-deployed, google-cloud, gitlab-ci, docker, nix..) so its not a big deal, I think. 

## What's in it

One Cargo package, three binaries and one tiny library:

| Target | Path | Role |
|---|---|---|
| `server` | `src/auth-service/` | The gRPC `AuthService`, listening on `0.0.0.0:50051`. `auth.rs` holds the handlers and `models.rs` holds `User` and `Session`. |
| `client` | `src/client/main.rs` | A `clap` CLI with `sign-up`, `sign-in` and `sign-out` subcommands. |
| `health-check` | `src/health-check/main.rs` | Loops forever: sign up a throwaway user, sign in, sign out, print the result, sleep 3s. It reports failures and keeps going. |
| `hash_utils` (lib) | `src/hash_utils.rs` | `hash_password` and `verify_password`, a thin wrapper over PBKDF2 with a random salt per hash. |

The API is defined in `proto/authentication/v1/authentication.proto`. `build.rs` compiles it with `tonic-build`, and each binary includes the generated code in its own `pb` module. This needs `protoc` installed.

## Behaviour

- **SignUp(username, password)** rejects a duplicate username with `INVALID_ARGUMENT`. Otherwise it stores a user with a UUID id and a PBKDF2 hash.
- **SignIn(username, password)** returns `user_id` and `session_token` (a random UUIDv4). Unknown user and wrong password return the same `UNAUTHENTICATED` error, so the response doesn't reveal which usernames exist. The server stores only a hash of the token.
- **SignOut(session_token)** finds the session whose hash matches the token and deletes it. If none matches, it returns `UNAUTHENTICATED`.

## Running it

Locally (needs Rust and `protoc`):

```sh
cargo run --bin server
# in another shell
cargo run --bin client -- sign-up -u alice -p hunter2
cargo run --bin client -- sign-in -u alice -p hunter2
cargo run --bin client -- sign-out -s <session_token>
cargo run --bin health-check
```

The client and health-check read the server host from `AUTH_SERVICE_IP` and default to `127.0.0.1`.

With Docker:

```sh
docker compose up
```

This starts `server`. It reports healthy once port 50051 accepts connections. `health-check` starts after that and probes it in a loop. Both containers build from the mounted source with `cargo run`, and `develop.watch` restarts them on changes. The first build is slow because it compiles every dependency.

## Layout

```
proto/authentication/v1/authentication.proto   API definition
build.rs                                       compiles the proto
src/auth-service/{main,auth,models}.rs         server
src/client/main.rs                             CLI
src/health-check/main.rs                       probe loop
src/hash_utils.rs                              password hashing
docker-compose.yaml                            server + health-check
```
