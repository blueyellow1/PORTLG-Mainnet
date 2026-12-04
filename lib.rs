#![cfg_attr(not(feature = "std"), no_std, no_main)]

//! PORTLGuardLite, ink! port (DRAFT).
//!
//! Port of the Solidity PORTLGuardLite to ink! 5.x / pallet-contracts, following
//! "Building KASM Applications". Behaviour mirrored from the project description:
//!   - the deployer becomes the owner
//!   - only the owner can pause() / unpause()
//!   - protected_action() runs only while the contract is active
//!
//! NOT yet compared line by line with the original Solidity source.
//! The `SecurityAlert` event and the real body of `protected_action` still need
//! to be matched to the Solidity version (see TODO markers).

#[ink::contract]
mod portlguard_lite {
    /// Business errors (the guide, section 3.4.2: keep these separate from
    /// execution errors such as OutOfGas).
    #[derive(Debug, PartialEq, Eq)]
    #[ink::scale_derive(Encode, Decode, TypeInfo)]
    pub enum Error {
        /// Caller is not the contract owner.
        NotOwner,
        /// pause() while already paused.
        AlreadyPaused,
        /// unpause() while not paused.
        NotPaused,
        /// protected_action() while paused.
        ContractPaused,
    }

    pub type Result<T> = core::result::Result<T, Error>;

    /// Emitted when the owner pauses the contract.
    #[ink(event)]
    pub struct Paused {
        #[ink(topic)]
        by: AccountId,
    }

    /// Emitted when the owner resumes the contract.
    #[ink(event)]
    pub struct Unpaused {
        #[ink(topic)]
        by: AccountId,
    }

    // TODO: add the `SecurityAlert` event once its fields and the place where it
    // is emitted are confirmed from the Solidity source.

    #[ink(storage)]
    pub struct PortlGuardLite {
        owner: AccountId,
        paused: bool,
        /// TODO: placeholder so protected_action has a visible on-chain effect.
        /// Replace with whatever the Solidity version does.
        action_count: u32,
    }

    impl PortlGuardLite {
        /// The deployer becomes the owner. In a constructor use `Self::env()`,
        /// not `self.env()` (guide, section 3.3).
        #[ink(constructor)]
        pub fn new() -> Self {
            Self {
                owner: Self::env().caller(),
                paused: false,
                action_count: 0,
            }
        }

        #[ink(message)]
        pub fn owner(&self) -> AccountId {
            self.owner
        }

        #[ink(message)]
        pub fn is_paused(&self) -> bool {
            self.paused
        }

        #[ink(message)]
        pub fn action_count(&self) -> u32 {
            self.action_count
        }

        /// Owner only. Blocks protected_action().
        #[ink(message)]
        pub fn pause(&mut self) -> Result<()> {
            let caller = self.env().caller();
            // Check everything BEFORE touching storage (guide, section 3.4.2).
            if caller != self.owner {
                return Err(Error::NotOwner);
            }
            if self.paused {
                return Err(Error::AlreadyPaused);
            }
            self.paused = true;
            self.env().emit_event(Paused { by: caller });
            Ok(())
        }

        /// Owner only. Allows protected_action() again.
        #[ink(message)]
        pub fn unpause(&mut self) -> Result<()> {
            let caller = self.env().caller();
            if caller != self.owner {
                return Err(Error::NotOwner);
            }
            if !self.paused {
                return Err(Error::NotPaused);
            }
            self.paused = false;
            self.env().emit_event(Unpaused { by: caller });
            Ok(())
        }

        /// Works only while the contract is active.
        #[ink(message)]
        pub fn protected_action(&mut self) -> Result<()> {
            if self.paused {
                return Err(Error::ContractPaused);
            }
            self.action_count = self.action_count.saturating_add(1);
            Ok(())
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn accounts() -> ink::env::test::DefaultAccounts<ink::env::DefaultEnvironment> {
            ink::env::test::default_accounts::<ink::env::DefaultEnvironment>()
        }

        fn set_caller(a: AccountId) {
            ink::env::test::set_caller::<ink::env::DefaultEnvironment>(a);
        }

        /// Test A: active contract lets protected_action run.
        #[ink::test]
        fn protected_action_works_when_active() {
            let mut c = PortlGuardLite::new();
            assert_eq!(c.protected_action(), Ok(()));
            assert_eq!(c.action_count(), 1);
        }

        /// Test B: after pause(), protected_action fails.
        #[ink::test]
        fn protected_action_blocked_when_paused() {
            let mut c = PortlGuardLite::new();
            assert_eq!(c.pause(), Ok(()));
            assert!(c.is_paused());
            assert_eq!(c.protected_action(), Err(Error::ContractPaused));
            assert_eq!(c.action_count(), 0);
        }

        /// Test C: after unpause(), protected_action works again.
        #[ink::test]
        fn protected_action_works_after_unpause() {
            let mut c = PortlGuardLite::new();
            c.pause().unwrap();
            assert_eq!(c.unpause(), Ok(()));
            assert_eq!(c.protected_action(), Ok(()));
        }

        #[ink::test]
        fn only_owner_can_pause_and_unpause() {
            let mut c = PortlGuardLite::new();
            set_caller(accounts().bob);
            assert_eq!(c.pause(), Err(Error::NotOwner));
            assert_eq!(c.unpause(), Err(Error::NotOwner));
            assert!(!c.is_paused());
        }

        #[ink::test]
        fn double_pause_and_double_unpause_are_rejected() {
            let mut c = PortlGuardLite::new();
            assert_eq!(c.unpause(), Err(Error::NotPaused));
            c.pause().unwrap();
            assert_eq!(c.pause(), Err(Error::AlreadyPaused));
        }
    }
}
