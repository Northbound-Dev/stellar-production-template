# Stellar Production Template

[![CI](https://github.com/Northbound-Dev/stellar-production-template/actions/workflows/ci.yml/badge.svg)](https://github.com/Northbound-Dev/stellar-production-template/actions/workflows/ci.yml)

A starter for Stellar Soroban apps with a deployable Rust contract, a React
landing page, and CI for both. The contract demonstrates constructor-time
administrator setup and two read-only calls that you can verify on Testnet.

## Quick start

Install [Rust](https://www.rust-lang.org/tools/install),
[Node.js 24](https://nodejs.org/), and
[Stellar CLI 25.2 or later](https://developers.stellar.org/docs/tools/cli), then
run these commands from the repository root:

```sh
rustup target add wasm32v1-none
npm ci --prefix frontend
./scripts/test.sh
npm start --prefix frontend
```

The validation script runs the contract tests, produces a release Wasm, and
builds the frontend into `frontend/dist/`.

## Deploy to Testnet

Follow the [deployment walkthrough](docs/DEPLOYMENT.md) to fund a named testnet
identity, deploy the Wasm, and verify the administrator and greeting.

## Contributing

Browse [open issues](https://github.com/Northbound-Dev/stellar-production-template/issues)
and the [roadmap](docs/ROADMAP.md). See the
[contributing guide](docs/CONTRIBUTING.md), [maintainer guide](docs/MAINTAINER_GUIDE.md),
[architecture overview](docs/ARCHITECTURE.md), and [security policy](docs/SECURITY.md).

The project is available under the [MIT license](LICENSE).
