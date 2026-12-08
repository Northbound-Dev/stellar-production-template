# Deploy and verify on Stellar Testnet

Install [Stellar CLI 25.2 or later](https://developers.stellar.org/docs/tools/cli), Rust,
and the Wasm target used by Soroban:

```sh
rustup target add wasm32v1-none
```

From the repository root, create a dedicated testnet identity and fund it with
test XLM. Reuse the identity on subsequent runs by skipping the first command.

```sh
stellar keys generate template-deployer --network testnet --fund
CONTRACT_ID=$(./scripts/deploy.sh testnet template-deployer)
printf '%s\n' "$CONTRACT_ID"
```

The script builds the locked Rust dependencies into a release Wasm and deploys
it with the named CLI identity. The contract constructor stores that identity's
public address in instance storage as part of deployment. The deployment command
prints the new contract ID.

## Verify the deployed contract

The first command should print the public address of the deployment identity.
The second should return `"Hello, Stellar!"`.

```sh
stellar contract invoke --id "$CONTRACT_ID" --network testnet \
  --source-account template-deployer -- admin

stellar contract invoke --id "$CONTRACT_ID" --network testnet \
  --source-account template-deployer -- hello --to Stellar
```

For other named networks, configure the network and a dedicated funded identity
in the Stellar CLI before changing the script's arguments. Each invocation
creates a new contract ID. Verify the ID and network before updating an app to
use the new deployment.

For RPC and network setup, see the [Stellar CLI deployment guide](https://developers.stellar.org/docs/build/smart-contracts/getting-started/deploy-to-testnet).
