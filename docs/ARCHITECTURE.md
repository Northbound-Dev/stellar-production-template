# Architecture overview

| Component | Responsibility |
| --- | --- |
| `contracts/` | Rust Soroban contract with a constructor, an admin read, and a greeting function. |
| `frontend/` | React landing page served and built by Vite. |
| `scripts/` | Repeatable local checks and Stellar CLI deployment. |
| `.github/workflows/ci.yml` | Contract tests, release Wasm build, and a frontend build from locked dependencies. |

## Contract lifecycle

The deployment script resolves the selected Stellar CLI identity to a public
address and passes it to the constructor. The constructor stores it in contract
instance storage. Developers can query the deployed contract using `admin` and
`hello` with the Stellar CLI. See the [deployment guide](DEPLOYMENT.md) for a
testnet walkthrough.

Unit tests exercise the contract through its generated Soroban client. CI
builds the same Wasm target as the deployment script. The React page can be
developed and built independently of the network.
