# Building KASM Applications

As of November 2026, the official ink! documentation has announced that ink! is no longer actively maintained since January 2026.

This article adopts the following technical approach:

|Item|Approach Adopted in This Article|
|---|---|
|Contract engine|`pallet-contracts`|
|Contract language|ink! 5.x compatible track|
|Compilation target|wasm32-unknown-unknown|
|Contract format|Wasm + ink! metadata|
|Build tool|`cargo-contract`|
|Deployment method|Upload Code + Instantiate|
|Invocation|Contracts RPC / `pallet-contracts` extrinsic|

# KASM Quick Start

The goal of this chapter is to complete the simplest possible Flipper contract:

- Install Rust and the ink! development tools.

- Create an ink! smart contract project.

- Build the contract and run local tests.

- Deploy the contract to a blockchain that supports `pallet-contracts`.

- Invoke the contract via RPC or the command line.

## 1.1 Installing Rust and the ink! CLI

```Bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"

# Install components required for building
rustup component add rust-src
rustup target add wasm32-unknown-unknown

# Install binaryen (provides wasm-opt, which cargo-contract uses to optimize Wasm)
# macOS
brew install binaryen

# Ubuntu / Debian
sudo apt install binaryen

# Install cargo-contract
cargo install cargo-contract --locked --version "^5.0"

# Verify
cargo contract --version
```

## ~~1.2 Starting a Local KVM Node~~ (Removed; this is general knowledge and is not covered here)

## 1.2 Building and Deploying an ink! Contract

### 1.2.1 Creating a Project

```Bash
cargo contract new flipper
cd flipper
```

### 1.2.2 Writing the Flipper Contract

Flipper is the official introductory example for ink!. It contains only a single boolean state and provides message interfaces for reading and modifying that state.

Modify `lib.rs` as follows:

```Rust

#![cfg_attr(not(feature = "std"), no_std, no_main)]

#[ink::contract]
mod flipper {
    /// Contract storage structure
    #[ink(storage)]
    pub struct Flipper {
        value: bool,
    }

    impl Flipper {
        /// Constructor: initialize the contract state
        #[ink(constructor)]
        pub fn new(init_value: bool) -> Self {
            Self {
                value: init_value,
            }
        }

        /// Read the current state
        #[ink(message)]
        pub fn get(&self) -> bool {
            self.value
        }

        /// Flip the current state
        #[ink(message)]
        pub fn flip(&mut self) {
            self.value = !self.value;
        }

        /// Set the state
        #[ink(message)]
        pub fn set(&mut self, new_value: bool) {
            self.value = new_value;
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[ink::test]
        fn default_works() {
            let contract = Flipper::new(false);
            assert_eq!(contract.get(), false);
        }

        #[ink::test]
        fn it_can_flip() {
            let mut contract = Flipper::new(false);

            contract.flip();

            assert_eq!(contract.get(), true);
        }

        #[ink::test]
        fn it_can_set() {
            let mut contract = Flipper::new(false);

            contract.set(true);

            assert_eq!(contract.get(), true);
        }
    }
}
```

### 1.2.3 Understanding the Basic Components of a Contract

|Code|Meaning|
|---|---|
|`#[ink::contract]`|Declares an ink! contract module|
|`#[ink(storage)]`|Declares the contract's persistent storage|
|`#[ink(constructor)]`|Declares a contract constructor|
|`#[ink(message)]`|Declares an externally callable message|
|`&self`|Read-only access to data|
|`&mut self`|Can modify the contract state|
|`#[ink::test] `|Contract unit test|

For the Flipper contract:

- `get()` does not modify the contract state and can be simulated via an off-chain query

- `flip()` and `set()` modify the contract state and normally require submitting an on-chain transaction and consuming gas

### 1.2.4 Unit Testing

```Bash
cargo test
```

Three tests are expected to run:

```Bash
running 3 tests

test flipper::tests::default_works ... ok
test flipper::tests::it_can_flip ... ok
test flipper::tests::it_can_set ... ok

test result: ok. 3 passed
```

These are off-chain unit tests and do not require starting a blockchain node.

### 1.2.5 Building the Contract

Run:

```Bash
cargo contract build --release
```

After a successful build, the artifacts are usually generated under `target/ink/`:

|File|Purpose|
|---|---|
|flipper.wasm|The Wasm contract bytecode that is actually executed|
|flipper.json|Contract metadata, including information about messages, arguments, events, and types|
|flipper.contract|A packaged file containing the contract code and metadata|

Metadata is equivalent to the contract's ABI. Frontends, wallets, and off-chain programs can use it to construct call arguments and decode contract return values.

### 1.2.6 Deploying the Contract

Deploying a KASM contract consists of two steps:

- Upload Code: upload the Wasm code to the chain.

- Instantiate: create a contract instance using the already-uploaded code.

#### 1.2.6.1 Deploying with cargo-contract

```Bash
# Dry-run first: displays the estimated gas and storage deposit
cargo contract instantiate \
  --constructor new \
  --args true \
  --suri //Alice \
  --url ws://127.0.0.1:9944 \
  target/ink/flipper.contract

# Deploy for real once everything is confirmed
cargo contract instantiate \
  --constructor new --args true \
  --suri //Alice\
  --url ws://127.0.0.1:9944 \
  -x target/ink/flipper.contract
```

The `Contract` value in the output is the contract address (in SS58 format); be sure to write it down.

Key points:

- `//Alice` is a development account and is **for local or testnet use only**.

- Instantiation locks a **storage deposit** in the contract account, which is refunded when the contract is removed.

#### 1.2.6.2 Deploying with Python

Install py-substrate-interface

```Bash
pip install substrate-interface
```

Write the contract deployment code

```Python
from substrateinterface import SubstrateInterface, Keypair
from substrateinterface.contracts import ContractCode

portaldot = SubstrateInterface(url="ws://127.0.0.1:9944")
keypair = Keypair.create_from_uri("//Alice")   # Development environment only

code = ContractCode.create_from_contract_files(
    metadata_file="target/ink/flipper.json",
    wasm_file="target/ink/flipper.wasm",
    substrate=portaldot,
)

contract = code.deploy(
    keypair=keypair,
    constructor="new",
    args={"init_value": True},
    value=0,
    gas_limit={"ref_time": 25_990_000_000, "proof_size": 119_903},  # Example value; use the dry-run result in practice
    upload_code=True,
)
print("Contract address:", contract.contract_address)
```

Note the following:

- Gas is currently a two-dimensional **Weight** (`ref_time` + `proof_size`), not a single number.

- The gas values in the examples are illustrative only; always estimate with a dry-run.

## 1.3 Calling Your Contract

Once deployed, the three functions of the Flipper contract can be called:

- `get()`: read the current state.

- `flip()`: flip the state.

- `set(bool)`: set the state.

### 1.3.1 Calling the Contract with cargo-contract

#### 1.3.1.1 Read-only Call: Off-chain Query

```Bash
CONTRACT=<contract address obtained in the previous step> 

cargo contract call \
  --contract $CONTRACT \ 
  --message get \
  --suri //Alice \
  --url ws://127.0.0.1:9944 \
  --dry-run
```

This uses the contract's simulated execution mechanism.

The node executes the contract code and returns the result, but does not write any state changes to the blockchain.

#### 1.3.1.2 Transaction Call: Submitting an On-chain Transaction

```Bash
CONTRACT=<contract address obtained in the previous step> 

cargo contract call \
  --contract $CONTRACT \
  --message flip \
  --suri //Alic \
  --url ws://127.0.0.1:9944 \
  -x target/ink/flipper.contract
```

At this point, the following steps are required:

1. Construct the transaction using the Alice account

2. Sign the transaction

3. Submit the transaction to the node

4. The transaction enters the transaction pool

5. Wait for block production and execution

6. The runtime executes the transaction

7. The contract state changes

Call `get()` again to see the modified state.

### 1.3.2 Calling the Contract with Python

```Python
from substrateinterface import SubstrateInterface, Keypair
from substrateinterface.contracts import ContractInstance

portaldot= SubstrateInterface(url="ws://127.0.0.1:9944")
keypair = Keypair.create_from_uri("//Alice")   # Development environment only

contract = ContractInstance.create_from_address(
    contract_address="<contract SS58 address>",
    metadata_file="target/ink/flipper.json",
    substrate=portaldot,
)

# Read-only call: uses the dry-run of ContractsApi_call and produces no transaction
result = contract.read(keypair, "get")
print("Current value:", result.contract_result_data)

# Write call: dry-run first to estimate gas, then send the transaction
gas_predict = contract.read(keypair, "flip")
receipt = contract.exec(
    keypair,
    "flip",
    args={},
    gas_limit=gas_predict.gas_required,
)
print("Success:", receipt.is_success)
print("Transaction hash:", receipt.extrinsic_hash)

# Read once more to confirm
print("After flipping:", contract.read(keypair, "get").contract_result_data)
```

## 1.4 Contract Management and Operations in the Portaldot Node Console

Contracts can also be managed through the Contracts feature of the Portaldot Node Console. The typical workflow is:

1. Connect to the target chain's WebSocket RPC.

2. Navigate to Developer → Contracts.

3. Upload the `flipper.contract` file.

4. Select the deploying account.

5. Select the `new()` constructor.

6. Set the gas limit and storage deposit parameters.

7. Submit the deployment transaction.

8. After successful deployment, open the contract details page.

9. Select `get`, `flip`, or `set` to interact with the contract.

This is a convenient way to manage contracts for users who prefer not to use the command line.

# ~~Local Development Network~~ (Removed; this is general knowledge and is not covered here)

# ink! Contracts

## 3.1 Contract Structure

ink! is a smart contract development framework based on Rust. Through the macros provided by ink!, ordinary Rust code can be transformed into a Wasm smart contract that conforms to the KASM execution specification. A typical ink! contract contains the following parts:

1. Contract Module: the contract module.

2. Storage: the contract's persistent storage.

3. Constructor: the contract constructor.

4. Messages: external message interfaces.

5. Events: contract events.

6. Errors: contract error definitions.

7. Tests: contract unit tests.

```Rust
#![cfg_attr(not(feature = "std"), no_std, no_main)]

#[ink::contract]
mod my_contract {

    use ink::prelude::vec::Vec;

    // 1. Storage
    #[ink(storage)]
    pub struct MyContract {
        value: u32,
    }

    impl MyContract {

        // 2. Constructor
        #[ink(constructor)]
        pub fn new(initial_value: u32) -> Self {
            Self {
                value: initial_value,
            }
        }

        // 3. Message
        #[ink(message)]
        pub fn get_value(&self) -> u32 {
            self.value
        }

        // 4. Mutable Message
        #[ink(message)]
        pub fn set_value(&mut self, value: u32) {
            self.value = value;
        }
    }

    // 5. Tests
    #[cfg(test)]
    mod tests {
        use super::*;

        #[ink::test]
        fn test_value() {
            let mut contract = MyContract::new(100);

            assert_eq!(contract.get_value(), 100);

            contract.set_value(200);

            assert_eq!(contract.get_value(), 200);
        }
    }
}
```

- `no_std`: contracts run in a Wasm sandbox and cannot use the standard library. Use collection types from `ink::prelude` (`Vec`, `String`, `BTreeMap`, etc.).

- `#[ink::contract]` is the core macro, responsible for generating the interfaces, message dispatch logic, and storage access mechanisms required by the contract.

- Common built-in types in a contract — `AccountId` (32 bytes), `Balance` (`u128` by default), `Hash`, `BlockNumber`, and `Timestamp` — are automatically brought into scope by `#[ink::contract]`.

## 3.2 Data Storage

Each contract instance has its own independent persistent storage. For example:

```Rust
#[ink(storage)]
pub struct MyContract {
    owner: AccountId,
    counter: u32,
    enabled: bool,
}
```

Three storage fields are defined here: `owner`, `counter`, and `enabled`. When the contract is deployed, the initial values of these fields are written to the contract storage.

The basic storage types are as follows:

|Type|Characteristics|Typical Use Case|
|---|---|---|
|Primitive types, `String`, `Vec<T>`|**Packed storage**: reading any field loads and decodes the entire structure together|Small, fixed configuration data|
|`Mapping<K, V>`|Each key-value pair is stored independently and read/written on demand; **not iterable**|Balances, approvals, user data|
|`Lazy<T>`|Splits a single large field into a separate storage slot, loaded on demand|Large or infrequently accessed fields|
|`StorageVec<T>`|A vector whose elements are stored independently; supports indexed access, `push`, and `pop`|Lists that need to grow without being loaded as a whole|

### 3.2.1 Mapping: Map Storage

For contracts that need to store large amounts of account data, `Mapping` can be used.

For example, to implement simple account balance management:

```Rust
use ink::storage::Mapping;

#[ink(storage)]
pub struct TokenContract {
    balances: Mapping<AccountId, u128>,
}

impl TokenContract {

    #[ink(constructor)]
    pub fn new() -> Self {
        Self {
            balances: Mapping::default(),
        }
    }

    #[ink(message)]
    pub fn balance_of(&self, account: AccountId) -> u128 {
        self.balances.get(account).unwrap_or(0)
    }

    #[ink(message)]
    pub fn set_balance(
        &mut self,
        account: AccountId,
        amount: u128,
    ) {
        self.balances.insert(account, &amount);
    }
}
```

Here, `Mapping<AccountId, u128>` represents:

- Key: the account address.

- Value: the account balance.

Note that a `Mapping` cannot be treated as a fully iterable collection. If the application needs to enumerate all accounts, design a separate index structure, such as `StorageVec`.

### 3.2.2 StorageVec: Dynamic Array Storage

If a contract needs to maintain an array accessible by index, `StorageVec` can be used.

For example, to record transaction IDs:

```Rust
use ink::storage::StorageVec;

#[ink(storage)]
pub struct TransactionRegistry {
    transaction_ids: StorageVec<u64>,
}

impl TransactionRegistry {

    #[ink(constructor)]
    pub fn new() -> Self {
        Self {
            transaction_ids: StorageVec::new(),
        }
    }

    #[ink(message)]
    pub fn add_transaction(&mut self, id: u64) {
        self.transaction_ids.push(&id);
    }

    #[ink(message)]
    pub fn get_transaction(&self, index: u32) -> Option<u64> {
        self.transaction_ids.get(index)
    }

    #[ink(message)]
    pub fn count(&self) -> u32 {
        self.transaction_ids.len()
    }
}
```

Note that iterating over a `StorageVec` and reading large volumes of data incur additional gas costs. For large data sets, prefer pagination or indexed queries.

### 3.2.3 Lazy: Lazy-loaded Storage

ink! also provides `Lazy` for controlling how contract storage fields are loaded. For example:

```Rust
use ink::storage::Lazy;

#[ink(storage)]
pub struct DataContract {
    counter: u32,
    large_data: Lazy<[u8; 1024]>,
}
```

`Lazy` is suitable in the following situations:

- The contract has large storage fields.

- Not every call needs to read all fields.

- You want to reduce unnecessary storage access.

- You need finer-grained control over storage reads and writes.

### 3.2.4 Notes on Data Storage

- **Storage deposit**: for each additional storage item or byte a contract occupies, the caller must lock a deposit, which is refunded when the data is removed.

- **Storage layout and contract upgrades**: when upgrading a contract with `set_code_hash`, the new version's storage struct must be **backward compatible** — fields may only be appended at the end; existing fields cannot be changed or reordered.

- Custom storage types whose layout needs to be shown in the ink! metadata must add `#[cfg_attr(feature = "std", derive(ink::storage::traits::StorageLayout))]`.

## 3.3 Constructors

A constructor initializes storage when a contract instance is created. It has the following characteristics:

- Executed during contract instantiation.

- Can receive arguments passed by the deployer.

- Can read the current deployer account.

- Can initialize the contract storage.

- A contract can define multiple constructors.

For example:

```Rust
impl Vault {
    /// The simplest constructor
    #[ink(constructor)]
    pub fn new(name: String) -> Self { /* ... */ }

    /// A fallible constructor: returns a Result; instantiation rolls back on Err
    #[ink(constructor)]
    pub fn new_checked(name: String) -> Result<Self> {
        if name.is_empty() {
            return Err(Error::NotOwner); // Example; define a dedicated error in practice
        }
        Ok(Self::new(name))
    }

    /// A constructor that can receive a transfer
    #[ink(constructor, payable)]
    pub fn new_with_funds(name: String) -> Self {
        let mut v = Self::new(name);
        v.total = Self::env().transferred_value();
        v
    }
}
```

There are three constructors here: `new()`, `new_checked()`, and `new_with_funds()`. At deployment time, one of them must be selected.

Also, use `Self::env()` rather than `self.env()` inside a constructor, because `self` does not exist yet.

## 3.4 Message Interfaces

`#[ink(message)]` is used to define contract interfaces that can be called externally.

Common message attributes:

|Attribute|Purpose|
|---|---|
|`#[ink(message)]`|Ordinary message|
|`#[ink(message, payable)]`|Allows receiving transfers; **a call with an attached transfer fails if `payable` is not specified**|
|`#[ink(message, selector = 0xC0DE_CAFE)]`|Manually specifies a 4-byte selector for a stable ABI|
|`#[ink(message, selector = _)]`|A wildcard (fallback) message, triggered when no selector matches|
|`#[ink(message, default)]`|Used as the default message in the UI|

Common environment functions (`self.env()`):

|Function|Meaning|
|---|---|
|`caller()`|The `AccountId` of the direct caller|
|`transferred_value()`|The amount transferred with this call|
|`balance()`|The contract's own balance|
|`account_id()`|The contract's own address|
|`block_number()`|The current block number|
|`block_timestamp()`|The timestamp (in milliseconds)|
|`transfer(to, amount)`|Transfers funds out of the contract|
|`emit_event(e)`|Emits an event|
|`hash_bytes::<Blake2x256>(..)`|Computes a hash|

### 3.4.1 Message Access Control

The following is an example with administrator access control:

```Rust

#![cfg_attr(not(feature = "std"), no_std, no_main)]

#[ink::contract]
mod access_control {

    #[ink(storage)]
    pub struct AccessControl {
        owner: AccountId,
        value: u128,
    }

    #[derive(
        scale::Encode,
        scale::Decode,
        Clone,
        Copy,
        Debug,
        PartialEq,
        Eq
    )]
    #[cfg_attr(
        feature = "std",
        derive(scale_info::TypeInfo, ink::storage::traits::StorageLayout)
    )]
    pub enum Error {
        NotOwner,
    }

    impl AccessControl {

        #[ink(constructor)]
        pub fn new() -> Self {
            Self {
                owner: Self::env().caller(),
                value: 0,
            }
        }

        #[ink(message)]
        pub fn get_value(&self) -> u128 {
            self.value
        }

        #[ink(message)]
        pub fn set_value(
            &mut self,
            value: u128
        ) -> Result<(), Error> {

            let caller = self.env().caller();

            if caller != self.owner {
                return Err(Error::NotOwner);
            }

            self.value = value;

            Ok(())
        }

        #[ink(message)]
        pub fn get_owner(&self) -> AccountId {
            self.owner
        }
    }
}
```

This contract implements the most basic administrator permission:

```Rust
if caller != self.owner {
    return Err(Error::NotOwner);
}
```

Here, `caller()` refers to the caller account in the current contract execution context.

If a regular user calls the contract directly, this is usually that user's account.

If another smart contract calls the current contract, this is the calling contract's account, not the user account that originally submitted the transaction.

### 3.4.2 Result and Error Handling

ink! contracts can use Rust's `Result` to return the outcome of business logic.

For example:

```Rust
#[ink(message)]
pub fn withdraw(
    &mut self,
    amount: u128
) -> Result<(), Error> {

    if amount == 0 {
        return Err(Error::NotOwner);
    }

    Ok(())
}
```

Two types of errors need to be distinguished:

|Error Type|Example|Description|
|---|---|---|
|Business error|NotOwner, InsufficientBalance|Returned explicitly by the contract's business logic|
|Execution error|OutOfGas, Trap|An error occurred in the contract execution environment|

`Result::Err` does not necessarily mean an execution-level rollback of the entire contract call.

For example, if the function above returns a business error before modifying storage, the state naturally remains unchanged. But if the state is modified first and then `Err` is returned, one cannot simply assume those changes will be rolled back.

### 3.4.3 Payable: Allowing a Contract to Receive Native Tokens

If a contract needs to receive POT (here referring to Portaldot's native token), `payable` can be used.

For example:

```Rust
#[ink(message, payable)]
pub fn deposit(&mut self) -> u128 {

    let caller = self.env().caller();
    let amount = self.env().transferred_value();
    
    // Only the business record is shown here
    // Real applications should also handle the corresponding accounting logic
    amount
}
```

Here:

```Rust
self.env().transferred_value()
```

returns the amount of POT transferred into the contract with this call.

A message not declared as `payable` cannot receive a call with an attached transfer in the normal way.

### 3.4.4 Selector: Message Selectors

Every ink! message has a corresponding selector.

Selectors are used to distinguish the different message interfaces in a contract.

For example:

```Rust
#[ink(message, selector = 0x12345678)]
pub fn get_value(&self) -> u128 {
    self.value
}
```

Here `0x12345678` is explicitly specified. A selector is normally 4 bytes and is used for contract message dispatch.

If not specified explicitly, ink! generates a default selector from the message name.

In real development:

- Do not arbitrarily change the selectors of already-published messages.

- Do not allow conflicts between different messages.

- For cross-contract calls, ensure the caller and callee use consistent message selectors.

- If you need to maintain a long-term compatible contract interface, manage selectors explicitly.

### 3.4.5 Event: Contract Events

Contracts can use events to provide business notifications to off-chain applications.

For example:

```Rust
#[ink(event)]
pub struct ValueChanged {
    #[ink(topic)]
    caller: AccountId,
    old_value: u128,
    new_value: u128,
}
```

Emit it from a message:

```Rust
#[ink(message)]
pub fn set_value(&mut self, value: u128) {
    let old_value = self.value;
    self.value = value;
    
    self.env().emit_event(
        ValueChanged {
            caller: self.env().caller(),
            old_value,
            new_value: value,
        }
    );
}
```

Events are mainly used to:

- Notify off-chain applications.

- Record business operations.

- Build indexes for blockchain explorers.

- Trigger order status updates.

- Provide real-time data to frontends.

Events are not the same as persistent contract storage.

Events are primarily on-chain logs and cannot be treated as a `Mapping` that can be read through ordinary contract storage interfaces.

## 3.5 Cross-Contract Calls

Cross-contract calls are supported by the contract execution environment. A typical flow is:

- `Contract A` calls `Contract B`.

- `Contract B` executes the specified message.

- `Contract B` returns the execution result.

- `Contract A` continues according to the returned result.

ink! 5 mainly provides two ways to make cross-contract calls:

1. Contract References (recommended)

2. Builders

### 3.5.1 Contract References (Recommended)

This is the recommended approach to use first.

A Contract Reference is a type-safe interface generated by ink! from the callee contract.

Suppose we already have a `Flipper` contract:

```Rust
#[ink::contract]
pub mod flipper {

    #[ink(storage)]
    pub struct Flipper {
        value: bool,
    }

    impl Flipper {

        #[ink(constructor)]
        pub fn new(value: bool) -> Self {
            Self { value }
        }

        #[ink(message)]
        pub fn flip(&mut self) {
            self.value = !self.value;
        }

        #[ink(message)]
        pub fn get(&self) -> bool {
            self.value
        }
    }
}
```

In that contract's project, export the generated contract reference:

```Rust
pub use self::flipper::FlipperRef;
```

Next, create another contract, `Controller`.

**Step 1: Configure dependencies**

Add the following to the Controller's `Cargo.toml`:

```Rust
[dependencies]
ink = { version = "5.1.1", default-features = false }
// The version here is only an example; ensure all dependency versions match in real projects.

flipper = {
    path = "../flipper",
    default-features = false,
    features = ["ink-as-dependency"]
}

[features]
default = ["std"]

std = [
    "ink/std",
    "flipper/std",
]
```

**Step 2: Write the Controller contract**

```Rust

#![cfg_attr(not(feature = "std"), no_std, no_main)]

#[ink::contract]
mod controller {
    use flipper::FlipperRef;
    
    #[ink(storage)]
    pub struct Controller {
        flipper: FlipperRef,
    }

    impl Controller {
        #[ink(constructor)]
        pub fn new(code_hash: Hash) -> Self {

            // Create an instance from the already-uploaded Flipper code
            let flipper = FlipperRef::new(false)
                .code_hash(code_hash)
                .endowment(0)
                .salt_bytes([0x01, 0x02, 0x03])
                .instantiate();

            Self {
                flipper,
            }
        }

        #[ink(message)]
        pub fn flip_and_get(&mut self) -> bool {
            // Call flip() on the other contract
            self.flipper.flip();
            // Call get() on the other contract
            self.flipper.get()
        }

        #[ink(message)]
        pub fn get_value(&self) -> bool {
            self.flipper.get()
        }
    }
}
```

This example shows that:

- `Controller` creates a `Flipper` instance when it is deployed.

- `Flipper` is stored as a contract reference inside `Controller`.

- `Controller` can call `Flipper` via `self.flipper.flip()`.

- `Controller` can obtain `Flipper`'s return value via `self.flipper.get()`.

Note that this calls another contract on-chain, rather than copying the `Flipper` code into `Controller`.



**Deployment must follow the dependency order:**

1. Build and deploy `Flipper`.

```Bash
cargo contract build --release
cargo contract upload --suri //Alice
```

2. Record the returned code hash.

3. Build and deploy `Controller`.

```Plain Text
cargo contract build --release
cargo contract instantiate \
  --constructor new \
  --args <FLIPPER_CODE_HASH> \
  --suri //Alice
```

4. Call `Controller`.

```Plain Text
cargo contract call \
  --contract <CONTROLLER_ADDRESS> \
  --message flip_and_get \
  --suri //Alice
```

In the end, `Controller` can control the state of `Flipper`.

### 3.5.2 Builders

The advantage of Contract References is type safety, but they require the caller to include the callee contract as a dependency.

If the target contract is already deployed on-chain and the caller does not want to include its full ink! project, `CallBuilder` can be used.

For example:

```Rust
use ink::env::{
    call::{
        build_call,
        ExecutionInput,
        Selector,
    },
    DefaultEnvironment,
};

#[ink(message)]
pub fn call_external(
    &self,
    target: AccountId,
) -> bool {

    build_call::<DefaultEnvironment>()
        .call(target)
        .call_v1()
        .gas_limit(0)
        .transferred_value(0)
        .exec_input(
            ExecutionInput::new(
                Selector::new(ink::selector_bytes!("get"))
            )
        )
        .returns::<bool>()
        .invoke()
}
```

This example calls the target contract's `get()` message.

Ensure that:

1. `target` is a valid contract account.

2. The target contract actually has a `get()` message.

3. The selector is correct.

4. The argument encoding and return type match.

5. The gas limit is sufficient.

Unlike Contract References, CallBuilder lets developers build a call directly from the target contract address and the message selector.



CallBuilder also provides `Delegate Call`.

`Delegate Call` requires particular caution: it executes external code using the caller's storage context. If the external code's storage layout is incompatible with the caller's, serious data corruption may result.

Moreover, `Delegate Call` cannot simply be equated with an ordinary cross-contract call, nor should it be treated as a fully isolated plug-in mechanism.

### 3.5.3 Error Handling in Cross-Contract Calls

The most easily overlooked issue in cross-contract calls is error propagation. Suppose:

- `Contract A` calls `Contract B`.

- `Contract B` calls `Contract C`.

If C fails, the error does not necessarily cause both A and B to roll back automatically. When a sub-call fails, only the failing call level may be rolled back; if the upper-level contract handles the error correctly, it can continue executing. If the upper level chooses to propagate the error outward and roll itself back, its state changes are also reverted. For example:

```Rust
#[ink(message)]
pub fn execute(&mut self) -> Result<(), Error> {

    // Call the sub-contract
    let result = self.other_contract.try_flip();

    match result {
        Ok(_) => {
            Ok(())
        }

        Err(_) => {
            Err(Error::ExternalCallFailed)
        }
    }
}
```

This illustrates the error-handling approach; the actual return type of `try_flip()` must be adjusted according to the generated Contract Reference interface.

Recommendations for production:

- Clearly distinguish business errors from execution errors.

- Never ignore the return value of a cross-contract call.

- Validate external contract addresses.

- Set a reasonable gas limit for cross-contract calls.

- Avoid complex or infinitely recursive contract calls.

- Design additional safeguards for business logic where reentrancy is possible.

## 3.6 Contract Lifecycle

This section explains the entire process of a contract from creation to destruction. In a contract, distinguish between:

- Contract Code

- Contract Instance

- Contract Storage

The three have different lifecycles.

### 3.6.1 Contract Lifecycle Overview

![image\.png](Images/image-1.png)

### 3.6.2 Uploading Code and Instantiation: Separating Code from Instances

- Code: stored on-chain by `code_hash`, reusable by multiple instances, and reference counted.

- Contract: an instance with its own address and storage.

- A contract address is derived from the `deployer` + `code_hash` + `constructor input` + `salt`. Instantiating the same quadruple again fails because the address would be duplicated.

```Bash
# Upload code only to obtain the code hash
cargo contract upload --suri //Alice --url ws://127.0.0.1:9944 -x target/ink/vault.contract
# Instantiate multiple contracts from the same code
cargo contract instantiate --code-hash 0x<hash> \
  --constructor new \
  --args '"vault-A"' \
  --salt 0x01 \
  --suri //Alice \
  --url ws://127.0.0.1:9944 -x
```

A Python example that uploads code and queries on-chain contract information:

```Python
from substrateinterface import SubstrateInterface, Keypair
from substrateinterface.contracts import ContractCode

portaldot = SubstrateInterface(url="ws://127.0.0.1:9944")
alice = Keypair.create_from_uri("//Alice")

code = ContractCode.create_from_contract_files(
    metadata_file="target/ink/vault.json",
    wasm_file="target/ink/vault.wasm",
    substrate=portaldot)

receipt = code.upload_wasm(alice)
print("Upload successful:", receipt.is_success)

# Query a contract's on-chain metadata (code_hash, storage item count, storage deposit, etc.)
info = portaldot.query("Contracts", "ContractInfoOf", ["<CONTRACT_ADDRESS>"])
print(info.value)
```

### 3.6.3 Execute: The Normal Operation Phase

After successful deployment, the contract enters normal operation. At this stage, you can:

- Query the contract state

- Modify the contract state

- Receive native tokens

- Emit contract events

- Call other contracts

- Perform contract upgrades

It is worth noting that:

- Read-only messages are queried with a dry-run and produce no transaction

- Write messages send an extrinsic (`Contracts.call`) and require a gas limit (`ref_time` + `proof_size`) and an optional `storage_deposit_limit`.

- Best practice: always dry-run first, then send the transaction using the returned `gas_required`.

### 3.6.4 Upgrade: Contract Upgrades

A contract's code can be replaced with another already-uploaded piece of code on-chain, while its address and storage remain unchanged.

```Rust
#[ink(message)]
pub fn set_code(&mut self, code_hash: Hash) {
    // Access control is essential; otherwise anyone could replace your contract code
    assert_eq!(self.env().caller(), self.owner, "only owner");
    self.env()
        .set_code_hash(&code_hash)
        .unwrap_or_else(|err| panic!("failed to set_code_hash: {err:?}"));
}
```

Upgrade procedure:

1. Build the new version and `upload` it to obtain a new `code_hash`

2. Have the owner call `set_code(new code_hash)`

3. If data migration is needed, use a `migrate` message and allow the owner to call it only once.

A Python example that triggers and verifies an upgrade:

```Python
from substrateinterface.contracts import ContractInstance

contract = ContractInstance.create_from_address(
    contract_address="<CONTRACT_ADDRESS>",
    metadata_file="target/ink/vault.json",
    substrate=substrate,
)

NEW_HASH = "0x<NEW_CODE_HASH>"
args = {"code_hash": NEW_HASH}

predict = contract.read(alice, "set_code", args=args)
receipt = contract.exec(alice, "set_code", args=args, gas_limit=predict.gas_required)
print("Upgrade successful:", receipt.is_success)

info = substrate.query("Contracts", "ContractInfoOf", [contract.contract_address])
print("Current code_hash:", info.value["code_hash"])
```

Risks of upgrading:

- An incompatible storage layout can corrupt data, and this is irreversible

- If the metadata changes after an upgrade, off-chain clients must be updated accordingly

- In production, it is recommended to control `set_code` permissions with multisig or a governance contract.

- Another approach is the proxy pattern: the proxy contract holds the data and calls the logic contract via `delegate`; an upgrade only switches the logic contract's `code_hash`

### 3.6.5 Terminate: Terminating a Contract Instance

ink! implements this through the termination interface provided by the environment. For example:

```Rust
#[ink(message)]
pub fn terminate(&mut self) {
    let caller = self.env().caller();
    assert_eq!(caller, self.owner);
    let beneficiary = self.owner;
    self.env().terminate_contract(beneficiary);
}
```

Here:

- `caller`: the current caller

- `owner`: the contract administrator

- `beneficiary`: the account that receives the contract's remaining balance after termination

Termination ends the current contract instance and handles its balance and storage according to the runtime's contract termination rules.

Note:

- After termination, the original contract address can no longer be used as a normal contract instance

- Termination is not an ordinary storage field modification

- Access control for termination must be designed carefully

- Do not assume the original contract data can be automatically restored after termination

- If the termination function succeeds, subsequent code must not assume the original contract still exists

### 3.6.6 Remove Code: Deleting Contract Code

A distinction must be made here:

- Terminate Contract: terminates a contract instance

- Remove Code: deletes already-uploaded contract code

They are not the same operation.

The runtime provides the `contracts.remove_code` interface, whose main purpose is to remove uploaded Wasm code and refund the code storage deposit when conditions are met.

Normally only the code owner can perform this operation, and code still referenced by contract instances cannot simply be removed.

In addition, deleting code does not automatically delete all contract instances created from that code.

### 3.6.7 Summary of Contract Lifecycle Operations

|Operation|Corresponding Interface|Main Purpose|
|---|---|---|
|Build|cargo contract build|Generate Wasm|
|Upload|contracts.upload_code|Store contract code|
|Instantiate|contracts.instantiate|Create a contract instance|
|Call|contracts.call|Execute a contract message|
|Query|contracts_call RPC|Simulate an execution query|
|Upgrade|set_code_hash()|Replace a contract instance's code|
|Terminate|terminate_contract()|Terminate a contract instance|
|Remove code|contracts.remove_code|Delete code that meets the conditions|

# HOST API

In Portaldot, a smart contract is not an ordinary Rust program that can directly access an operating system, a database, or the runtime's internal storage. Contracts run in a restricted Wasm sandbox and rely on Host Functions provided by the runtime for on-chain data reads and writes, account information queries, contract calls, hashing, and environment information retrieval.

Note in particular: the Host API is an interface of the contract execution environment. It is neither a JSON-RPC interface for external clients nor a Runtime API.

## 4.1 Interface Overview

### 4.1.1 How the Host API Works

When an ink! contract needs to access blockchain functionality, the call chain is roughly as follows:

![image\.png](Images/image.png)

For example, executing the following in a contract:

```Rust
let caller = self.env().caller();
```

On the surface, this is just a call to a Rust method, but in reality it uses the ink! Environment API to obtain the caller account in the current contract execution context.

Similarly:

```Rust
self.env().block_number()
```

obtains the number of the block in which the current contract is executing.

Thus, the ink! Environment API can be understood as a high-level Rust wrapper around Host Functions.

### 4.1.2 Capability Categories and Corresponding ink! APIs

|Category|Typical ink! Call (`self.env().xxx`)|Description|
|---|---|---|
|Call context|`caller()`, `account_id()`, `caller_is_origin()`, `caller_is_root()`|Who is calling and who the contract itself is|
|Funds|`balance()`, `transferred_value()`, `minimum_balance()`, `transfer(to, amt)`|Balances and transfers|
|Block information|`block_number()`, `block_timestamp()`|Timestamps are in milliseconds|
|Storage|`Mapping`, `Lazy`, `StorageVec` (backed by set/get/clear/contains/take_storage)|Normally used through storage types|
|Contract interaction|`contract_ref!`, `build_call`, `instantiate`, `delegate`, `is_contract()`|See Chapter 3|
|Code management|`code_hash(addr)`, `own_code_hash()`, `set_code_hash()`, `terminate_contract()`|Upgrades and destruction|
|Cryptography|`hash_bytes::<H>()`, `hash_encoded::<H,_>()`, `ecdsa_recover()`, `ecdsa_to_eth_address()`, `sr25519_verify()`|Hashing and signature verification|
|Events and debugging|`emit_event()`, `debug_message()`|Debug messages are only effective in development builds|
|Fees|`weight_to_fee(gas)`|Converts weight into fees|
|Runtime interaction|`call_runtime(&call)`, chain extension, `xcm_execute` / `xcm_send`|Must be explicitly enabled on the chain side|

### 4.1.3 Return Values and Errors

When a host function fails, it returns an error code (such as `TransferFailed`, `CalleeReverted`, `CalleeTrapped`, `OutOfGas`, or `KeyNotFound`), which ink! converts into `ink::env::Error`. There are two styles of handling these inside a contract:

- Propagate upward directly with `?`, ultimately rolling back the entire call

- Catch and handle it yourself with `try_invoke` in cross-contract calls

### 4.1.4 Storage API

The Storage API is used to read and write the current contract's persistent storage.

In ink!, developers usually do not call low-level Storage Host Functions directly; instead they use:

```Rust
#[ink(storage)]
pub struct MyContract {
    value: u32,
}
```

Or:

```Rust
use ink::storage::Mapping;

#[ink(storage)]
pub struct MyContract {
    balances: Mapping<AccountId, u128>,
}
```

When the contract executes:

```Rust
self.balances.insert(account, &amount);
```

ink! accesses the on-chain storage space corresponding to the current contract through the storage abstraction.

The underlying layer is managed by `pallet-contracts`:

- Contract storage keys

- Storage values

- Storage deposits

- Gas for storage access

- The association between contract accounts and storage spaces

An important limitation:

By default, a contract's Storage API can only access the current contract's own storage space; it cannot directly read the internal storage of other runtime pallets.

### 4.1.5 Account API

The Account API is used to obtain account information in the contract call context. Common interfaces:

```Rust
// Get the current caller
self.env().caller()

// Get the current contract's own account address
self.env().account_id()

// Get the POT native token balance of the current contract account
self.env().balance()

// Get the amount of POT native tokens transferred in with the current call
self.env().transferred_value()
```

For example:

```Rust
#[ink(message)]
pub fn account_info(&self) -> (AccountId, AccountId) {
    let caller = self.env().caller();
    let contract = self.env().account_id();
    (caller, contract)
}
```

Note: what is obtained here is an `AccountId` in the Portaldot environment, not an Ethereum `H160` address.

### 4.1.6 Block API (Block Environment Interface)

Contracts can read block information from the current execution environment. Common interfaces:

```Rust
// Get the current block number
self.env().block_number()

// Get the current block timestamp
self.env().block_timestamp()
```

For example:

```Rust
#[ink(message)]
pub fn get_block_info(&self) -> (u32, u64) {
    let number = self.env().block_number();
    let timestamp = self.env().block_timestamp();
    (number, timestamp)
}
```

Note that the block timestamp is not a clock that can represent real-world current time with complete precision.

### 4.1.7 Call API (Contract Invocation Interface)

The Call API allows a contract to call other contracts.

For example:

```Rust
self.other_contract.get_value()
```

Or build a call through the low-level CallBuilder.

It mainly includes:

- Calling existing contracts

- Creating new contract instances

- Setting call gas

- Setting the transferred amount

- Obtaining return values

- Handling call errors

The call process is subject to gas metering and call depth limits.

### 4.1.8 Hash API (Hash Interface)

It provides hashing capabilities. For example:

```Rust
use ink::env::hash;

#[ink(message)]
pub fn calculate_hash(&self, data: Vec<u8>) -> Hash {
    let mut output = <Blake2x256 as hash::HashOutput>::Type::default();
    ink::env::hash_bytes::<Blake2x256>(
        &data,
        &mut output
    );
    output
}
```

Common uses:

- Data digests

- Transaction data integrity verification

- Protecting data from tampering

It is important to distinguish hashing from digital signatures:

- A hash is used to generate a data digest.

- A signature is used to verify an account's signature over data.

- Hashing itself does not prove that the data was submitted by a particular user

### 4.1.9 Event API (Event Interface)

Contracts produce on-chain contract events through the Event API. For example:

```Rust
#[ink(event)]
pub struct DepositEvent {
    #[ink(topic)]
    account: AccountId,
    amount: u128,
}
```

Emit it as follows:

```Rust
self.env().emit_event(
    DepositEvent {
        account: self.env().caller(),
        amount: 100,
    }
);
```

Events are recorded by the contract execution environment in on-chain logs for off-chain applications to monitor and index.

### 4.1.10 Chain Extension: Custom Host APIs

This is a very important extension mechanism within the Host API. The default Host API provides a set of general-purpose functions, but cannot include every runtime function required by every project. For example, a contract may need to access:

- `pallet-transaction-storage`

- Custom asset or business management pallets

- Runtime-specific verification interfaces

These functions can be added through a Chain Extension.

A Chain Extension allows runtime developers to add custom Host Functions for contracts.

## 4.2 Permission Model

The Host API does not mean that a smart contract has permission to access all runtime functions. Contracts can perform allowed operations, but cannot directly bypass the runtime's security rules.

### 4.2.1 Permission Boundaries of the Contract Execution Environment

Permissions can be divided into four levels:

|Level|Scope of Permission|Access Method|
|---|---|---|
|Contract Storage|The current contract's own persistent storage|ink! Storage API|
|Contract Environment|Information in the current execution context|Environment API|
|Host Functions|Host functions explicitly provided by the runtime|ink! Host API|
|Runtime Internal|Internal storage and business logic of runtime pallets|Chain Extension or other controlled interfaces|

For example, allowed operations:

```Rust
let caller = self.env().caller();
let block = self.env().block_number();
let balance = self.env().balance();
```

These are capabilities provided by the contract execution environment.

The following is not directly allowed:

```Rust
// An ink! contract cannot directly access runtime pallet storage
let data = Balances::Account::get(account);
let record = TransactionStorage::Records::get(id);
```

The reason is:

Once compiled to Wasm, an ink! contract executes in the contract sandbox. It is not an ordinary Rust module in the runtime, so it cannot directly call a runtime pallet's Storage API.

### 4.2.2 Caller Permission

Every contract execution has a clear call context.

For example:

```Rust
#[ink(message)]
pub fn only_owner(&self) -> bool {
    self.env().caller() == self.owner
}
```

You can use:

```Rust
self.env().caller()
```

to obtain the current caller.

However, cross-contract calls require attention.

Suppose:

- Alice calls `Contract A`

- `Contract A` calls `Contract B`

In `Contract B`, `self.env().caller()` yields the account address of `Contract A`, not Alice.

This means:

- On a direct call, the caller is usually the transaction-originating account

- On a cross-contract call, the caller is the contract directly above that called the current contract

- The caller is not necessarily the account that originally submitted the transaction

If `Contract B` needs to verify the end user's identity, `caller()` cannot simply be treated as the original user's identity.

An explicit identity forwarding mechanism can be designed, but care must be taken to prevent the caller from forging a user identity.

### 4.2.3 Storage Permission

Contract storage is isolated by instance. For example:

- `Contract A` owns `Storage A`

- `Contract B` owns `Storage B`

- `Contract C` owns `Storage C`

Then `Contract A` cannot directly read `Contract B`'s internal data through the ordinary Storage API. To access `Contract B`'s data, you can:

- Call a public message of `Contract B`

- Have `Contract B` return the required data

- Access runtime-provided data through a Chain Extension

- Use other mechanisms authorized by the runtime

For example:

```Rust
#[ink(message)]
pub fn get_external_balance(
    &self,
    account: AccountId,
) -> u128 {
    self.token_contract.balance_of(account)
}
```

Here access is completed through the target contract's public interface, not by directly reading the target contract's mapping.

### 4.2.4 Runtime Permission

Although contracts run inside the runtime, they do not automatically gain administrative permissions in the runtime. For example:

- An ordinary contract cannot arbitrarily modify the Balances pallet's account storage

- An ordinary contract cannot arbitrarily modify the System pallet's account state

- An ordinary contract cannot bypass the runtime's dispatch permission checks

### 4.2.5 Gas Permission (Gas and Resource Limits)

The Host API is not unrestricted; contract calls consume gas, mainly including:

- CPU computation

- Storage reads/writes

- Hash operations

- Cross-contract calls

- Chain Extension execution

Each operation may increase execution cost. If a contract exceeds the allowed gas limit, execution may fail.

## 4.3 Usage Examples

### Example 1: Obtaining Account and Block Information (ink!)

```Rust
#![cfg_attr(not(feature = "std"), no_std, no_main)]

#[ink::contract]
mod environment_demo {
    #[ink(storage)]
    pub struct EnvironmentDemo {}

    impl EnvironmentDemo {
        #[ink(constructor)]
        pub fn new() -> Self {
            Self {}
        }
        
        #[ink(message)]
        pub fn get_caller(&self) -> AccountId {
            self.env().caller()
        }

        #[ink(message)]
        pub fn get_contract_account(&self) -> AccountId {
            self.env().account_id()
        }

        #[ink(message)]
        pub fn get_balance(&self) -> Balance {
            self.env().balance()
        }

        #[ink(message)]
        pub fn get_transferred_value(&self) -> Balance {
            self.env().transferred_value()
        }

        #[ink(message)]
        pub fn get_block_number(&self) -> BlockNumber {
            self.env().block_number()
        }

        #[ink(message)]
        pub fn get_timestamp(&self) -> Timestamp {
            self.env().block_timestamp()
        }
    }
}
```

This hash can be stored on-chain and later used to verify whether the original business data has changed.

It is recommended to explicitly SCALE-encode structured business data before hashing it, rather than concatenating strings directly; otherwise different business data may produce the same concatenated result.

### Example 2: Using the Hash API (ink!)

For applications that need to notarize data on-chain, the Blake2 hashing capability provided by the Host API can be used.

For example:

```Rust
#![cfg_attr(not(feature = "std"), no_std, no_main)]

#[ink::contract]
mod hash_demo {

    use ink::prelude::vec::Vec;
    use ink::env::hash::{
        Blake2x256,
        HashOutput,
    };

    #[ink(storage)]
    pub struct HashDemo {}

    impl HashDemo {
        #[ink(constructor)]
        pub fn new() -> Self {
            Self {}
        }

        #[ink(message)]
        pub fn hash_data(&self, data: Vec<u8>,) -> Hash {
            let mut output = <Blake2x256 as HashOutput>::Type::default();
            self.env().hash_bytes::<Blake2x256>(&data, &mut output,);
            
            output.into()
        }
    }
}
```

### Example 3: Using the Event API (ink!)

Contract events are well suited to notifying off-chain applications of business state changes.

For example, define an order event:

```Rust
#[ink(event)]
pub struct OrderCreated {
    #[ink(topic)]
    order_id: u64,
    #[ink(topic)]
    buyer: AccountId,
    amount: Balance,
}
```

When creating an order:

```Rust
#[ink(message)]
pub fn create_order(
    &mut self,
    amount: Balance,
) {
    let buyer = self.env().caller();
    let order_id = self.next_order_id;
    self.env().emit_event(
        OrderCreated {
            order_id,
            buyer,
            amount,
        }
    );
    self.next_order_id += 1;
}
```

In this way, when the transaction executes successfully and emits an event, an off-chain indexer can listen for the corresponding order-creation event.

Note that `#[ink(topic)]` is only used for event indexing; not all event fields should be treated as topics. Fields not declared as topics are still included in the event data.

### Example 4: Call Context and Access Control (ink!)

```Rust
#![cfg_attr(not(feature = "std"), no_std, no_main)]

#[ink::contract]
mod guard {
    #[derive(Debug, PartialEq, Eq)]
    #[ink::scale_derive(Encode, Decode, TypeInfo)]
    pub enum Error { NotOwner, NoContractsAllowed, TooEarly }

    #[ink(storage)]
    pub struct Guard {
        owner: AccountId,
        unlock_at: Timestamp,
        counter: u32,
    }

    impl Guard {
        #[ink(constructor)]
        pub fn new(unlock_at: Timestamp) -> Self {
            Self { owner: Self::env().caller(), unlock_at, counter: 0 }
        }

        /// Only the owner may call this
        #[ink(message)]
        pub fn set_unlock(&mut self, t: Timestamp) -> Result<(), Error> {
            if self.env().caller() != self.owner { return Err(Error::NotOwner); }
            self.unlock_at = t;
            Ok(())
        }

        /// Only direct calls from external accounts are allowed, subject to a time lock
        #[ink(message)]
        pub fn tick(&mut self) -> Result<u32, Error> {
            if !self.env().caller_is_origin() {
                return Err(Error::NoContractsAllowed);
            }
            if self.env().block_timestamp() < self.unlock_at {
                return Err(Error::TooEarly);
            }
            self.counter += 1;
            Ok(self.counter)
        }

        /// Query the call context for debugging
        #[ink(message)]
        pub fn whoami(&self) -> (AccountId, AccountId, Balance, u32) {
            (
                self.env().caller(),
                self.env().account_id(),
                self.env().balance(),
                self.env().block_number(),
            )
        }
    }
}
```

### Example 5: On-chain Signature Verification (ink! + Python)

**Scenario:** a message is signed off-chain with a private key, and the contract only performs the operation after verifying the signature.

The ink! contract:

```Rust
#![cfg_attr(not(feature = "std"), no_std, no_main)]

#[ink::contract]
mod verifier {
    use ink::prelude::vec::Vec;

    #[derive(Debug, PartialEq, Eq)]
    #[ink::scale_derive(Encode, Decode, TypeInfo)]
    pub enum Error { BadSignature }

    #[ink(storage)]
    pub struct Verifier { signer: [u8; 32] }   // sr25519 public key of the authorized signer

    impl Verifier {
        #[ink(constructor)]
        pub fn new(signer: [u8; 32]) -> Self { Self { signer } }

        /// Verify the signer's sr25519 signature over the message
        #[ink(message)]
        pub fn verify(&self, signature: [u8; 64], message: Vec<u8>) -> Result<(), Error> {
            ink::env::sr25519_verify(&signature, &message, &self.signer)
                .map_err(|_| Error::BadSignature)
        }
    }
}
```

Python-side signing and calling code:

```Python
from substrateinterface import SubstrateInterface, Keypair
from substrateinterface.contracts import ContractCode, ContractInstance

substrate = SubstrateInterface(url="ws://127.0.0.1:9944")
alice = Keypair.create_from_uri("//Alice")     # Development environment only
signer = Keypair.create_from_uri("//Bob")      # Authorized signer (development environment)

# Deployment: the constructor argument is the signer's public key
code = ContractCode.create_from_contract_files(
    metadata_file="target/ink/verifier.json",
    wasm_file="target/ink/verifier.wasm",
    substrate=substrate,
)
contract = code.deploy(
    keypair=alice,
    constructor="new",
    args={"signer": "0x" + signer.public_key.hex()},
    value=0,
    gas_limit={"ref_time": 25_990_000_000, "proof_size": 119_903},  # Use dry-run values in practice
    upload_code=True,
)

# Off-chain signing
message = b"allow:alice:nonce-1"
signature = signer.sign(message)               # 64-byte sr25519 signature

# On-chain verification (a read-only dry-run is sufficient)
result = contract.read(
    alice, "verify",
    args={
        "signature": "0x" + signature.hex(),
        "message": "0x" + message.hex(),
    },
)
print("Verification result:", result.contract_result_data)   # Ok(()) means success

# A tampered message should fail
bad = contract.read(
    alice, "verify",
    args={"signature": "0x" + signature.hex(),
          "message": "0x" + (message + b"x").hex()},
)
print("After tampering:", bad.contract_result_data)         # Err(BadSignature)
```

- When signing with the Portaldot Extension wallet's `signRaw`, the wallet may wrap the message in `<Bytes>...</Bytes>`; the contract must verify the wrapped bytes.

- The signed message must include a `nonce` or expiration time, otherwise the signature can be replayed. The contract should record used nonces.

# Accounts and Signatures

## ~~5.1 KASM Account Format~~ (Removed; this is general knowledge and is not covered in this module)

## ~~5.2 H160 to KASM Account Mapping~~ (Removed; H160 addresses are largely irrelevant to this module)

## 5.1 ~~Signing with Substrate Wallets~~ Signing and Signature Verification

In Portaldot, there are two signing scenarios:

||Transaction Signing (`signPayload`)|Message Signing (`signRaw`)|
|---|---|---|
|What is signed|The complete transaction payload|Arbitrary bytes|
|Who verifies|The chain (transaction pool and runtime)|Your contract or backend|
|Relationship to contracts|`Contracts.call` / `instantiate` are of this type|Verified in-contract via `sr25519_verify`|
|Replay protection|`nonce`, `era`, and genesis hash are included in the payload|Must be designed yourself: `nonce`, expiration time, contract address|

#### 5.1.1 Transaction Signing and the Wallet Signing Flow

The typical flow for a wallet (browser extension, mobile wallet, or hardware wallet) is:

1. Application frontend/backend: construct the call (`Contracts.call` + contract arguments)

2. Application frontend/backend: obtain `nonce`, `era`, `genesis hash`, etc., and generate the signing payload

3. Wallet side: the user confirms and signs inside the wallet using the private key

4. Assemble the signed transaction and submit it on-chain

The private key never leaves the wallet; the backend is only responsible for constructing the payload and submitting it. The following Python example demonstrates this pipeline, using a local key in place of a wallet:

```Python
from substrateinterface import SubstrateInterface, Keypair
from substrateinterface.contracts import ContractInstance

substrate = SubstrateInterface(url="ws://127.0.0.1:9944")
alice = Keypair.create_from_uri("//Alice")        # Development only; use a wallet in production

contract = ContractInstance.create_from_address(
    contract_address="<contract address>",
    metadata_file="target/ink/flipper.json",
    substrate=substrate,
)

# 1) Use the contract metadata to encode "flip" into data (selector + SCALE arguments)
data = contract.metadata.generate_message_data("flip", args={})

# 2) Construct the Contracts.call
call = substrate.compose_call(
    call_module="Contracts",
    call_function="call",
    call_params={
        "dest": contract.contract_address,
        "value": 0,
        "gas_limit": {"ref_time": 3_000_000_000, "proof_size": 100_000},  # Example only; obtain via dry-run first
        "storage_deposit_limit": None,
        "data": data.to_hex(),
    },
)

# 3) Offline signing flow: the public-key-only party builds the payload and an external device signs it
pub_only = Keypair(ss58_address=alice.ss58_address)        # Public key only
nonce = substrate.get_account_nonce(alice.ss58_address)
payload = substrate.generate_signature_payload(call=call, nonce=nonce)

signature = alice.sign(payload)      # In practice: hand the payload to a wallet/hardware device and retrieve the signature

# 4) Assemble and submit the signed transaction
extrinsic = substrate.create_signed_extrinsic(
    call=call, keypair=pub_only, nonce=nonce, signature=signature
)
receipt = substrate.submit_extrinsic(extrinsic, wait_for_inclusion=True)
print("Success:", receipt.is_success, "Block:", receipt.block_hash)
```

Note that `generate_signature_payload` and `create_signed_extrinsic` must use the same `nonce`, `era`, and `tip`, otherwise the signature is invalid

#### 5.1.2 Message Signing and Contract Signature Verification

Consider a scenario in which a user signs an authorization message in a wallet (without spending gas) and anyone can redeem it with the contract using that signature.

The ink! contract:

```Rust
#![cfg_attr(not(feature = "std"), no_std, no_main)]

#[ink::contract]
mod voucher {
    use ink::prelude::vec::Vec;
    use ink::storage::Mapping;
    use ink::scale::Encode;

    #[derive(Debug, PartialEq, Eq)]
    #[ink::scale_derive(Encode, Decode, TypeInfo)]
    pub enum Error { BadSignature, Expired, NonceUsed, InsufficientFunds, TransferFailed }

    #[ink(storage)]
    pub struct Voucher {
        signer: [u8; 32],              // sr25519 public key of the authorizer
        used_nonce: Mapping<u64, ()>,  // Used nonces
    }

    impl Voucher {
        #[ink(constructor, payable)]
        pub fn new(signer: [u8; 32]) -> Self {
            Self { signer, used_nonce: Mapping::default() }
        }

        /// Redeem a voucher: signed content = (contract address, recipient, amount, nonce, expiration)
        #[ink(message)]
        pub fn claim(
            &mut self,
            to: AccountId,
            amount: Balance,
            nonce: u64,
            deadline: Timestamp,
            signature: [u8; 64],
        ) -> Result<(), Error> {
            if self.env().block_timestamp() > deadline { return Err(Error::Expired); }
            if self.used_nonce.contains(nonce) { return Err(Error::NonceUsed); }

            // 1) Reconstruct the original signed message (the Python side must use the same byte layout)
            let raw: Vec<u8> = (self.env().account_id(), to, amount, nonce, deadline).encode();

            // 2) Add the wallet's <Bytes> wrapper
            let mut wrapped: Vec<u8> = Vec::new();
            wrapped.extend_from_slice(b"<Bytes>");
            wrapped.extend_from_slice(&raw);
            wrapped.extend_from_slice(b"</Bytes>");

            // 3) Verify the signature
            ink::env::sr25519_verify(&signature, &wrapped, &self.signer)
                .map_err(|_| Error::BadSignature)?;

            // 4) Mark the nonce first, then transfer
            self.used_nonce.insert(nonce, &());
            if self.env().balance() < amount { return Err(Error::InsufficientFunds); }
            self.env().transfer(to, amount).map_err(|_| Error::TransferFailed)
        }
    }
}
```

Implement signing and redemption on the Python side:

```Python
import struct
from substrateinterface import SubstrateInterface, Keypair
from substrateinterface.utils.ss58 import ss58_decode

substrate = SubstrateInterface(url="ws://127.0.0.1:9944")
issuer = Keypair.create_from_uri("//Bob")      # Authorizer (development environment only)
alice = Keypair.create_from_uri("//Alice")     # Redeemer
CONTRACT = "<Voucher contract address>"

def pubkey(addr: str) -> bytes:
    return bytes.fromhex(ss58_decode(addr).replace("0x", ""))

def wrap_bytes(data: bytes) -> bytes:
    """Keep consistent with the polkadot-js wallet's signRaw wrapper"""
    return b"<Bytes>" + data + b"</Bytes>"

def build_raw(contract: str, to: str, amount: int, nonce: int, deadline: int) -> bytes:
    # Consistent with the SCALE layout of (AccountId, AccountId, u128, u64, u64).encode() in ink!:
    # AccountId = 32 bytes verbatim; integers are little-endian fixed-width
    return (
        pubkey(contract)
        + pubkey(to)
        + amount.to_bytes(16, "little")
        + struct.pack("<Q", nonce)
        + struct.pack("<Q", deadline)
    )

amount, nonce = 1_000_000_000_000, 1
deadline = int((substrate.query("Timestamp", "Now").value) + 3600 * 1000)  # milliseconds

raw = build_raw(CONTRACT, alice.ss58_address, amount, nonce, deadline)

# Signing: in practice this is done by the wallet (signRaw wraps automatically)
signature = issuer.sign(wrap_bytes(raw))

# Off-chain self-check: verify with the same public key
assert Keypair(ss58_address=issuer.ss58_address).verify(wrap_bytes(raw), signature)

# Redeem
from substrateinterface.contracts import ContractInstance
c = ContractInstance.create_from_address(CONTRACT, "target/ink/voucher.json", substrate)
args = {
    "to": alice.ss58_address, "amount": amount, "nonce": nonce,
    "deadline": deadline, "signature": "0x" + signature.hex(),
}
predict = c.read(alice, "claim", args=args)
print("Dry-run result:", predict.contract_result_data)
receipt = c.exec(alice, "claim", args=args, gas_limit=predict.gas_required)
print("Success:", receipt.is_success)
```

Two points to note:

1. When using the Portaldot Extension, byte messages passed to `signRaw` are automatically wrapped as `<Bytes>` + `original message` + `</Bytes>`. This prevents the wallet from being tricked into signing a real transaction, so the contract must verify the wrapped bytes. Signing directly in Python does not wrap automatically.

2. Replay protection: the message must contain at least the contract's own address, the recipient, the amount, a one-time `nonce`, and an expiration time. Otherwise the same signature can be reused repeatedly, even on another deployed contract.

## 5.2 caller / msg.sender Rules

### 5.2.1 ink! Compared with Solidity

|Solidity/EVM|ink!|Description|
|---|---|---|
|`msg.sender`|`self.env().caller()`|The `AccountId` of the direct caller|
|`tx.origin`|No direct equivalent; only `caller_is_origin()`<br>|Cannot obtain the originator's address; can only determine "whether the direct caller is the originator"|
|`msg.value`|`self.env().transferred_value()`|Native tokens transferred in with this call|
|`address(this)`|`self.env().account_id()`|The contract's own address|
|`address(this).balance`|`self.env().balance()`|Only the contract's own balance can be read|
|`block.timestamp`|`self.env().block_timestamp()`|In milliseconds (EVM uses seconds)|
|`block.number`|`self.env().block_number()`|The block number when the contract executes|
|`msg.sig` / `msg.data`|Not directly exposed|Selectors and arguments are decoded by ink!|
|`delegatecall`|`build_call().delegate(code_hash)`|Executes target code in the caller's storage context|
|Address: 20 bytes|Address: 32-byte `AccountId`|20-byte Ethereum-style addresses belong to the pallet-revive track and do not exist in pallet-contracts|

### 5.2.2 caller Rules

|Call Path|Value of `caller()` in the Callee|`caller_is_origin()`|
|---|---|---|
|User → `Contract A`|The user's account|TRUE|
|User → `Contract A` → `Contract B`|In `Contract B`, the address of `Contract A`<br>|FALSE|
|User → `Contract A` → `delegate` to `Contract B`'s code|In `Contract B`'s code, `caller()` is still the user (`delegate` inherits the caller's context)|TRUE (because `Contract A`'s direct caller is the user)|
|In a constructor|The deployer (or the contract that instantiated it)|Depends on the path|

### 5.2.3 Verification Example

The following two contracts demonstrate the difference in `caller()` between direct calls and forwarded calls; `Probe` also emits the corresponding event.

The Probe contract:

```Rust
#![cfg_attr(not(feature = "std"), no_std, no_main)]

#[ink::contract]
mod probe {
    #[ink(event)]
    pub struct CallerRecorded {
        #[ink(topic)]
        caller: AccountId,
        is_origin: bool,
    }

    #[ink(storage)]
    pub struct Probe { last_caller: Option<AccountId>, last_is_origin: bool }

    impl Probe {
        #[ink(constructor)]
        pub fn new() -> Self { Self { last_caller: None, last_is_origin: false } }

        #[ink(message)]
        pub fn record(&mut self) {
            let caller = self.env().caller();
            let is_origin = self.env().caller_is_origin();
            self.last_caller = Some(caller);
            self.last_is_origin = is_origin;
            self.env().emit_event(CallerRecorded { caller, is_origin });
        }

        #[ink(message)]
        pub fn last(&self) -> (Option<AccountId>, bool) {
            (self.last_caller, self.last_is_origin)
        }
    }
}
```

The Relay contract: forwards the call to the Probe contract

```Rust
#![cfg_attr(not(feature = "std"), no_std, no_main)]

#[ink::contract]
mod relay {
    use ink::env::{
        call::{build_call, ExecutionInput, Selector},
        DefaultEnvironment,
    };

    #[ink(storage)]
    pub struct Relay {}

    impl Relay {
        #[ink(constructor)]
        pub fn new() -> Self { Self {} }

        #[ink(message)]
        pub fn forward(&mut self, probe: AccountId) {
            build_call::<DefaultEnvironment>()
                .call(probe)
                .exec_input(ExecutionInput::new(Selector::new(ink::selector_bytes!("record"))))
                .returns::<()>()
                .invoke();
            // When no gas limit is set, remaining gas is used; gas-related method names vary with ink! minor versions, see Chapter 2
        }
    }
}
```

Compare the two paths with Python:

```Python
from substrateinterface import SubstrateInterface, Keypair
from substrateinterface.contracts import ContractInstance

substrate = SubstrateInterface(url="ws://127.0.0.1:9944")
alice = Keypair.create_from_uri("//Alice")     # Development environment only

probe = ContractInstance.create_from_address("<Probe address>", "target/ink/probe.json", substrate)
relay = ContractInstance.create_from_address("<Relay address>", "target/ink/relay.json", substrate)

def send(contract, method, args=None):
    args = args or {}
    p = contract.read(alice, method, args=args)
    return contract.exec(alice, method, args=args, gas_limit=p.gas_required)

# Path 1: Alice calls Probe directly
send(probe, "record")
print("Direct call:", probe.read(alice, "last").contract_result_data)

# Path 2: Alice → Relay → Probe
send(relay, "forward", {"probe": probe.contract_address})
print("Via Relay:", probe.read(alice, "last").contract_result_data)
print("Relay address:", relay.contract_address)
```

Expected results:

- Path 1 records Alice with `is_origin = true`

- Path 2 records the Relay's address with `is_origin = false`

# ~~Runtime API and Subscriptions~~ Contract Event Subscriptions

## ~~6.1 Connecting to the Runtime RPC~~

## ~~6.2 Subscribing to Events~~

## ~~6.3 Querying On-chain Storage~~

After each block is executed, all events are written to the `System.Events` storage. There are two ways to subscribe to on-chain events:

|Method|Principle|Pros and Cons|
|---|---|---|
|Subscribe to block headers, then fetch that block's events|`chain_subscribeNewHeads` → `get_events(block_hash)`|Simple, flexible, and most commonly used|
|Subscribe to the `System.Events` storage|`state_subscribeStorage` monitors changes to that storage key|One fewer request, but still based on best blocks and delivered on storage changes|

Also note:

1. Best blocks may be reorganized: the "latest block" obtained from a subscription is not necessarily finalized

2. Subscriptions do not guarantee delivery: events produced while disconnected are not replayed, and the program does not automatically resume from the previous position after a restart

3. When contract execution fails, its events do not appear: a `revert` in `Contracts.call` (including an ink! message returning `Err`) causes the entire extrinsic to fail and roll back, and any events emitted by the contract in that transaction disappear along with it.

## 6.1 Interpreting Contract Events

The `Contracts.ContractEmitted` event has only two fields:

|Field|Meaning|
|---|---|
|`contract`|The address of the contract that emitted the event|
|`data`|The SCALE-encoded event content|

The event name and the meaning of its parameters must be parsed using that contract's own metadata. In addition, `topics` (in the `topics` field of the event record) holds the fields marked `#[ink(topic)]` in the ink! event, as well as the event's signature topic.

**Important note:**

In ink! v4, event data begins with an event index. Starting with ink! v5, event types are distinguished by the signature topic and fields are SCALE-encoded directly in declaration order.

Whether `decode_contract_event` in `py-substrate-interface` can correctly decode v5 events depends on the library version.

Therefore it is recommended to:

1. First use a known event to verify that the decoded result matches expectations.

2. When decoding fails, use `topics[0]` against the event's `signature_topic` in the metadata to determine the event type, then decode manually according to the field types.

## 6.2 Subscription Examples

The ink! contract: designing events to be off-chain friendly makes off-chain indexing much simpler

```Rust
#![cfg_attr(not(feature = "std"), no_std, no_main)]

#[ink::contract]
mod ledger {
    use ink::storage::Mapping;

    #[derive(Debug, PartialEq, Eq)]
    #[ink::scale_derive(Encode, Decode, TypeInfo)]
    pub enum Error { Insufficient }

    /// Emit an event for every message that changes state
    #[ink(event)]
    pub struct Transferred {
        #[ink(topic)]
        from: AccountId,        // With topic: off-chain can filter by from
        #[ink(topic)]
        to: AccountId,          // With topic: off-chain can filter by to
        amount: Balance,        // Without topic: only in data
    }

    #[ink(storage)]
    pub struct Ledger {
        balances: Mapping<AccountId, Balance>,
        version: u32,           // Lets off-chain code determine the contract data version
    }

    impl Ledger {
        #[ink(constructor)]
        pub fn new(supply: Balance) -> Self {
            let mut balances = Mapping::default();
            balances.insert(Self::env().caller(), &supply);
            Self { balances, version: 1 }
        }

        #[ink(message)]
        pub fn transfer(&mut self, to: AccountId, amount: Balance) -> Result<(), Error> {
            let from = self.env().caller();
            let fb = self.balances.get(from).unwrap_or(0);
            if fb < amount { return Err(Error::Insufficient); }
            self.balances.insert(from, &(fb - amount));
            let tb = self.balances.get(to).unwrap_or(0);
            self.balances.insert(to, &(tb + amount));
            self.env().emit_event(Transferred { from, to, amount });
            Ok(())
        }

        #[ink(message)]
        pub fn balance_of(&self, who: AccountId) -> Balance {
            self.balances.get(who).unwrap_or(0)
        }

        /// Batch query: a Mapping cannot be iterated; provide a batch interface for off-chain use to reduce round trips
        #[ink(message)]
        pub fn balance_of_many(&self, who: ink::prelude::vec::Vec<AccountId>)
            -> ink::prelude::vec::Vec<Balance>
        {
            who.iter().map(|a| self.balances.get(a).unwrap_or(0)).collect()
        }

        #[ink(message)]
        pub fn version(&self) -> u32 { self.version }
    }
}
```

Design recommendations:

- Emit an event for every state change so off-chain code can reconstruct the full history without polling storage

- Add `#[ink(topic)]` to fields commonly used for filtering, but note that more topics make each event more expensive

- Provide `version()` for off-chain code: after a contract is upgraded via `set_code_hash`, the event structure may change, and off-chain code can use the version to distinguish decoding methods

- A `Mapping` is not iterable, so events are the only reliable way for off-chain code to obtain information such as "all holders"



Subscription examples:

Example 1: New blocks → contract events

```Python
from substrateinterface import SubstrateInterface

substrate = SubstrateInterface(url="ws://127.0.0.1:9944")
TARGET = "<Ledger contract address>"

def on_head(head, update_nr, subscription_id):
    # The structure of head varies slightly by library version; print(head) on first run
    block_hash = head["header"]["hash"]
    number = head["header"]["number"]
    for rec in substrate.get_events(block_hash):
        ev = rec.value["event"]
        if ev["module_id"] == "Contracts" and ev["event_id"] == "ContractEmitted":
            attrs = ev["attributes"]
            addr = attrs["contract"] if isinstance(attrs, dict) else attrs[0]
            data = attrs["data"] if isinstance(attrs, dict) else attrs[1]
            if addr == TARGET:
                print(f"#{number} contract event data={data} topics={rec.value.get('topics')}")
    return None     # Returning a non-None value ends the subscription

substrate.subscribe_block_headers(on_head)   # Add finalized_only=True to see only finalized blocks
```

Example 2: Subscribing to `System.Events`

```Python
def on_events(storage_obj, update_nr, subscription_id):
    # Each new best block pushes all events of that block
    # The callback argument structure varies slightly by library version; print it first to confirm
    for rec in storage_obj.value:
        ev = rec["event"]
        if ev["module_id"] == "Contracts":
            print(ev["event_id"], ev["attributes"])
    return None

substrate.query("System", "Events", subscription_handler=on_events)
```

